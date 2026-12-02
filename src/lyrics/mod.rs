//! Lyrics lookup: a Rust port of [syncedlyrics](https://github.com/moehmeni/syncedlyrics)
//! (Musixmatch, LRCLIB, NetEase, Megalobiz) tuned for SoundCloud titles.
//!
//! Differences from the Python library, all aimed at speed and accuracy:
//! - every provider and query runs **in parallel**; the answer is picked by quality
//!   (word timing > line timing > plain text), then provider priority, without
//!   waiting for slower providers that could not do better;
//! - answers are **cached** in memory and on disk (instant on the second play);
//! - the Musixmatch token is shared across lookups and survives restarts;
//! - a dedicated HTTP agent with short timeouts and keep-alive connections;
//! - candidates are verified by title, artist and duration (with transliteration
//!   and typo tolerance) instead of a single fuzzy ratio, so the same title by a
//!   different artist is never accepted;
//! - LRCLIB `lyricsfile` and enhanced LRC give word-by-word karaoke beyond Musixmatch.
//!
//! Genius is left out: it answers automated clients with 403.

mod cache;
mod lrclib;
pub mod matching;
mod megalobiz;
mod musixmatch;
mod netease;
mod parse;

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::sync::{mpsc, OnceLock};
use std::time::{Duration, Instant};

pub use parse::{
    clean_artist_name, clean_title, is_junk_uploader, parse_lrc, parse_lrc_lines,
    parse_track_title, ParsedSong,
};

/// User-Agent for the open APIs (LRCLIB, Megalobiz ask apps to identify themselves).
pub(crate) const APP_UA: &str = "sc-desktop/0.1 (unofficial SoundCloud desktop client)";

/// Song text: time-synced lines (milliseconds) when available, otherwise plain text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Lyrics {
    Synced(Vec<SyncedLine>),
    Plain(String),
}

/// A line that starts `at` ms; `words` carry their own timing when the source has it
/// (Musixmatch richsync, LRCLIB lyricsfile, enhanced LRC). When empty, the line
/// scrolls as a single unit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncedLine {
    pub at: u64,
    pub text: String,
    #[serde(default)]
    pub words: Vec<Word>,
}

/// One sung word (with its trailing space, if any), from `start` to `end` ms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub start: u64,
    pub end: u64,
    pub text: String,
}

impl SyncedLine {
    pub fn plain(at: u64, text: String) -> Self {
        Self {
            at,
            text,
            words: Vec::new(),
        }
    }

    /// The first `count` words as they read on screen.
    pub fn first_words(&self, count: usize) -> String {
        let joined: String = self
            .words
            .iter()
            .take(count)
            .map(|word| word.text.as_str())
            .collect();
        joined.trim_end().to_string()
    }
}

/// Where the lyrics came from, for the caption under them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricsSource {
    Musixmatch,
    NetEase,
    Lrclib,
    Megalobiz,
}

/// Looks the song up on every provider at once and returns the best verified match.
///
/// `_agent` is kept for API compatibility: lookups use their own agent with short
/// timeouts and a warm connection pool.
pub fn lyrics(
    _agent: &ureq::Agent,
    raw_title: &str,
    raw_artist: &str,
    duration_ms: u64,
) -> Result<Option<(Lyrics, LyricsSource)>> {
    let key = cache::key(raw_title, raw_artist, duration_ms);
    if let Some(found) = cache::get(&key) {
        return Ok(found);
    }

    let outcome = race(plan(raw_title, raw_artist, duration_ms));
    match outcome {
        Outcome::Found(found) => {
            let found = Some(found);
            cache::put(&key, &found);
            Ok(found)
        }
        Outcome::NotFound => {
            cache::put(&key, &None);
            Ok(None)
        }
        // Some providers failed or timed out: don't remember the miss.
        Outcome::Inconclusive => Ok(None),
        Outcome::Failed(error) => Err(error),
    }
}

// ---------------------------------------------------------------------------
// Planning: which provider gets which query
// ---------------------------------------------------------------------------

type Run = Box<dyn FnOnce(&ureq::Agent) -> Result<Option<Lyrics>> + Send>;

struct Job {
    source: LyricsSource,
    /// Lower wins between results of the same quality.
    priority: u8,
    /// Best quality this job can return (see [`quality`]).
    ceiling: u8,
    run: Run,
}

const WORDS: u8 = 3;
const LINES: u8 = 2;

fn quality(lyrics: &Lyrics) -> u8 {
    match lyrics {
        Lyrics::Synced(lines) if lines.iter().any(|l| !l.words.is_empty()) => WORDS,
        Lyrics::Synced(_) => LINES,
        Lyrics::Plain(_) => 1,
    }
}

fn synced(lines: Option<Vec<SyncedLine>>) -> Option<Lyrics> {
    lines.map(Lyrics::Synced)
}

