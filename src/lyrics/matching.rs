//! Decides whether a provider's search hit is the song we are playing.
//!
//! Titles and artists are normalised before comparing: accents folded, Cyrillic
//! transliterated (so "Моргенштерн" meets "MORGENSHTERN"), `$` read as `s` (A$AP),
//! and tokens compared with a small typo tolerance. Wrong artists and far-off
//! durations are still rejected outright.

use unicode_normalization::UnicodeNormalization;

use super::parse::clean_segment;

/// Lowercase, accent-free, Latin-script version of `s`.
pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let lower = s.to_lowercase();
    let mut chars = lower.chars().peekable();
    while let Some(c) = chars.next() {
        // "кс" is how "x" usually comes back from Latin ("Макс" / "Max").
        if c == 'к' && chars.peek() == Some(&'с') {
            chars.next();
            out.push('x');
            continue;
        }
        match translit(c) {
            Some(latin) => out.push_str(latin),
            None if c == '$' => out.push('s'),
            None if c == '&' || c == '+' => out.push(' '),
            None => {
                for d in c.nfkd() {
                    if !is_combining(d) {
                        out.push(d);
                    }
                }
            }
        }
    }
    out
}

fn is_combining(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

fn translit(c: char) -> Option<&'static str> {
    Some(match c {
        'а' => "a", 'б' => "b", 'в' => "v", 'г' => "g", 'д' => "d", 'е' | 'ё' | 'э' | 'є' => "e",
        'ж' => "zh", 'з' => "z", 'и' | 'і' | 'ї' => "i", 'й' => "y", 'к' => "k", 'л' => "l",
        'м' => "m", 'н' => "n", 'о' => "o", 'п' => "p", 'р' => "r", 'с' => "s", 'т' => "t",
        'у' => "u", 'ф' => "f", 'х' => "h", 'ц' => "ts", 'ч' => "ch", 'ш' => "sh",
        'щ' => "shch", 'ъ' | 'ь' => "", 'ы' => "y", 'ю' => "yu", 'я' => "ya", 'ґ' => "g",
        _ => return None,
    })
}

/// Cleans and extracts words from a song or artist title into a canonical token list.
pub fn tokenize(s: &str) -> Vec<String> {
    normalize(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !is_stopword(w))
        .map(str::to_string)
        .collect()
}

fn is_stopword(w: &str) -> bool {
    matches!(
        w,
        "feat" | "ft" | "featuring" | "prod" | "produced" | "remaster" | "remastered"
            | "official" | "audio" | "video" | "music" | "the" | "a" | "an"
            // transliterated Russian promo words
            | "klip" | "premera" | "tekst" | "pesni"
    )
}

/// Tokens are the same word, allowing one typo in long words (two in very long ones).
fn same_token(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (la, lb) = (a.chars().count(), b.chars().count());
    let shorter = la.min(lb);
    let allowed = if shorter >= 9 {
        2
    } else if shorter >= 5 {
        1
    } else {
        return false;
    };
    if la.abs_diff(lb) > allowed {
        return false;
    }
    levenshtein(a, b) <= allowed
}

