//! Musixmatch desktop API (apic-desktop.musixmatch.com), as used by syncedlyrics.
//!
//! Two independent lookups run in parallel:
//! - `macro.subtitles.get`: Musixmatch's own matcher by artist + title (one request);
//! - `track.search` + `track.richsync.get` / `track.subtitle.get`: the syncedlyrics
//!   path, which finds songs the strict matcher misses.
//!
//! Both prefer richsync (word-by-word timing) over line-synced LRC.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::matching::evaluate_candidate;
use super::parse::{is_usable, parse_lrc_lines};
use super::{Lyrics, SyncedLine, Word};

const BASE_URL: &str = "https://apic-desktop.musixmatch.com/ws/1.1/";
const APP_ID: &str = "web-desktop-app-v1.0";
const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const TOKEN_TTL: Duration = Duration::from_secs(600);
/// After Musixmatch refuses a token (captcha), stop asking for a while.
const TOKEN_BACKOFF: Duration = Duration::from_secs(120);

enum TokenState {
    Empty,
    Ready(String, Instant),
    Refused(Instant),
}

static TOKEN: OnceLock<Mutex<TokenState>> = OnceLock::new();

#[derive(Serialize, Deserialize)]
struct TokenFile {
    token: String,
    expires: u64,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn token_path() -> Option<std::path::PathBuf> {
    Some(crate::client_id::app_dir()?.join("musixmatch_token.json"))
}

/// A valid user token, from memory, disk or `token.get`. Holding the lock while
/// fetching makes parallel lookups share one request.
fn token(agent: &ureq::Agent) -> Option<String> {
    let lock = TOKEN.get_or_init(|| Mutex::new(TokenState::Empty));
    let mut guard = lock.lock().ok()?;
    match &*guard {
        TokenState::Ready(token, at) if at.elapsed() < TOKEN_TTL => return Some(token.clone()),
        TokenState::Refused(at) if at.elapsed() < TOKEN_BACKOFF => return None,
        _ => {}
    }

    // Token saved by an earlier run.
    if let Some(saved) = token_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<TokenFile>(&text).ok())
    {
        let now = now_secs();
        if saved.expires > now + 10 {
            let left = Duration::from_secs(saved.expires - now);
            let born = Instant::now()
                .checked_sub(TOKEN_TTL.saturating_sub(left))
                .unwrap_or_else(Instant::now);
            *guard = TokenState::Ready(saved.token.clone(), born);
            return Some(saved.token);
        }
    }

    let url = format!("{BASE_URL}token.get?app_id={APP_ID}&user_language=en&t={}", now_millis());
    let fetched = request(agent, &url).ok().and_then(|body| {
        let token = body.pointer("/message/body/user_token")?.as_str()?.to_string();
        (!token.is_empty() && !token.chars().all(|c| c == '0') && !token.contains("UpgradeOnly"))
            .then_some(token)
    });
    match fetched {
        Some(token) => {
            *guard = TokenState::Ready(token.clone(), Instant::now());
            if let Some(path) = token_path() {
                let file = TokenFile {
                    token: token.clone(),
                    expires: now_secs() + TOKEN_TTL.as_secs(),
                };
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(path, serde_json::to_string(&file).unwrap_or_default());
            }
            Some(token)
        }
        None => {
            *guard = TokenState::Refused(Instant::now());
            None
        }
    }
}

