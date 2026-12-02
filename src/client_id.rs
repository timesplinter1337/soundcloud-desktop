use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use regex::Regex;

const HOME: &str = "https://soundcloud.com/";
pub const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
                      (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// Web client id that was current when this prototype was written.
/// It is only a last-resort fallback: the app tries to scrape a fresh one first.
const FALLBACK_CLIENT_ID: &str = "3GKD969NJWD1eB6gvQJN0GnueYbcWszv";

#[derive(Debug, Clone)]
pub struct ResolvedClientId {
    pub id: String,
    pub source: String,
    pub warning: Option<String>,
}

pub fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .user_agent(UA)
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(40))
        .timeout_write(Duration::from_secs(40))
        .build()
}

/// Resolve a web `client_id`.
///
/// Order: cached value -> scrape soundcloud.com JS assets -> stale cache -> hardcoded fallback.
/// This function is intentionally infallible: a test client should still open when the web
/// markup changes, and the API layer can force a refresh after an auth error.
/// Fast path for the GUI: use the cache immediately, otherwise start with the
/// known fallback while a fresh value is scraped in the background.
pub fn quick_client_id() -> ResolvedClientId {
    if let Some(id) = read_cache() {
        return ResolvedClientId {
            id,
            source: "кэш".to_string(),
            warning: None,
        };
    }

    ResolvedClientId {
        id: FALLBACK_CLIENT_ID.to_string(),
        source: "резервный".to_string(),
        warning: None,
    }
}

pub fn resolve_client_id(force_refresh: bool) -> ResolvedClientId {
    let cached = read_cache();

    if !force_refresh {
        if let Some(id) = cached.clone() {
            return ResolvedClientId {
                id,
                source: "кэш".to_string(),
                warning: None,
            };
        }
    }

    match scrape_client_id() {
        Ok(id) => {
            let _ = write_cache(&id);
            ResolvedClientId {
                id,
                source: "веб".to_string(),
                warning: None,
            }
        }
        Err(err) => {
            if let Some(id) = cached {
                ResolvedClientId {
                    id,
                    source: "кэш".to_string(),
                    warning: Some(format!("Не удалось обновить client_id: {err:#}")),
                }
            } else {
                ResolvedClientId {
                    id: FALLBACK_CLIENT_ID.to_string(),
                    source: "резервный".to_string(),
                    warning: Some(format!("Не удалось получить client_id: {err:#}")),
                }
            }
        }
    }
}

pub fn scrape_client_id() -> Result<String> {
    let agent = http_agent();
    let html = agent
        .get(HOME)
        .set("Accept", "text/html,application/xhtml+xml")
        .set("Accept-Language", "en-US,en;q=0.9")
        .call()
        .context("запрос главной страницы soundcloud.com")?
        .into_string()
        .context("чтение HTML soundcloud.com")?;

    if let Some(id) = extract_client_id(&html) {
        return Ok(id);
    }

    let script_urls = extract_script_urls(&html);
    if script_urls.is_empty() {
        return Err(anyhow!(
            "на главной странице не найдены JS-бандлы (возможно, изменилась вёрстка)"
        ));
    }

    let found = Mutex::new(None::<String>);
    let next = AtomicUsize::new(0);
    let workers = script_urls.len().clamp(1, 6);

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                if found.lock().map(|guard| guard.is_some()).unwrap_or(true) {
                    break;
                }

                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(url) = script_urls.get(index) else {
                    break;
                };

                let result = agent
                    .get(url)
                    .set("Accept", "*/*")
                    .call()
                    .ok()
                    .and_then(|response| response.into_string().ok());

                if let Some(text) = result {
                    if let Some(id) = extract_client_id(&text) {
                        if let Ok(mut guard) = found.lock() {
                            *guard = Some(id);
                        }
                        break;
                    }
                }
            });
        }
    });

    found
        .into_inner()
        .map_err(|_| anyhow!("ошибка при поиске client_id в JS"))?
        .ok_or_else(|| anyhow!("client_id не найден ни в одном JS-бандле"))
}

fn extract_client_id(text: &str) -> Option<String> {
    // SoundCloud's bundles have used all of these shapes over the years.
    let patterns = [
        r#"client_id\s*:\s*["']([A-Za-z0-9]{16,64})["']"#,
        r#"client_id\s*=\s*["']?([A-Za-z0-9]{16,64})["']?"#,
        r#"client_id%22%3A%22([A-Za-z0-9]{16,64})"#,
        r#"client_id%3D([A-Za-z0-9]{16,64})"#,
    ];

    for pattern in patterns {
        let Ok(regex) = Regex::new(pattern) else {
            continue;
        };
        if let Some(captures) = regex.captures(text) {
            if let Some(value) = captures.get(1) {
                return Some(value.as_str().to_string());
            }
        }
    }

    None
}

fn extract_script_urls(html: &str) -> Vec<String> {
    let Ok(regex) = Regex::new(r#"(?:https?:)?//a-v2\.sndcdn\.com/assets/[A-Za-z0-9_.\-/]+\.js"#)
    else {
        return Vec::new();
    };

    let mut urls = Vec::new();
    for found in regex.find_iter(html) {
        let mut url = found.as_str().to_string();
        if url.starts_with("//") {
            url = format!("https:{url}");
        }
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

/// Per-user data folder: `%LOCALAPPDATA%\sc-desktop`.
pub fn app_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| std::env::current_dir().ok())?;

    Some(base.join("sc-desktop"))
}

fn cache_path() -> Option<PathBuf> {
    Some(app_dir()?.join("client_id.txt"))
}

fn read_cache() -> Option<String> {
    let path = cache_path()?;
    let id = fs::read_to_string(path).ok()?.trim().to_string();
    if is_plausible_client_id(&id) {
        Some(id)
    } else {
        None
    }
}

fn write_cache(id: &str) -> Result<()> {
    let path = cache_path().ok_or_else(|| anyhow!("не удалось определить путь кэша"))?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).context("создание папки кэша")?;
    }
    fs::write(path, id).context("запись client_id в кэш")?;
    Ok(())
}

fn is_plausible_client_id(id: &str) -> bool {
    (16..=64).contains(&id.len()) && id.chars().all(|ch| ch.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_client_id_in_bundle_shape() {
        let text = r#"foo:{client_id:"3GKD969NJWD1eB6gvQJN0GnueYbcWszv"},bar:1"#;
        assert_eq!(
            extract_client_id(text).as_deref(),
            Some("3GKD969NJWD1eB6gvQJN0GnueYbcWszv")
        );
    }

    #[test]
    fn finds_script_urls() {
        let html = r#"<script src="https://a-v2.sndcdn.com/assets/55-9a8aa66f.js"></script>"#;
        assert_eq!(
            extract_script_urls(html),
            vec!["https://a-v2.sndcdn.com/assets/55-9a8aa66f.js"]
        );
    }
}