fn levenshtein(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for (i, ca) in a.chars().enumerate() {
        cur[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

fn contains_token(set: &[String], word: &str) -> bool {
    set.iter().any(|t| same_token(t, word))
}

/// Evaluates title similarity (0.0 to 1.0).
/// Target is what we're looking for, candidate is what the provider returned.
pub fn score_title(target: &str, candidate: &str) -> f64 {
    let target_tokens = tokenize(target);
    let cand_tokens = tokenize(candidate);
    score_tokens(&target_tokens, &cand_tokens)
}

fn score_tokens(target_tokens: &[String], cand_tokens: &[String]) -> f64 {
    if target_tokens.is_empty() || cand_tokens.is_empty() {
        return 0.0;
    }
    if target_tokens == cand_tokens || target_tokens.concat() == cand_tokens.concat() {
        return 1.0; // also "Mocking Bird" vs "Mockingbird"
    }

    let matched_target = target_tokens
        .iter()
        .filter(|w| contains_token(cand_tokens, w))
        .count();
    let coverage = matched_target as f64 / target_tokens.len() as f64;

    if target_tokens.len() >= 2 && coverage < 0.65 {
        return 0.0;
    }
    if target_tokens.len() == 1 && coverage < 1.0 {
        return 0.0;
    }

    // Penalty for extra words in the candidate that aren't harmless edition tags
    let extra_words = cand_tokens
        .iter()
        .filter(|w| !contains_token(target_tokens, w) && !is_harmless_extra(w))
        .count();

    let penalty = (extra_words as f64 * 0.15).min(0.5);
    (coverage - penalty).max(0.0)
}

fn is_harmless_extra(w: &str) -> bool {
    matches!(
        w,
        "version" | "explicit" | "clean" | "radio" | "edit" | "mix" | "original" | "deluxe"
            | "edition" | "mono" | "stereo" | "live" | "acoustic" | "remaster" | "remastered"
            | "cut" | "recorded" | "session" | "single" | "album" | "bonus" | "track"
    ) || w.chars().all(|c| c.is_ascii_digit()) && w.len() == 4 // "2011" in "Remastered 2011"
}

/// Evaluates artist similarity (0.0 to 1.0).
pub fn score_artist(target: &str, candidate: &str) -> f64 {
    let target_tokens = tokenize(target);
    let cand_tokens = tokenize(candidate);

    if target_tokens.is_empty() {
        return 0.5; // neutral if no target artist was given
    }
    if cand_tokens.is_empty() {
        return 0.0;
    }
    if target_tokens.concat() == cand_tokens.concat() {
        return 1.0; // "Lil Peep" vs "LilPeep"
    }

    let matched = target_tokens
        .iter()
        .filter(|w| contains_token(&cand_tokens, w))
        .count();
    let coverage = matched as f64 / target_tokens.len() as f64;

    // Reverse too: target "Artist1 & Artist2", candidate only the primary artist
    let rev_matched = cand_tokens
        .iter()
        .filter(|w| contains_token(&target_tokens, w))
        .count();
    let rev_coverage = rev_matched as f64 / cand_tokens.len() as f64;

    coverage.max(rev_coverage)
}

/// Evaluates duration difference (0.0 to 1.0).
pub fn score_duration(cand_dur_ms: u64, target_dur_ms: u64) -> f64 {
    if target_dur_ms == 0 || cand_dur_ms == 0 {
        return 0.85; // neutral if duration unknown
    }
    let diff_s = cand_dur_ms.abs_diff(target_dur_ms) as f64 / 1000.0;

    if diff_s <= 3.0 {
        1.0
    } else if diff_s <= 6.0 {
        0.9
    } else if diff_s <= 9.0 {
        0.75
    } else if diff_s <= 12.0 {
        0.5
    } else {
        0.0 // Reject if difference > 12 seconds
    }
}

/// Overall match evaluation. Returns Some(total_score) ONLY if the candidate meets
/// strict accuracy standards.
pub fn evaluate_candidate(
    target_track: &str,
    target_artist: Option<&str>,
    cand_track: &str,
    cand_artist: &str,
    cand_dur_ms: u64,
    target_dur_ms: u64,
) -> Option<f64> {
    let target_artist = target_artist.filter(|a| !a.trim().is_empty());

    // Providers append "(feat. X)" / "[Remastered]"; compare the bare titles.
    let cand_clean = clean_segment(cand_track);
    let cand_tokens = tokenize(if cand_clean.is_empty() { cand_track } else { &cand_clean });
    let target_tokens = tokenize(target_track);
    let mut title_score = score_tokens(&target_tokens, &cand_tokens);

    // SoundCloud titles often repeat the artist: "Eminem Mockingbird" by "Eminem".
    if title_score < 1.0 {
        if let Some(artist) = target_artist {
            let artist_tokens = tokenize(artist);
            let without: Vec<String> = target_tokens
                .iter()
                .filter(|t| !contains_token(&artist_tokens, t))
                .cloned()
                .collect();
            if !without.is_empty() && without.len() < target_tokens.len() {
                title_score = title_score.max(score_tokens(&without, &cand_tokens));
            }
        }
    }
    if title_score < 0.65 {
        return None;
    }

    let dur_score = score_duration(cand_dur_ms, target_dur_ms);
    if target_dur_ms > 0 && dur_score <= 0.0 {
        return None;
    }

    if let Some(target_art) = target_artist {
        let artist_score = score_artist(target_art, cand_artist);
        // A named artist MUST match: never take the same title by someone else.
        if artist_score < 0.45 {
            return None;
        }

        let total = title_score * 0.45 + artist_score * 0.40 + dur_score * 0.15;
        (total >= 0.70).then_some(total)
    } else {
        // No target artist known: require high title match and close duration match
        let is_single_word = target_tokens.len() <= 1;
        if is_single_word && target_dur_ms > 0 {
            // Short titles like "Intro", "Home", "Sorry" are ambiguous without an artist.
            if cand_dur_ms == 0 || cand_dur_ms.abs_diff(target_dur_ms) > 4_000 {
                return None;
            }
        }

        let total = title_score * 0.70 + dur_score * 0.30;
        (total >= 0.75).then_some(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transliteration_matches_scripts() {
        assert!(score_artist("Моргенштерн", "MORGENSHTERN") >= 0.99);
        assert!(score_artist("Макс Корж", "Max Korzh") >= 0.99);
        assert!(score_artist("A$AP Rocky", "ASAP Rocky") >= 0.99);
        assert!(score_artist("Beyoncé", "Beyonce") >= 0.99);
    }

    #[test]
    fn tolerates_spacing_and_typos() {
        assert_eq!(score_title("Mocking Bird", "Mockingbird"), 1.0);
        assert!(score_title("Bohemian Rhapsodey", "Bohemian Rhapsody") > 0.9);
        // Short words get no typo tolerance.
        assert_eq!(score_title("Home", "Hope"), 0.0);
    }

    #[test]
    fn strips_feat_and_artist_from_titles() {
        assert!(evaluate_candidate("Mockingbird", Some("Eminem"), "Mockingbird (feat. X)", "Eminem", 250_000, 250_000).is_some());
        assert!(evaluate_candidate("Eminem Mockingbird", Some("Eminem"), "Mockingbird", "Eminem", 250_000, 250_000).is_some());
    }

    #[test]
    fn single_word_without_artist_needs_duration() {
        assert!(evaluate_candidate("Intro", None, "Intro", "Someone", 0, 100_000).is_none());
        assert!(evaluate_candidate("Intro", None, "Intro", "Someone", 101_000, 100_000).is_some());
    }
}