/// Forget a token the API stopped accepting.
fn drop_token() {
    if let Some(lock) = TOKEN.get() {
        if let Ok(mut guard) = lock.lock() {
            *guard = TokenState::Empty;
        }
    }
    if let Some(path) = token_path() {
        let _ = std::fs::remove_file(path);
    }
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn request(agent: &ureq::Agent, url: &str) -> Result<Value> {
    let body = agent
        .get(url)
        .set("authority", "apic-desktop.musixmatch.com")
        .set("cookie", "AWSELBCORS=0; AWSELB=0")
        .set("User-Agent", BROWSER_UA)
        .call()
        .context("Musixmatch request")?
        .into_string()
        .context("Musixmatch response read")?;
    serde_json::from_str(&body).context("Musixmatch JSON parse")
}

/// Calls an API method with the token; `None` when there is no usable token.
fn call(agent: &ureq::Agent, method: &str, params: &[(&str, &str)]) -> Result<Option<Value>> {
    let Some(token) = token(agent) else {
        return Ok(None);
    };
    let mut url = format!("{BASE_URL}{method}?format=json&app_id={APP_ID}&usertoken={token}");
    for (key, value) in params {
        url.push('&');
        url.push_str(key);
        url.push('=');
        url.push_str(&urlencoding::encode(value));
    }
    url.push_str(&format!("&t={}", now_millis()));
    let body = request(agent, &url)?;
    if status(&body) == 401 {
        drop_token();
        return Ok(None);
    }
    Ok(Some(body))
}

fn status(message: &Value) -> i64 {
    message
        .pointer("/message/header/status_code")
        .and_then(Value::as_i64)
        .unwrap_or(0)
}

/// `macro.subtitles.get`: Musixmatch matches artist + title itself; we verify the pick.
pub fn fetch_macro(
    agent: &ureq::Agent,
    track: &str,
    artist: &str,
    duration_ms: u64,
) -> Result<Option<Lyrics>> {
    let duration_s = (duration_ms / 1000).to_string();
    let mut params = vec![
        ("namespace", "lyrics_richsynced"),
        ("optional_calls", "track.richsync"),
        ("subtitle_format", "lrc"),
        ("q_artist", artist.trim()),
        ("q_track", track.trim()),
    ];
    if duration_ms > 0 {
        params.push(("q_duration", duration_s.as_str()));
    }
    let Some(root) = call(agent, "macro.subtitles.get", &params)? else {
        return Ok(None);
    };
    let Some(calls) = root.pointer("/message/body/macro_calls") else {
        return Ok(None);
    };

    if let Some(meta) = calls
        .get("matcher.track.get")
        .and_then(|c| c.pointer("/message/body/track"))
    {
        if meta.get("instrumental").and_then(Value::as_i64) == Some(1) {
            return Ok(None);
        }
        let cand_title = meta.get("track_name").and_then(Value::as_str).unwrap_or_default();
        let cand_artist = meta.get("artist_name").and_then(Value::as_str).unwrap_or_default();
        let cand_len_ms = meta.get("track_length").and_then(Value::as_u64).unwrap_or(0) * 1000;
        if evaluate_candidate(track, Some(artist), cand_title, cand_artist, cand_len_ms, duration_ms)
            .is_none()
        {
            return Ok(None);
        }
    }

    if let Some(rich) = calls.get("track.richsync.get").filter(|c| status(c) == 200) {
        if let Some(lines) = rich
            .pointer("/message/body/richsync/richsync_body")
            .and_then(Value::as_str)
            .and_then(|raw| parse_richsync(raw).ok())
            .filter(|lines| is_usable(lines) && !is_scrambled(lines))
        {
            return Ok(Some(Lyrics::Synced(lines)));
        }
    }

    if let Some(subs) = calls.get("track.subtitles.get").filter(|c| status(c) == 200) {
        if let Some(lines) = subs
            .pointer("/message/body/subtitle_list/0/subtitle/subtitle_body")
            .and_then(Value::as_str)
            .map(parse_lrc_lines)
            .filter(|lines| is_usable(lines) && !is_scrambled(lines))
        {
            return Ok(Some(Lyrics::Synced(lines)));
        }
    }

    Ok(None)
}

/// `track.search` with free text (syncedlyrics' approach), then lyrics by track id.
pub fn fetch_search(
    agent: &ureq::Agent,
    track: &str,
    artist: Option<&str>,
    duration_ms: u64,
) -> Result<Option<Lyrics>> {
    let q = match artist {
        Some(artist) => format!("{track} {artist}"),
        None => track.to_string(),
    };
    let Some(root) = call(
        agent,
        "track.search",
        &[
            ("q", q.trim()),
            ("page_size", "8"),
            ("page", "1"),
            ("f_has_lyrics", "1"),
        ],
    )?
    else {
        return Ok(None);
    };
    if status(&root) != 200 {
        return Ok(None);
    }
    let Some(list) = root
        .pointer("/message/body/track_list")
        .and_then(Value::as_array)
    else {
        return Ok(None);
    };

    let mut candidates: Vec<(f64, &Value)> = list
        .iter()
        .filter_map(|item| {
            let t = item.get("track")?;
            if t.get("instrumental").and_then(Value::as_i64) == Some(1) {
                return None;
            }
            let synced = t.get("has_richsync").and_then(Value::as_i64) == Some(1)
                || t.get("has_subtitles").and_then(Value::as_i64) == Some(1);
            if !synced {
                return None;
            }
            let score = evaluate_candidate(
                track,
                artist,
                t.get("track_name").and_then(Value::as_str).unwrap_or_default(),
                t.get("artist_name").and_then(Value::as_str).unwrap_or_default(),
                t.get("track_length").and_then(Value::as_u64).unwrap_or(0) * 1000,
                duration_ms,
            )?;
            Some((score, t))
        })
        .collect();
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));

    for (_, t) in candidates.into_iter().take(2) {
        let Some(id) = t.get("track_id").and_then(Value::as_u64) else {
            continue;
        };
        let id = id.to_string();

        if t.get("has_richsync").and_then(Value::as_i64) == Some(1) {
            if let Some(body) = call(agent, "track.richsync.get", &[("track_id", &id)])? {
                if let Some(lines) = body
                    .pointer("/message/body/richsync/richsync_body")
                    .and_then(Value::as_str)
                    .and_then(|raw| parse_richsync(raw).ok())
                    .filter(|lines| is_usable(lines) && !is_scrambled(lines))
                {
                    return Ok(Some(Lyrics::Synced(lines)));
                }
            }
        }
        if t.get("has_subtitles").and_then(Value::as_i64) == Some(1) {
            if let Some(body) = call(
                agent,
                "track.subtitle.get",
                &[("track_id", &id), ("subtitle_format", "lrc")],
            )? {
                if let Some(lines) = body
                    .pointer("/message/body/subtitle/subtitle_body")
                    .and_then(Value::as_str)
                    .map(parse_lrc_lines)
                    .filter(|lines| is_usable(lines) && !is_scrambled(lines))
                {
                    return Ok(Some(Lyrics::Synced(lines)));
                }
            }
        }
    }
    Ok(None)
}