fn plan(raw_title: &str, raw_artist: &str, duration_ms: u64) -> Vec<Job> {
    let parsed = parse_track_title(raw_title);
    let sc_artist = clean_artist_name(raw_artist);
    let sc_usable = !sc_artist.is_empty() && !is_junk_uploader(&sc_artist);

    // Artist priority: "Artist - Title" in the title, then the uploader (unless a reposter).
    let primary = parsed
        .title_artist
        .clone()
        .or_else(|| sc_usable.then(|| sc_artist.clone()));
    // A second artist to try: the uploader when the title named someone else.
    let alternate = parsed
        .title_artist
        .as_deref()
        .filter(|title_artist| sc_usable && !sc_artist.eq_ignore_ascii_case(title_artist))
        .map(|_| sc_artist.clone());

    let track = parsed.track_title.clone();
    if track.trim().is_empty() {
        return Vec::new();
    }
    let d = duration_ms;
    let mut jobs: Vec<Job> = Vec::new();
    let mut add = |source, ceiling, run: Run| {
        let priority = jobs.len() as u8;
        jobs.push(Job {
            source,
            priority,
            ceiling,
            run,
        });
    };

    match primary {
        Some(artist) => {
            let (t, a) = (track.clone(), artist.clone());
            add(LyricsSource::Musixmatch, WORDS, Box::new(move |ag| musixmatch::fetch_macro(ag, &t, &a, d)));
            let (t, a) = (track.clone(), artist.clone());
            add(LyricsSource::Musixmatch, WORDS, Box::new(move |ag| musixmatch::fetch_search(ag, &t, Some(&a), d)));
            let (t, a) = (track.clone(), artist.clone());
            add(LyricsSource::Lrclib, WORDS, Box::new(move |ag| lrclib::fetch_exact(ag, &t, &a, d)));
            let (t, a) = (track.clone(), artist.clone());
            add(LyricsSource::Lrclib, WORDS, Box::new(move |ag| {
                lrclib::fetch_search(ag, Some(&t), Some(&a), None, &t, Some(&a), d)
            }));
            let (t, a) = (track.clone(), artist.clone());
            add(LyricsSource::Lrclib, WORDS, Box::new(move |ag| {
                lrclib::fetch_search(ag, None, None, Some(&format!("{a} {t}")), &t, Some(&a), d)
            }));
            let (t, a) = (track.clone(), artist.clone());
            add(LyricsSource::NetEase, LINES, Box::new(move |ag| {
                netease::fetch(ag, &format!("{a} {t}"), &t, Some(&a), d).map(synced)
            }));
            let (t, a) = (track.clone(), artist.clone());
            add(LyricsSource::Megalobiz, LINES, Box::new(move |ag| {
                megalobiz::fetch(ag, &t, Some(&a), d).map(synced)
            }));

            if let Some(alt) = alternate {
                let (t, a) = (track.clone(), alt.clone());
                add(LyricsSource::Musixmatch, WORDS, Box::new(move |ag| musixmatch::fetch_macro(ag, &t, &a, d)));
                let (t, a) = (track.clone(), alt.clone());
                add(LyricsSource::Lrclib, WORDS, Box::new(move |ag| lrclib::fetch_exact(ag, &t, &a, d)));
                let (t, a) = (track.clone(), alt);
                add(LyricsSource::NetEase, LINES, Box::new(move |ag| {
                    netease::fetch(ag, &format!("{a} {t}"), &t, Some(&a), d).map(synced)
                }));
            }

            // Titles written the other way round: "Title - Artist".
            if parsed.title_artist.is_some() {
                let (t, a) = (artist, track);
                add(LyricsSource::Lrclib, WORDS, Box::new(move |ag| lrclib::fetch_exact(ag, &t, &a, d)));
            }
        }
        None => {
            // No artist anywhere (reposter, no "Artist - Title"): the matcher then
            // demands a near-exact title and duration.
            let t = track.clone();
            add(LyricsSource::Musixmatch, WORDS, Box::new(move |ag| musixmatch::fetch_search(ag, &t, None, d)));
            let t = track.clone();
            add(LyricsSource::Lrclib, WORDS, Box::new(move |ag| {
                lrclib::fetch_search(ag, None, None, Some(&t), &t, None, d)
            }));
            let t = track.clone();
            add(LyricsSource::NetEase, LINES, Box::new(move |ag| {
                netease::fetch(ag, &t, &t, None, d).map(synced)
            }));
            let t = track;
            add(LyricsSource::Megalobiz, LINES, Box::new(move |ag| {
                megalobiz::fetch(ag, &t, None, d).map(synced)
            }));
        }
    }
    jobs
}

// ---------------------------------------------------------------------------
// Racing the providers
// ---------------------------------------------------------------------------

