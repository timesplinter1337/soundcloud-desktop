//! LRCLIB (lrclib.net): open database with synced, plain and — via `lyricsfile` —
//! word-by-word lyrics.

use anyhow::{Context, Result};
use serde::Deserialize;

use super::matching::evaluate_candidate;
use super::parse::{is_usable, parse_lrc_lines, parse_lyricsfile};
use super::{Lyrics, APP_UA};

const API: &str = "https://lrclib.net/api";

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(default)]
    track_name: Option<String>,
    #[serde(default)]
    artist_name: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    plain_lyrics: Option<String>,
    #[serde(default)]
    synced_lyrics: Option<String>,
    #[serde(default)]
    lyricsfile: Option<String>,
    #[serde(default)]
    instrumental: bool,
}

fn get(agent: &ureq::Agent, url: &str) -> Result<Option<String>> {
    match agent.get(url).set("User-Agent", APP_UA).call() {
        Ok(response) => Ok(Some(response.into_string().context("LRCLIB response read")?)),
        Err(ureq::Error::Status(404, _)) => Ok(None),
        Err(error) => Err(error).context("LRCLIB request"),
    }
}

/// `/api/get`: LRCLIB's exact lookup by title, artist and duration (±2 s).
/// One request, served from LRCLIB's cache — usually the fastest hit of all.
pub fn fetch_exact(
    agent: &ureq::Agent,
    track: &str,
    artist: &str,
    duration_ms: u64,
) -> Result<Option<Lyrics>> {
    let mut url = format!(
        "{API}/get?track_name={}&artist_name={}",
        urlencoding::encode(track.trim()),
        urlencoding::encode(artist.trim())
    );
    if duration_ms > 0 {
        url.push_str(&format!("&duration={}", (duration_ms + 500) / 1000));
    }
    let Some(body) = get(agent, &url)? else {
        return Ok(None);
    };
    let entry: Entry = serde_json::from_str(&body).context("LRCLIB JSON parse")?;
    Ok(best(vec![entry], track, Some(artist), duration_ms))
}

/// `/api/search` with either separate fields or free text.
pub fn fetch_search(
    agent: &ureq::Agent,
    search_track: Option<&str>,
    search_artist: Option<&str>,
    free: Option<&str>,
    target_track: &str,
    target_artist: Option<&str>,
    duration_ms: u64,
) -> Result<Option<Lyrics>> {
    let url = match (free, search_track) {
        (Some(q), _) => format!("{API}/search?q={}", urlencoding::encode(q.trim())),
        (None, Some(track)) => {
            let mut url = format!("{API}/search?track_name={}", urlencoding::encode(track.trim()));
            if let Some(artist) = search_artist {
                url.push_str(&format!("&artist_name={}", urlencoding::encode(artist.trim())));
            }
            url
        }
        (None, None) => return Ok(None),
    };
    let Some(body) = get(agent, &url)? else {
        return Ok(None);
    };
    let entries: Vec<Entry> = serde_json::from_str(&body).context("LRCLIB JSON parse")?;
    Ok(best(entries, target_track, target_artist, duration_ms))
}

/// Picks the best matching entry, preferring word timing, then synced, then plain.
fn best(
    entries: Vec<Entry>,
    target_track: &str,
    target_artist: Option<&str>,
    duration_ms: u64,
) -> Option<Lyrics> {
    let mut candidates: Vec<(f64, Entry)> = entries
        .into_iter()
        .filter(|e| !e.instrumental)
        .filter_map(|entry| {
            let has_words = entry.lyricsfile.as_deref().is_some_and(|s| s.contains("words:"));
            let has_synced = entry.synced_lyrics.as_deref().is_some_and(|s| !s.trim().is_empty());
            let has_plain = entry.plain_lyrics.as_deref().is_some_and(|s| !s.trim().is_empty());
            if !has_synced && !has_plain && !has_words {
                return None;
            }
            let score = evaluate_candidate(
                target_track,
                target_artist,
                entry.track_name.as_deref().unwrap_or_default(),
                entry.artist_name.as_deref().unwrap_or_default(),
                (entry.duration.unwrap_or(0.0) * 1000.0).round() as u64,
                duration_ms,
            )?;
            let bonus = if has_words {
                0.8
            } else if has_synced {
                0.5
            } else {
                0.0
            };
            Some((score + bonus, entry))
        })
        .collect();
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));

    candidates.into_iter().find_map(|(_, entry)| {
        if let Some(lines) = entry
            .lyricsfile
            .as_deref()
            .and_then(parse_lyricsfile)
            .filter(|lines| is_usable(lines) && lines.iter().any(|l| !l.words.is_empty()))
        {
            return Some(Lyrics::Synced(lines));
        }
        let synced = entry
            .synced_lyrics
            .as_deref()
            .map(parse_lrc_lines)
            .unwrap_or_default();
        if is_usable(&synced) {
            return Some(Lyrics::Synced(synced));
        }
        entry
            .plain_lyrics
            .filter(|text| !text.trim().is_empty())
            .map(Lyrics::Plain)
    })
}