#[derive(Deserialize)]
struct RichWord {
    c: String,
    o: f64,
}

#[derive(Deserialize)]
struct RichLine {
    ts: f64,
    te: f64,
    #[serde(default)]
    l: Vec<RichWord>,
    #[serde(default)]
    x: Option<String>,
}

fn parse_richsync(raw_json: &str) -> Result<Vec<SyncedLine>> {
    let items: Vec<RichLine> = serde_json::from_str(raw_json)?;
    let mut lines = Vec::with_capacity(items.len());
    for item in items {
        let line_at = (item.ts * 1000.0).round() as u64;
        let line_end = (item.te * 1000.0).round() as u64;
        let mut words = Vec::with_capacity(item.l.len());
        for (idx, w) in item.l.iter().enumerate() {
            let start = ((item.ts + w.o) * 1000.0).round() as u64;
            let end = match item.l.get(idx + 1) {
                Some(next) => ((item.ts + next.o) * 1000.0).round() as u64,
                None => line_end.max(start + 300),
            };
            words.push(Word {
                start,
                end,
                text: w.c.clone(),
            });
        }
        let text = item
            .x
            .unwrap_or_else(|| item.l.iter().map(|w| w.c.as_str()).collect());
        lines.push(SyncedLine {
            at: line_at,
            text,
            words,
        });
    }
    Ok(lines)
}

/// Detects the scrambled decoy lyrics Musixmatch serves to placeholder tokens.
fn is_scrambled(lines: &[SyncedLine]) -> bool {
    const DECOY_WORDS: &[&str] = &[
        "gopini", "woxica", "gogoh", "vudob", "peduf", "rorew", "vuqew", "qazaqo", "cutox",
        "tiwuk", "gejun", "yanufo", "zisan", "hesu", "qanu", "manex",
    ];
    let mut matches = 0;
    for line in lines.iter().take(10) {
        let lower = line.text.to_lowercase();
        matches += DECOY_WORDS.iter().filter(|d| lower.contains(*d)).count();
        if matches >= 2 {
            return true;
        }
    }
    false
}