/// Whole lookup never takes longer than this.
const HARD_LIMIT: Duration = Duration::from_secs(12);
/// Once something synced is found, how long better (word-timed / preferred) results may still arrive.
const GRACE_SYNCED: Duration = Duration::from_millis(1_200);
/// Plain text only: give synced sources more time.
const GRACE_PLAIN: Duration = Duration::from_millis(3_500);

enum Outcome {
    Found((Lyrics, LyricsSource)),
    NotFound,
    Inconclusive,
    Failed(anyhow::Error),
}

fn http() -> ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT
        .get_or_init(|| {
            ureq::AgentBuilder::new()
                .user_agent(crate::client_id::UA)
                .timeout_connect(Duration::from_secs(4))
                .timeout(Duration::from_secs(10))
                .max_idle_connections_per_host(4)
                .build()
        })
        .clone()
}

fn race(jobs: Vec<Job>) -> Outcome {
    if jobs.is_empty() {
        return Outcome::NotFound;
    }
    let start = Instant::now();
    let (tx, rx) = mpsc::channel::<(usize, Result<Option<Lyrics>>)>();

    // (priority, ceiling, source) of each job still running
    let mut pending: Vec<Option<(u8, u8, LyricsSource)>> = Vec::with_capacity(jobs.len());
    for (index, job) in jobs.into_iter().enumerate() {
        let tx = tx.clone();
        let agent = http();
        let run = job.run;
        let spawned = std::thread::Builder::new()
            .name("lyrics".into())
            .spawn(move || {
                let _ = tx.send((index, run(&agent)));
            });
        pending.push(spawned.ok().map(|_| (job.priority, job.ceiling, job.source)));
    }
    drop(tx);

    // Rank of a result: higher quality first, then lower priority.
    let rank = |quality: u8, priority: u8| (quality, u8::MAX - priority);

    let mut best: Option<((u8, u8), Lyrics, LyricsSource)> = None;
    let mut best_at = start;
    let mut errors: Vec<anyhow::Error> = Vec::new();
    let mut answered = 0usize;

    loop {
        let can_improve = pending.iter().flatten().any(|&(priority, ceiling, _)| {
            best.as_ref()
                .map_or(true, |(best_rank, _, _)| rank(ceiling, priority) > *best_rank)
        });
        if !can_improve {
            break;
        }
        let mut deadline = start + HARD_LIMIT;
        if let Some((best_rank, _, _)) = &best {
            let grace = if best_rank.0 >= LINES { GRACE_SYNCED } else { GRACE_PLAIN };
            deadline = deadline.min(best_at + grace);
        }
        let Some(wait) = deadline.checked_duration_since(Instant::now()) else {
            break;
        };
        let Ok((index, result)) = rx.recv_timeout(wait) else {
            break; // timed out, or every worker is gone
        };
        let Some((priority, _, source)) = pending[index].take() else {
            continue;
        };
        match result {
            Ok(Some(found)) => {
                answered += 1;
                let r = rank(quality(&found), priority);
                if best.as_ref().map_or(true, |(best_rank, _, _)| r > *best_rank) {
                    best = Some((r, found, source));
                    best_at = Instant::now();
                }
            }
            Ok(None) => answered += 1,
            Err(error) => errors.push(error),
        }
    }

    if let Some((_, found, source)) = best {
        return Outcome::Found((found, source));
    }
    let still_running = pending.iter().any(Option::is_some);
    if answered == 0 && !errors.is_empty() && !still_running {
        let first = errors.swap_remove(0);
        return Outcome::Failed(anyhow!("все источники текста недоступны: {first:#}"));
    }
    if still_running || !errors.is_empty() {
        Outcome::Inconclusive
    } else {
        Outcome::NotFound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc_with_multiple_tags() {
        let lrc = "[ar: Someone]\n[00:12.50] first line\n[00:05.00][01:00.00] chorus\n[00:20.00]\n";
        assert_eq!(
            parse_lrc(lrc),
            vec![
                (5_000, "chorus".to_string()),
                (12_500, "first line".to_string()),
                (20_000, String::new()),
                (60_000, "chorus".to_string()),
            ]
        );
    }

    #[test]
    fn cleans_complex_titles() {
        let parsed = parse_track_title("**VIDEO IN DESCRIPTION** Travis Scott - HIGHEST IN THE ROOM");
        assert_eq!(parsed.title_artist.as_deref(), Some("Travis Scott"));
        assert_eq!(parsed.track_title, "HIGHEST IN THE ROOM");

        let parsed = parse_track_title("[OFFICIAL AUDIO] Eminem - Mockingbird (Lyrics)");
        assert_eq!(parsed.title_artist.as_deref(), Some("Eminem"));
        assert_eq!(parsed.track_title, "Mockingbird");

        let parsed = parse_track_title("MORGENSHTERN - ARISTOCRAT (Премьера клипа 2021)");
        assert_eq!(parsed.title_artist.as_deref(), Some("MORGENSHTERN"));
        assert_eq!(parsed.track_title, "ARISTOCRAT");
    }

    #[test]
    fn precision_matching_accepts_good_candidates() {
        let res = matching::evaluate_candidate("Mockingbird", Some("Eminem"), "Mockingbird", "Eminem", 250_000, 251_000);
        assert!(res.is_some_and(|score| score >= 0.85));

        let res = matching::evaluate_candidate(
            "leavemealone",
            Some("Fred again.. & Baby Keem"),
            "leavemealone",
            "Fred again..",
            220_000,
            221_000,
        );
        assert!(res.is_some());
    }

    #[test]
    fn precision_matching_rejects_wrong_artist_or_song() {
        let res = matching::evaluate_candidate("Mockingbird", Some("Eminem"), "Mockingbird", "Ruston Kelly", 250_000, 250_000);
        assert!(res.is_none(), "Must reject candidate with wrong artist");

        let res = matching::evaluate_candidate("Mockingbird", Some("Eminem"), "Without Me", "Eminem", 250_000, 250_000);
        assert!(res.is_none(), "Must reject candidate with wrong title");

        let res = matching::evaluate_candidate("Mockingbird", Some("Eminem"), "Mockingbird", "Eminem", 320_000, 250_000);
        assert!(res.is_none(), "Must reject candidate with duration diff > 12s");
    }

    #[test]
    fn plan_covers_title_artist_and_uploader() {
        let jobs = plan("Eminem - Mockingbird", "Some Label", 250_000);
        assert!(jobs.iter().any(|j| j.source == LyricsSource::Megalobiz));
        // primary (7) + alternate artist (3) + flipped (1)
        assert_eq!(jobs.len(), 11);
        let jobs = plan("Mockingbird", "user-849204820", 250_000);
        assert_eq!(jobs.len(), 4);
    }

    #[test]
    fn lyrics_survive_the_cache_format() {
        let found: cache::Found = Some((
            Lyrics::Synced(vec![SyncedLine {
                at: 1,
                text: "a b".into(),
                words: vec![Word { start: 1, end: 2, text: "a ".into() }],
            }]),
            LyricsSource::Lrclib,
        ));
        let text = serde_json::to_string(&found).unwrap();
        let back: cache::Found = serde_json::from_str(&text).unwrap();
        assert_eq!(found, back);
    }

    #[test]
    #[ignore]
    fn live_search_rejects_mismatched_artist() {
        let agent = crate::client_id::http_agent();
        let found = race(plan("Mockingbird", "Lady Gaga", 250_000));
        assert!(!matches!(found, Outcome::Found(_)), "Must not match Eminem's lyrics for Lady Gaga");
        let _ = agent;
    }

    #[test]
    #[ignore]
    fn live_search_finds_correct_song_with_junk_uploader() {
        let started = Instant::now();
        let Outcome::Found((Lyrics::Synced(lines), source)) =
            race(plan("Eminem - Mockingbird", "user-849204820", 250_000))
        else {
            panic!("Expected synced lyrics");
        };
        println!("{source:?}: {} lines in {:?}", lines.len(), started.elapsed());
        assert!(!lines.is_empty());

        let found = race(plan("[OFFICIAL AUDIO] Eminem - Mockingbird (Lyrics)", "hiphop_repost", 250_000));
        assert!(matches!(found, Outcome::Found(_)), "Must match Eminem's lyrics from noisy title");
    }

    #[test]
    #[ignore]
    fn live_each_provider() {
        let agent = http();
        let t = Instant::now();
        println!("mxm macro:  {:?} {:?}", musixmatch::fetch_macro(&agent, "Blinding Lights", "The Weeknd", 200_000).map(|l| l.map(|l| quality(&l))), t.elapsed());
        let t = Instant::now();
        println!("mxm search: {:?} {:?}", musixmatch::fetch_search(&agent, "Blinding Lights", Some("The Weeknd"), 200_000).map(|l| l.map(|l| quality(&l))), t.elapsed());
        let t = Instant::now();
        println!("lrclib get: {:?} {:?}", lrclib::fetch_exact(&agent, "Blinding Lights", "The Weeknd", 200_000).map(|l| l.map(|l| quality(&l))), t.elapsed());
        let t = Instant::now();
        println!("netease:    {:?} {:?}", netease::fetch(&agent, "The Weeknd Blinding Lights", "Blinding Lights", Some("The Weeknd"), 200_000).map(|l| l.map(|l| l.len())), t.elapsed());
        let t = Instant::now();
        println!("megalobiz:  {:?} {:?}", megalobiz::fetch(&agent, "Blinding Lights", Some("The Weeknd"), 200_000).map(|l| l.map(|l| l.len())), t.elapsed());
    }
}
