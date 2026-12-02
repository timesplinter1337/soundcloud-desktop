//! Text side of the lyrics lookup: cleaning SoundCloud titles into "artist / track",
//! and turning provider payloads (LRC, enhanced LRC, LRCLIB `lyricsfile`) into lines.

use super::{SyncedLine, Word};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSong {
    pub title_artist: Option<String>,
    pub track_title: String,
    pub clean_full: String,
}

// ---------------------------------------------------------------------------
// Title cleaning
// ---------------------------------------------------------------------------

pub fn parse_track_title(raw_title: &str) -> ParsedSong {
    let mut s = raw_title.to_string();

    // 1. Strip decorative asterisk blocks: **VIDEO IN DESCRIPTION**, **LINK IN BIO**, etc.
    while let Some(start) = s.find("**") {
        if let Some(end) = s[start + 2..].find("**") {
            s.replace_range(start..start + 2 + end + 2, " ");
        } else {
            s.replace_range(start..start + 2, " ");
            break;
        }
    }
    s = s.replace('*', " ");

    // 2. Cut off trailing metadata tails: " | ...", " // ...", " #...", "free dl", ...
    let lower_for_cut = s.to_lowercase();
    let cut_markers = [
        " | ", " // ", " \\\\ ", " || ", " #", " free dl", " free download", " (prod.",
        " [prod.", " prod. by", " (клип)", " (премьера)",
    ];
    if let Some(cut_idx) = cut_markers
        .iter()
        .filter_map(|&m| lower_for_cut.find(m))
        .min()
    {
        s.truncate(cut_idx);
    }

    // 3. Remove noise inside brackets: (...), [...], {...}
    s = remove_bracketed_noise(&s);

    // 4. Remove quotes and edge punctuation
    let s = s.trim().trim_matches(|c: char| {
        matches!(c, '"' | '\'' | '“' | '”' | '«' | '»' | '`' | '#')
    });
    let cleaned = s.split_whitespace().collect::<Vec<_>>().join(" ");

    // 5. "Artist - Title" separators
    const SEPARATORS: &[&str] = &[" - ", " – ", " — ", " : ", " ~ ", "–", "—"];
    for &sep in SEPARATORS {
        if let Some((left, right)) = cleaned.split_once(sep) {
            let left_clean = clean_segment(left);
            let right_clean = clean_segment(right);
            if !left_clean.is_empty() && !right_clean.is_empty() {
                let full = format!("{left_clean} {right_clean}");
                return ParsedSong {
                    title_artist: Some(left_clean),
                    track_title: right_clean,
                    clean_full: full,
                };
            }
        }
    }

    // Artist "Track Title"
    if let Some((left, right)) = cleaned.split_once('"') {
        let left_clean = clean_segment(left);
        let right_clean = clean_segment(right.trim_end_matches('"'));
        if !left_clean.is_empty() && !right_clean.is_empty() {
            let full = format!("{left_clean} {right_clean}");
            return ParsedSong {
                title_artist: Some(left_clean),
                track_title: right_clean,
                clean_full: full,
            };
        }
    }

    let single_clean = clean_segment(&cleaned);
    ParsedSong {
        title_artist: None,
        track_title: single_clean.clone(),
        clean_full: single_clean,
    }
}

pub fn clean_title(title: &str) -> String {
    parse_track_title(title).track_title
}

