use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use anyhow::{anyhow, bail, Context, Result};
use regex::Regex;
use url::Url;

#[derive(Debug, Clone, Default)]
pub struct MediaPlaylist {
    pub init: Option<String>,
    pub segments: Vec<String>,
    pub variants: Vec<String>,
}

/// Fetch an HLS playlist and, for a master playlist, follow its first variant.
pub fn fetch_playlist(agent: &ureq::Agent, url: &str) -> Result<MediaPlaylist> {
    fetch_playlist_inner(agent, url, 0)
}

fn fetch_playlist_inner(agent: &ureq::Agent, url: &str, depth: usize) -> Result<MediaPlaylist> {
    if depth > 3 {
        bail!("слишком глубокая вложенность HLS-плейлистов");
    }

    let text = agent
        .get(url)
        .set(
            "Accept",
            "application/vnd.apple.mpegurl, application/x-mpegURL, */*",
        )
        .set("Referer", "https://soundcloud.com/")
        .call()
        .context("загрузка HLS-плейлиста")?
        .into_string()
        .context("чтение HLS-плейлиста")?;

    let playlist = parse_playlist(&text, url)?;

    if playlist.segments.is_empty() && !playlist.variants.is_empty() {
        return fetch_playlist_inner(agent, &playlist.variants[0], depth + 1);
    }

    if playlist.segments.is_empty() {
        bail!("HLS-плейлист не содержит ни одного сегмента");
    }

    Ok(playlist)
}

pub fn parse_playlist(text: &str, base_url: &str) -> Result<MediaPlaylist> {
    let base = Url::parse(base_url).context("некорректный URL HLS-плейлиста")?;
    let mut playlist = MediaPlaylist::default();
    let mut next_line_is_variant = false;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if line.starts_with("#EXT-X-KEY") {
            if !line.contains("METHOD=NONE") {
                bail!("HLS использует шифрование, прототип его не поддерживает");
            }
            continue;
        }

        if line.starts_with("#EXT-X-BYTERANGE") {
            bail!("HLS с byte-range сегментами не поддерживается");
        }

        if let Some(attributes) = line.strip_prefix("#EXT-X-MAP:") {
            if let Some(uri) = attribute(attributes, "URI") {
                playlist.init = Some(join_url(&base, &uri)?);
            }
            continue;
        }

        if line.starts_with("#EXT-X-STREAM-INF") {
            next_line_is_variant = true;
            continue;
        }

        if line.starts_with('#') {
            continue;
        }

        let absolute = join_url(&base, line)?;
        if next_line_is_variant {
            playlist.variants.push(absolute);
            next_line_is_variant = false;
        } else {
            playlist.segments.push(absolute);
        }
    }

    Ok(playlist)
}

/// Download init segment (if present) + all media segments, concatenated in playback order.
pub fn download_fmp4(agent: &ureq::Agent, playlist_url: &str) -> Result<Vec<u8>> {
    let playlist = fetch_playlist(agent, playlist_url)?;

    let mut urls = Vec::with_capacity(playlist.segments.len() + 1);
    if let Some(init) = playlist.init.as_deref() {
        urls.push(init.to_string());
    }
    urls.extend(playlist.segments.iter().cloned());

    let downloaded = download_all(agent, &urls)?;
    let total_len = downloaded.iter().map(Vec::len).sum();
    let mut result = Vec::with_capacity(total_len);

    for (index, part) in downloaded.into_iter().enumerate() {
        if part.is_empty() {
            bail!("пустой HLS-сегмент #{index}");
        }
        result.extend_from_slice(&part);
    }

    Ok(result)
}

fn download_all(agent: &ureq::Agent, urls: &[String]) -> Result<Vec<Vec<u8>>> {
    let slots: Mutex<Vec<Option<Vec<u8>>>> = Mutex::new(vec![None; urls.len()]);
    let first_error: Mutex<Option<String>> = Mutex::new(None);
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism()
        .map(|value| value.get().min(6))
        .unwrap_or(4)
        .min(urls.len().max(1));

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                let agent = agent.clone();
                loop {
                    if first_error
                        .lock()
                        .map(|guard| guard.is_some())
                        .unwrap_or(true)
                    {
                        break;
                    }

                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(url) = urls.get(index) else {
                        break;
                    };

                    match download_bytes(&agent, url) {
                        Ok(data) => {
                            if let Ok(mut guard) = slots.lock() {
                                guard[index] = Some(data);
                            }
                        }
                        Err(error) => {
                            if let Ok(mut guard) = first_error.lock() {
                                if guard.is_none() {
                                    *guard = Some(format!("сегмент #{index}: {error:#}"));
                                }
                            }
                            break;
                        }
                    }
                }
            });
        }
    });

    if let Some(error) = first_error
        .into_inner()
        .map_err(|_| anyhow!("ошибка загрузки HLS-сегментов"))?
    {
        bail!("{error}");
    }

    let slots = slots
        .into_inner()
        .map_err(|_| anyhow!("ошибка сборки HLS-сегментов"))?;

    slots
        .into_iter()
        .enumerate()
        .map(|(index, slot)| slot.ok_or_else(|| anyhow!("HLS-сегмент #{index} не был загружен")))
        .collect()
}

pub fn download_bytes(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    let response = agent
        .get(url)
        .set("Accept", "*/*")
        .set("Referer", "https://soundcloud.com/")
        .call()
        .context("загрузка HLS-сегмента")?;

    let mut data = Vec::new();
    response
        .into_reader()
        .read_to_end(&mut data)
        .context("чтение HLS-сегмента")?;

    if data.is_empty() {
        bail!("сервер вернул пустой сегмент");
    }

    Ok(data)
}

fn attribute(attributes: &str, name: &str) -> Option<String> {
    let quoted = format!(r#"{name}="([^"]*)""#);
    if let Ok(regex) = Regex::new(&quoted) {
        if let Some(captures) = regex.captures(attributes) {
            return captures.get(1).map(|value| value.as_str().to_string());
        }
    }

    let unquoted = format!(r#"{name}=([^,]*)"#);
    if let Ok(regex) = Regex::new(&unquoted) {
        if let Some(captures) = regex.captures(attributes) {
            return captures
                .get(1)
                .map(|value| value.as_str().trim().to_string());
        }
    }

    None
}

fn join_url(base: &Url, value: &str) -> Result<String> {
    base.join(value)
        .with_context(|| format!("некорректный URL в плейлисте: {value}"))
        .map(|url| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fmp4_playlist() {
        let playlist = r#"#EXTM3U
#EXT-X-VERSION:7
#EXT-X-MAP:URI="init.mp4?token=abc"
#EXTINF:10.0,
data000.m4s?token=abc
#EXTINF:10.0,
data001.m4s?token=abc
#EXT-X-ENDLIST
"#;

        let parsed = parse_playlist(playlist, "https://example.com/path/playlist.m3u8").unwrap();
        assert_eq!(
            parsed.init.as_deref(),
            Some("https://example.com/path/init.mp4?token=abc")
        );
        assert_eq!(parsed.segments.len(), 2);
        assert!(parsed.segments[0].ends_with("data000.m4s?token=abc"));
    }

    #[test]
    fn follows_variant_line() {
        let playlist = r#"#EXTM3U
#EXT-X-STREAM-INF:BANDWIDTH=128000
audio/playlist.m3u8
"#;
        let parsed = parse_playlist(playlist, "https://example.com/master.m3u8").unwrap();
        assert_eq!(
            parsed.variants,
            vec!["https://example.com/audio/playlist.m3u8"]
        );
    }
}
