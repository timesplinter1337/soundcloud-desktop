//! Remembers lookups in memory and in `%LOCALAPPDATA%\sc-desktop\lyrics\`, so a song
//! that was found once opens instantly, and a song with no lyrics anywhere is not
//! searched again for a day.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{Lyrics, LyricsSource};

/// Bump when the search changes enough that old answers should be redone.
const VERSION: u32 = 2;
const HIT_TTL_S: u64 = 90 * 24 * 3600;
const MISS_TTL_S: u64 = 24 * 3600;

pub type Found = Option<(Lyrics, LyricsSource)>;

#[derive(Serialize, Deserialize, Clone)]
struct Entry {
    v: u32,
    saved: u64,
    found: Found,
}

static MEMORY: OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();

fn memory() -> &'static Mutex<HashMap<String, Entry>> {
    MEMORY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn key(title: &str, artist: &str, duration_ms: u64) -> String {
    format!(
        "{}\u{1f}{}\u{1f}{}",
        title.trim().to_lowercase(),
        artist.trim().to_lowercase(),
        duration_ms / 1000
    )
}

fn path(key: &str) -> Option<PathBuf> {
    // FNV-1a: stable across runs and Rust versions (unlike `DefaultHasher`).
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in key.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    Some(crate::client_id::app_dir()?.join("lyrics").join(format!("{hash:016x}.json")))
}

fn fresh(entry: &Entry) -> bool {
    let ttl = if entry.found.is_some() { HIT_TTL_S } else { MISS_TTL_S };
    entry.v == VERSION && now().saturating_sub(entry.saved) < ttl
}

/// `Some(found)` when this song was looked up recently (`found` may itself be `None`).
pub fn get(key: &str) -> Option<Found> {
    if let Ok(map) = memory().lock() {
        if let Some(entry) = map.get(key).filter(|e| fresh(e)) {
            return Some(entry.found.clone());
        }
    }
    let text = std::fs::read_to_string(path(key)?).ok()?;
    let entry: Entry = serde_json::from_str(&text).ok()?;
    if !fresh(&entry) {
        return None;
    }
    let found = entry.found.clone();
    if let Ok(mut map) = memory().lock() {
        map.insert(key.to_string(), entry);
    }
    Some(found)
}

pub fn put(key: &str, found: &Found) {
    let entry = Entry {
        v: VERSION,
        saved: now(),
        found: found.clone(),
    };
    if let Some(path) = path(key) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string(&entry) {
            let _ = std::fs::write(path, text);
        }
    }
    if let Ok(mut map) = memory().lock() {
        map.insert(key.to_string(), entry);
    }
}