/// Drops "(feat. …)", "prod. …" and promo brackets from one side of a title.
pub fn clean_segment(s: &str) -> String {
    let trimmed = s.trim().trim_matches(|c: char| {
        matches!(c, '"' | '\'' | '“' | '”' | '«' | '»' | '`' | '-' | '~' | '_')
    });
    let mut clean = remove_bracketed_noise(trimmed);
    let lower = clean.to_lowercase();
    for cut in [
        " feat.", " feat ", " ft.", " ft ", " featuring ", " prod.", " prod ", " prod. by ",
        " prod by ", " при уч.", " при уч ", " с уч.", " с уч ",
    ] {
        if let Some(pos) = lower.find(cut) {
            // `lower` may differ in byte length from `clean` for some scripts.
            if clean.is_char_boundary(pos) {
                clean.truncate(pos);
            }
            break;
        }
    }
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn remove_bracketed_noise(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        let close = match ch {
            '(' => Some(')'),
            '[' => Some(']'),
            '{' => Some('}'),
            _ => None,
        };
        if let Some(close_bracket) = close {
            let mut inside = String::new();
            let mut found_close = false;
            for inner in chars.by_ref() {
                if inner == close_bracket {
                    found_close = true;
                    break;
                }
                inside.push(inner);
            }
            if found_close {
                if is_noise_bracket(&inside) {
                    out.push(' ');
                } else {
                    out.push(ch);
                    out.push_str(&inside);
                    out.push(close_bracket);
                }
            } else {
                out.push(ch);
                out.push_str(&inside);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn is_noise_bracket(inside: &str) -> bool {
    let lower = inside.to_lowercase();
    const NOISE_WORDS: &[&str] = &[
        "video in description", "video in bio", "link in bio", "link in description",
        "link in comments", "official video", "music video", "official music video",
        "official audio", "official lyric", "lyric video", "lyrics video", "lyrics", "lyric",
        "audio", "visualizer", "official visualizer", "text video", "free dl", "free download",
        "free", "download", "stream", "out now", "premiere", "reupload", "full track",
        "full song", "original mix", "rip", "leak", "hq", "hd", "4k", "1080p", "320kbps", "flac",
        "explicit", "clean", "album version", "remaster", "remastered", "slowed", "reverb",
        "sped up", "speed up", "spedup", "speedup", "nightcore", "bass boosted", "8d audio",
        "prod", "produced by", "feat", "ft.", "ft ", "featuring", "exclusive", "unreleased",
        "snippet",
        // Russian promo & noise tags
        "премьера клипа", "премьера трека", "премьера песни", "премьера", "официальный клип",
        "клип", "текст песни", "слова песни", "караоке", "сниппет", "слив", "отрывок", "музыка",
        "трек",
    ];
    NOISE_WORDS.iter().any(|&noise| lower.contains(noise))
}

pub fn clean_artist_name(artist: &str) -> String {
    let s: String = artist
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '★' | '✔' | '✓'))
        .collect();
    let lower = s.to_lowercase();
    let cut = match lower.find(" - topic") {
        Some(pos) if s.is_char_boundary(pos) => &s[..pos],
        _ => &s,
    };
    cut.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn is_junk_uploader(artist: &str) -> bool {
    let lower = artist.trim().to_lowercase();
    if lower.is_empty() {
        return true;
    }
    if lower.starts_with("user-") && lower[5..].chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    const JUNK_MARKERS: &[&str] = &[
        "repost", "archive", "nightcore", "slowed", "sped up", "spedup", "speed up", "speedup",
        "bass boosted", "8d audio", "lyrics", "lyric video", "audio leak", "unreleased",
        "snippet", "tiktok", "daily", "vault", "plug", "vibes", "records", "beats", "mashup",
    ];
    JUNK_MARKERS.iter().any(|&m| lower.contains(m))
}

// ---------------------------------------------------------------------------
// LRC
// ---------------------------------------------------------------------------

/// Parses LRC lines like `[01:23.45] text` (a line may carry several timestamps).
/// Metadata tags such as `[ar: ...]` are skipped. Result is sorted by time.
/// Enhanced-LRC word tags (`<01:23.45>`) are stripped from the text.
pub fn parse_lrc(text: &str) -> Vec<(u64, String)> {
    parse_lrc_lines(text)
        .into_iter()
        .map(|line| (line.at, line.text))
        .collect()
}

/// Same as [`parse_lrc`], but keeps enhanced-LRC word timing (`<mm:ss.xx>word`) when present.
pub fn parse_lrc_lines(text: &str) -> Vec<SyncedLine> {
    let mut lines = Vec::new();
    for raw in text.lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();
        while let Some(tag) = rest.strip_prefix('[') {
            let Some((inside, after)) = tag.split_once(']') else {
                break;
            };
            let Some(millis) = parse_lrc_time(inside) else {
                break;
            };
            stamps.push(millis);
            rest = after;
        }
        if stamps.is_empty() {
            continue;
        }
        let (text, words) = parse_word_tags(rest);
        for at in stamps {
            lines.push(SyncedLine {
                at,
                text: text.clone(),
                words: words.clone(),
            });
        }
    }
    lines.sort_by_key(|line| line.at);
    close_word_ends(&mut lines);
    lines
}

/// Splits `<00:01.00> one <00:01.50> two` into words. Without word tags, returns the
/// trimmed text and no words.
fn parse_word_tags(rest: &str) -> (String, Vec<Word>) {
    if !rest.contains('<') {
        return (rest.trim().to_string(), Vec::new());
    }
    let mut words: Vec<Word> = Vec::new();
    let mut plain = String::new();
    let mut s = rest;
    loop {
        let Some(open) = s.find('<') else {
            push_word_text(&mut words, &mut plain, s);
            break;
        };
        push_word_text(&mut words, &mut plain, &s[..open]);
        let after = &s[open + 1..];
        match after.split_once('>') {
            Some((inside, tail)) => match parse_lrc_time(inside) {
                Some(start) => {
                    words.push(Word {
                        start,
                        end: 0,
                        text: String::new(),
                    });
                    s = tail;
                }
                None => {
                    // Not a timestamp: keep the bracket as text.
                    push_word_text(&mut words, &mut plain, "<");
                    s = after;
                }
            },
            None => {
                push_word_text(&mut words, &mut plain, &s[open..]);
                break;
            }
        }
    }
    words.retain(|word| !word.text.trim().is_empty());
    for word in &mut words {
        let had_space = word.text.ends_with(char::is_whitespace);
        let trimmed = word.text.trim().to_string();
        word.text = if had_space { format!("{trimmed} ") } else { trimmed };
    }
    // Ensure words read apart even when the source glued them.
    let count = words.len();
    for word in words.iter_mut().take(count.saturating_sub(1)) {
        if !word.text.ends_with(' ') {
            word.text.push(' ');
        }
    }
    let text = if words.is_empty() {
        plain.trim().to_string()
    } else {
        words
            .iter()
            .map(|word| word.text.as_str())
            .collect::<String>()
            .trim_end()
            .to_string()
    };
    (text, words)
}

fn push_word_text(words: &mut [Word], plain: &mut String, piece: &str) {
    match words.last_mut() {
        Some(word) => word.text.push_str(piece),
        None => plain.push_str(piece),
    }
}

/// Words with an unknown end run until the next word, the next line, or a short default.
fn close_word_ends(lines: &mut [SyncedLine]) {
    for index in 0..lines.len() {
        let next_line = lines.get(index + 1).map(|line| line.at);
        let words = &mut lines[index].words;
        for w in 0..words.len() {
            if words[w].end > words[w].start {
                continue;
            }
            let start = words[w].start;
            let end = match words.get(w + 1) {
                Some(next) => next.start,
                None => next_line
                    .filter(|&at| at > start)
                    .map_or(start + 800, |at| at.min(start + 1_500)),
            };
            words[w].end = end.max(start + 1);
        }
    }
}

/// `mm:ss.xx` (or `mm:ss` or `mm:ss.xxx`) to milliseconds.
fn parse_lrc_time(value: &str) -> Option<u64> {
    let (minutes, seconds) = value.split_once(':')?;
    let minutes: u64 = minutes.trim().parse().ok()?;
    let seconds = seconds.trim();
    if seconds.is_empty() || !seconds.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ':')
    {
        return None;
    }
    // Some files write `mm:ss:xx`.
    let seconds = seconds.replacen(':', ".", 1);
    let seconds: f64 = seconds.parse().ok()?;
    Some(minutes * 60_000 + (seconds * 1000.0).round() as u64)
}

/// Drops credit lines ("作词 : …", "Written by …") from the first seconds of a song.
pub fn strip_credits(lines: Vec<SyncedLine>) -> Vec<SyncedLine> {
    lines
        .into_iter()
        .filter(|line| {
            if line.at > 15_000 {
                return true;
            }
            let text = line.text.trim();
            let lower = text.to_lowercase();
            let is_credit = ["作词", "作曲", "编曲", "制作", "词：", "曲：", "混音", "监制"]
                .iter()
                .any(|m| text.contains(m))
                || [
                    "written by", "lyrics by", "composed by", "produced by", "music by",
                    "arranged by", "lrc by", "synced by",
                ]
                .iter()
                .any(|m| lower.starts_with(m));
            !is_credit
        })
        .collect()
}

/// True when the timed text has at least a couple of real lines.
pub fn is_usable(lines: &[SyncedLine]) -> bool {
    lines.iter().filter(|line| !line.text.trim().is_empty()).count() >= 2
}

// ---------------------------------------------------------------------------
// LRCLIB lyricsfile (YAML with word timing)
// ---------------------------------------------------------------------------

/// Parses the `lines:` section of LRCLIB's `lyricsfile` YAML:
///
/// ```yaml
/// lines:
/// - text: I've been tryna call
///   start_ms: 27170
///   end_ms: 28268
///   words:
///   - text: 'I''ve '
///     start_ms: 27209
/// ```
///
/// Only the subset LRCLIB writes is supported; anything unexpected yields `None`,
/// and the caller falls back to the line-synced LRC.
pub fn parse_lyricsfile(yaml: &str) -> Option<Vec<SyncedLine>> {
    let mut in_lines = false;
    let mut lines: Vec<SyncedLine> = Vec::new();
    let mut line_end: Vec<u64> = Vec::new();

    for raw in yaml.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        let content = raw.trim();

        if indent == 0 && !content.starts_with("- ") {
            if in_lines {
                break; // next top-level key: the lines section is over
            }
            in_lines = content == "lines:";
            continue;
        }
        if !in_lines {
            continue;
        }

        if indent == 0 {
            // "- text: …" starts a line
            let (key, value) = content.strip_prefix("- ")?.split_once(':')?;
            lines.push(SyncedLine {
                at: 0,
                text: String::new(),
                words: Vec::new(),
            });
            line_end.push(0);
            apply_line_field(lines.last_mut()?, line_end.last_mut()?, key.trim(), value)?;
        } else if let Some(word) = content.strip_prefix("- ") {
            // "  - text: …" starts a word of the current line
            let line = lines.last_mut()?;
            let (key, value) = word.split_once(':')?;
            line.words.push(Word {
                start: 0,
                end: 0,
                text: String::new(),
            });
            apply_word_field(line.words.last_mut()?, key.trim(), value)?;
        } else {
            let (key, value) = content.split_once(':')?;
            let key = key.trim();
            let line = lines.last_mut()?;
            // Word fields are indented deeper than line fields (4 vs 2).
            if indent >= 4 && !line.words.is_empty() {
                apply_word_field(line.words.last_mut()?, key, value)?;
            } else {
                apply_line_field(line, line_end.last_mut()?, key, value)?;
            }
        }
    }

    if lines.is_empty() {
        return None;
    }
    for (index, line) in lines.iter_mut().enumerate() {
        let end = line_end[index];
        let count = line.words.len();
        for w in 0..count {
            if line.words[w].end <= line.words[w].start {
                let start = line.words[w].start;
                line.words[w].end = if w + 1 < count {
                    line.words[w + 1].start
                } else if end > start {
                    end
                } else {
                    start + 600
                }
                .max(start + 1);
            }
        }
        if line.text.is_empty() {
            line.text = line
                .words
                .iter()
                .map(|word| word.text.as_str())
                .collect::<String>()
                .trim_end()
                .to_string();
        }
    }
    lines.sort_by_key(|line| line.at);
    Some(lines)
}

