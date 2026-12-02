//! NetEase Cloud Music (music.163.com), as used by syncedlyrics.

use anyhow::{Context, Result};
use serde::Deserialize;

use super::matching::evaluate_candidate;
use super::parse::{is_usable, parse_lrc_lines, strip_credits};
use super::SyncedLine;

const SEARCH_URL: &str = "https://music.163.com/api/search/pc";
const LYRIC_URL: &str = "https://music.163.com/api/song/lyric";
const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const COOKIE: &str = "NMTID=00OAVK3xqDG726ITU6jopU6jF2yMk0AAAGCO8l1BA; JSESSIONID-WYYY=8KQo11YK2GZP45RMlz8Kn80vHZ9%2FGvwzRKQXXy0iQoFKycWdBlQjbfT0MJrFa6hwRfmpfBYKeHliUPH287JC3hNW99WQjrh9b9RmKT%2Fg1Exc2VwHZcsqi7ITxQgfEiee50po28x5xTTZXKoP%2FRMctN2jpDeg57kdZrXz%2FD%2FWghb%5C4DuZ%3A1659124633932; _iuqxldmzr_=32; _ntes_nnid=0db6667097883aa9596ecfe7f188c3ec,1659122833973; _ntes_nuid=0db6667097883aa9596ecfe7f188c3ec; WNMCID=xygast.1659122837568.01.0; WEVNSM=1.0.0; WM_NI=CwbjWAFbcIzPX3dsLP%2F52VB%2Bxr572gmqAYwvN9KU5X5f1nRzBYl0SNf%2BV9FTmmYZy%2FoJLADaZS0Q8TrKfNSBNOt0HLB8rRJh9DsvMOT7%2BCGCQLbvlWAcJBJeXb1P8yZ3RHA%3D; WM_NIKE=9ca17ae2e6ffcda170e2e6ee90c65b85ae87b9aa5483ef8ab3d14a939e9a83c459959caeadce47e991fbaee82af0fea7c3b92a81a9ae8bd64b86beadaaf95c9cedac94cf5cedebfeb7c121bcaefbd8b16dafaf8fbaf67e8ee785b6b854f7baff8fd1728287a4d1d246a6f59adac560afb397bbfc25ad9684a2c76b9a8d00b2bb60b295aaafd24a8e91bcd1cb4882e8beb3c964fb9cbd97d04598e9e5a4c6499394ae97ef5d83bd86a3c96f9cbeffb1bb739aed9ea9c437e2a3; WM_TID=AAkRFnl03RdABEBEQFOBWHCPOeMra4IL; playerid=94262567";

#[derive(Deserialize)]
struct SearchResponse {
    result: Option<SearchResult>,
}

#[derive(Deserialize)]
struct SearchResult {
    #[serde(default)]
    songs: Vec<Song>,
}

#[derive(Deserialize)]
struct Song {
    id: u64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    duration: u64, // ms
    #[serde(default)]
    artists: Vec<Artist>,
}

#[derive(Deserialize)]
struct Artist {
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct LyricResponse {
    lrc: Option<LyricContent>,
}

#[derive(Deserialize)]
struct LyricContent {
    #[serde(default)]
    lyric: String,
}

fn get(agent: &ureq::Agent, url: &str) -> Result<String> {
    agent
        .get(url)
        .set("User-Agent", BROWSER_UA)
        .set("Referer", "https://music.163.com/")
        .set("Cookie", COOKIE)
        .call()
        .context("NetEase request")?
        .into_string()
        .context("NetEase response read")
}

pub fn fetch(
    agent: &ureq::Agent,
    query: &str,
    target_track: &str,
    target_artist: Option<&str>,
    duration_ms: u64,
) -> Result<Option<Vec<SyncedLine>>> {
    let url = format!(
        "{SEARCH_URL}?limit=15&type=1&offset=0&s={}",
        urlencoding::encode(query.trim())
    );
    let parsed: SearchResponse =
        serde_json::from_str(&get(agent, &url)?).context("NetEase search JSON parse")?;
    let Some(result) = parsed.result else {
        return Ok(None);
    };

    let mut candidates: Vec<(f64, &Song)> = result
        .songs
        .iter()
        .filter_map(|song| {
            let artists = song
                .artists
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let score = evaluate_candidate(
                target_track,
                target_artist,
                &song.name,
                &artists,
                song.duration,
                duration_ms,
            )?;
            Some((score, song))
        })
        .collect();
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));

    for (_, song) in candidates.into_iter().take(3) {
        if let Some(lines) = lyric_by_id(agent, song.id)? {
            return Ok(Some(lines));
        }
    }
    Ok(None)
}

fn lyric_by_id(agent: &ureq::Agent, song_id: u64) -> Result<Option<Vec<SyncedLine>>> {
    let url = format!("{LYRIC_URL}?id={song_id}&lv=1");
    let parsed: LyricResponse =
        serde_json::from_str(&get(agent, &url)?).context("NetEase lyric JSON parse")?;
    let Some(lrc) = parsed.lrc else {
        return Ok(None);
    };
    // "纯音乐，请欣赏" = "instrumental, enjoy"
    if lrc.lyric.trim().is_empty() || lrc.lyric.contains("纯音乐，请欣赏") {
        return Ok(None);
    }
    let lines = strip_credits(parse_lrc_lines(&lrc.lyric));
    Ok(is_usable(&lines).then_some(lines))
}
