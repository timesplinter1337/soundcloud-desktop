//! Megalobiz synced lyrics. syncedlyrics scraped the HTML search, which Megalobiz
//! removed; this uses their public JSON API (api.megalobiz.com, no key needed,
//! 30 requests/minute per IP).

use anyhow::{Context, Result};
use serde::Deserialize;

use super::matching::evaluate_candidate;
use super::parse::{is_usable, parse_lrc_lines, strip_credits};
use super::{SyncedLine, APP_UA};

const API: &str = "https://api.megalobiz.com/api/public/v1";

#[derive(Deserialize)]
struct SearchResponse {
    #[serde(default)]
    results: Vec<Hit>,
}

#[derive(Deserialize)]
struct Hit {
    id: u64,
    #[serde(default)]
    title: String,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    duration: Option<f64>,
}

#[derive(Deserialize)]
struct Sheet {
    #[serde(default)]
    lrc: Option<String>,
    #[serde(default)]
    lines: Vec<SheetLine>,
}

#[derive(Deserialize)]
struct SheetLine {
    time_ms: u64,
    #[serde(default)]
    text: String,
}

fn get(agent: &ureq::Agent, url: &str) -> Result<Option<String>> {
    match agent.get(url).set("User-Agent", APP_UA).call() {
        Ok(response) => Ok(Some(response.into_string().context("Megalobiz response read")?)),
        Err(ureq::Error::Status(404 | 429, _)) => Ok(None),
        Err(error) => Err(error).context("Megalobiz request"),
    }
}

pub fn fetch(
    agent: &ureq::Agent,
    track: &str,
    artist: Option<&str>,
    duration_ms: u64,
) -> Result<Option<Vec<SyncedLine>>> {
    let mut url = match artist {
        Some(artist) => format!(
            "{API}/search?title={}&artist={}",
            urlencoding::encode(track.trim()),
            urlencoding::encode(artist.trim())
        ),
        None => format!("{API}/search?q={}", urlencoding::encode(track.trim())),
    };
    url.push_str("&limit=8");
    if duration_ms > 0 {
        url.push_str(&format!("&duration={}", (duration_ms + 500) / 1000));
    }
    let Some(body) = get(agent, &url)? else {
        return Ok(None);
    };
    let found: SearchResponse = serde_json::from_str(&body).context("Megalobiz JSON parse")?;

    let mut candidates: Vec<(f64, &Hit)> = found
        .results
        .iter()
        .filter_map(|hit| {
            let score = evaluate_candidate(
                track,
                artist,
                &hit.title,
                &hit.artist,
                (hit.duration.unwrap_or(0.0) * 1000.0).round() as u64,
                duration_ms,
            )?;
            Some((score, hit))
        })
        .collect();
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));

    for (_, hit) in candidates.into_iter().take(2) {
        let Some(body) = get(agent, &format!("{API}/lrc/{}", hit.id))? else {
            continue;
        };
        let Ok(sheet) = serde_json::from_str::<Sheet>(&body) else {
            continue;
        };
        let mut lines = sheet.lrc.as_deref().map(parse_lrc_lines).unwrap_or_default();
        if !is_usable(&lines) {
            lines = sheet
                .lines
                .into_iter()
                .map(|line| SyncedLine::plain(line.time_ms, line.text.trim().to_string()))
                .collect();
        }
        let lines = strip_credits(lines);
        if is_usable(&lines) {
            return Ok(Some(lines));
        }
    }
    Ok(None)
}