fn apply_line_field(line: &mut SyncedLine, end: &mut u64, key: &str, value: &str) -> Option<()> {
    match key {
        "text" => line.text = yaml_scalar(value)?,
        "start_ms" => line.at = value.trim().parse().ok()?,
        "end_ms" => *end = value.trim().parse().ok()?,
        _ => {} // "words:" and unknown fields
    }
    Some(())
}

fn apply_word_field(word: &mut Word, key: &str, value: &str) -> Option<()> {
    match key {
        "text" => word.text = yaml_scalar(value)?,
        "start_ms" => word.start = value.trim().parse().ok()?,
        "end_ms" => word.end = value.trim().parse().ok()?,
        _ => {}
    }
    Some(())
}

/// A one-line YAML scalar: plain, 'single' (with '' escapes) or "double" quoted.
fn yaml_scalar(value: &str) -> Option<String> {
    // Keep trailing spaces inside quotes; plain scalars are trimmed.
    let v = value.strip_prefix(' ').unwrap_or(value);
    let v_trim = v.trim_end();
    if let Some(inner) = v_trim.strip_prefix('\'') {
        let inner = inner.strip_suffix('\'')?;
        return Some(inner.replace("''", "'"));
    }
    if let Some(inner) = v_trim.strip_prefix('"') {
        let inner = inner.strip_suffix('"')?;
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                other => out.push(other),
            }
        }
        return Some(out);
    }
    if v_trim.starts_with('|') || v_trim.starts_with('>') {
        return None; // block scalars are not used for line text
    }
    Some(v_trim.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_enhanced_lrc_words() {
        let lines = parse_lrc_lines("[00:01.00] <00:01.00> Hello <00:01.50> world \n[00:03.00] next");
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "Hello world");
        assert_eq!(lines[0].words.len(), 2);
        assert_eq!(lines[0].words[0].text, "Hello ");
        assert_eq!(lines[0].words[0].end, 1_500);
        assert_eq!(lines[0].words[1].start, 1_500);
        assert!(lines[0].words[1].end <= 3_000);
        assert!(lines[1].words.is_empty());
    }

    #[test]
    fn parses_lyricsfile_yaml() {
        let yaml = "version: '1.0'\nmetadata:\n  title: X\nlines:\n- text: Yeah\n  start_ms: 13120\n  end_ms: 14551\n  words:\n  - text: Yeah\n    start_ms: 13159\n- text: I've been tryna call\n  start_ms: 27170\n  end_ms: 28268\n  words:\n  - text: 'I''ve '\n    start_ms: 27209\n  - text: 'been '\n    start_ms: 27598\n  - text: call\n    start_ms: 28200\nplain: |-\n  Yeah\n";
        let lines = parse_lyricsfile(yaml).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].at, 13_120);
        assert_eq!(lines[0].words[0].end, 14_551);
        assert_eq!(lines[1].words[0].text, "I've ");
        assert_eq!(lines[1].words[0].end, 27_598);
        assert_eq!(lines[1].words[2].end, 28_268);
    }

    #[test]
    fn strips_credit_lines() {
        let lines = parse_lrc_lines("[00:00.00] 作词 : X\n[00:01.00] Written by Y\n[00:05.00] real\n[00:06.00] line");
        let lines = strip_credits(lines);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "real");
    }
}
