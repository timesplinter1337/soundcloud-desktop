use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};

use crate::api::Track;
use crate::client_id;

const HISTORY_LIMIT: usize = 200;
const RECENT_SEARCHES: usize = 6;

/// Genres offered during first-run setup; values are SoundCloud genre tags.
pub const GENRES: [&str; 18] = [
    "lofi",
    "hip-hop",
    "electronic",
    "house",
    "techno",
    "phonk",
    "pop",
    "rock",
    "indie",
    "r&b",
    "jazz",
    "ambient",
    "drum & bass",
    "dubstep",
    "trap",
    "classical",
    "metal",
    "chill",
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

/// Everything the app keeps between launches. Missing fields fall back to defaults,
/// so older files keep loading after new settings are added.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Library {
    pub onboarded: bool,
    pub genres: Vec<String>,
    pub volume: f32,
    pub autoplay: bool,
    pub shuffle: bool,
    pub repeat: Repeat,
    /// Newest first. Local likes.
    pub likes: Vec<Track>,
    /// Newest first. SoundCloud cloud likes.
    pub soundcloud_likes: Vec<Track>,
    /// Newest first, one entry per track.
    pub history: Vec<Track>,
    /// Playlists kept on this computer, oldest first.
    pub playlists: Vec<LocalPlaylist>,
    /// Like target preference: 0 = ask every time, 1 = local only, 2 = soundcloud
    pub like_target: u8,
    /// Search queries, newest first.
    pub recent_searches: Vec<String>,
    /// When each track in `history` was last played (Unix seconds), by track id.
    pub played_at: HashMap<u64, u64>,
    /// Song texts the user added for a track: LRC or plain text, by track id.
    pub user_lyrics: HashMap<u64, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LocalPlaylist {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub tracks: Vec<Track>,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            onboarded: false,
            genres: Vec::new(),
            volume: 0.8,
            autoplay: true,
            shuffle: false,
            repeat: Repeat::Off,
            likes: Vec::new(),
            soundcloud_likes: Vec::new(),
            history: Vec::new(),
            playlists: Vec::new(),
            like_target: 0,
            recent_searches: Vec::new(),
            played_at: HashMap::new(),
            user_lyrics: HashMap::new(),
        }
    }
}

impl Library {
    /// Loads the saved library; a missing or unreadable file starts fresh (and keeps a
    /// copy of the broken file so nothing is silently lost).
    pub fn load() -> Self {
        let Some(path) = path() else {
            return Self::default();
        };
        let Ok(text) = fs::read_to_string(&path) else {
            return Self::default();
        };
        // Tracks saved before titles were normalized get fixed on load.
        match serde_json::from_str(&crate::api::to_nfc(&text)) {
            Ok(library) => library,
            Err(_) => {
                let _ = fs::copy(&path, path.with_extension("json.broken"));
                Self::default()
            }
        }
    }

    /// Writes to a temp file first so a crash mid-save cannot corrupt the library.
    pub fn save(&self) -> Result<()> {
        let path = path().ok_or_else(|| anyhow!("не удалось определить папку данных"))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).context("создание папки данных")?;
        }
        let text = serde_json::to_string(self).context("сериализация библиотеки")?;
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, text).context("запись библиотеки")?;
        fs::rename(&temp, &path).context("сохранение библиотеки")?;
        Ok(())
    }

    pub fn is_liked(&self, track_id: u64) -> bool {
        self.likes.iter().any(|track| track.id == track_id)
            || self.soundcloud_likes.iter().any(|track| track.id == track_id)
    }

    pub fn is_soundcloud_liked(&self, track_id: u64) -> bool {
        self.soundcloud_likes.iter().any(|track| track.id == track_id)
    }

    pub fn is_local_liked(&self, track_id: u64) -> bool {
        self.likes.iter().any(|track| track.id == track_id)
    }

    /// Removes like from both local and cloud lists if present.
    /// Returns (was_local, was_cloud).
    pub fn remove_like(&mut self, track_id: u64) -> (bool, bool) {
        let had_local = if let Some(index) = self.likes.iter().position(|liked| liked.id == track_id) {
            self.likes.remove(index);
            true
        } else {
            false
        };
        let had_cloud = if let Some(index) = self.soundcloud_likes.iter().position(|liked| liked.id == track_id) {
            self.soundcloud_likes.remove(index);
            true
        } else {
            false
        };
        (had_local, had_cloud)
    }

    /// Returns whether the track is liked after the toggle.
    pub fn toggle_like(&mut self, track: &Track) -> bool {
        if self.is_liked(track.id) {
            self.remove_like(track.id);
            false
        } else {
            self.likes.insert(0, track.clone());
            true
        }
    }

    /// `now` is the time it was played, in Unix seconds.
    pub fn push_history(&mut self, track: &Track, now: u64) {
        self.history.retain(|played| played.id != track.id);
        self.history.insert(0, track.clone());
        self.history.truncate(HISTORY_LIMIT);
        self.played_at.insert(track.id, now);
        let kept: std::collections::HashSet<u64> = self.history.iter().map(|track| track.id).collect();
        self.played_at.retain(|id, _| kept.contains(id));
    }

    /// Remembers a search; the same query moves to the front.
    pub fn push_search(&mut self, query: &str) {
        let key = query.to_lowercase();
        self.recent_searches.retain(|old| old.to_lowercase() != key);
        self.recent_searches.insert(0, query.to_string());
        self.recent_searches.truncate(RECENT_SEARCHES);
    }

    pub fn playlist(&self, id: u64) -> Option<&LocalPlaylist> {
        self.playlists.iter().find(|playlist| playlist.id == id)
    }

    fn playlist_mut(&mut self, id: u64) -> Option<&mut LocalPlaylist> {
        self.playlists.iter_mut().find(|playlist| playlist.id == id)
    }

    /// Creates an empty playlist and returns its id.
    pub fn create_playlist(&mut self, name: &str) -> u64 {
        let id = self.playlists.iter().map(|playlist| playlist.id).max().unwrap_or(0) + 1;
        self.playlists.push(LocalPlaylist {
            id,
            name: name.to_string(),
            tracks: Vec::new(),
        });
        id
    }

    /// Appends the track unless it is already there; returns whether it was added.
    pub fn add_to_playlist(&mut self, id: u64, track: &Track) -> bool {
        match self.playlist_mut(id) {
            Some(playlist) if !playlist.tracks.iter().any(|saved| saved.id == track.id) => {
                playlist.tracks.push(track.clone());
                true
            }
            _ => false,
        }
    }

    pub fn remove_from_playlist(&mut self, id: u64, track_id: u64) {
        if let Some(playlist) = self.playlist_mut(id) {
            playlist.tracks.retain(|track| track.id != track_id);
        }
    }

    pub fn rename_playlist(&mut self, id: u64, name: &str) {
        let name = name.trim();
        if let (Some(playlist), false) = (self.playlist_mut(id), name.is_empty()) {
            playlist.name = name.to_string();
        }
    }

    pub fn delete_playlist(&mut self, id: u64) {
        self.playlists.retain(|playlist| playlist.id != id);
    }
}

fn path() -> Option<PathBuf> {
    Some(client_id::app_dir()?.join("library.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: u64) -> Track {
        serde_json::from_value(serde_json::json!({ "id": id })).unwrap()
    }

    #[test]
    fn history_is_deduplicated_newest_first() {
        let mut library = Library::default();
        library.push_history(&track(1), 10);
        library.push_history(&track(2), 20);
        library.push_history(&track(1), 30);
        let ids: Vec<u64> = library.history.iter().map(|track| track.id).collect();
        assert_eq!(ids, vec![1, 2]);
        assert_eq!(library.played_at.get(&1), Some(&30));
    }

    #[test]
    fn searches_are_deduplicated_newest_first() {
        let mut library = Library::default();
        for query in ["lofi", "House", "LOFI", "a", "b", "c", "d", "e"] {
            library.push_search(query);
        }
        assert_eq!(library.recent_searches, vec!["e", "d", "c", "b", "a", "LOFI"]);
    }

    #[test]
    fn like_toggles() {
        let mut library = Library::default();
        assert!(library.toggle_like(&track(7)));
        assert!(library.is_liked(7));
        assert!(!library.toggle_like(&track(7)));
        assert!(!library.is_liked(7));
    }

    #[test]
    fn local_playlists() {
        let mut library = Library::default();
        let first = library.create_playlist("Вечер");
        let second = library.create_playlist("Утро");
        assert_ne!(first, second);

        assert!(library.add_to_playlist(first, &track(1)));
        assert!(!library.add_to_playlist(first, &track(1)), "no duplicates");
        assert!(library.add_to_playlist(first, &track(2)));
        library.remove_from_playlist(first, 1);
        let ids: Vec<u64> = library.playlist(first).unwrap().tracks.iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![2]);

        library.rename_playlist(first, "  Ночь ");
        library.rename_playlist(first, "   ");
        assert_eq!(library.playlist(first).unwrap().name, "Ночь");

        library.delete_playlist(first);
        assert!(library.playlist(first).is_none());
        // Ids are not reused while a later playlist exists.
        assert_eq!(library.create_playlist("x"), second + 1);
    }

    #[test]
    fn old_files_get_new_defaults() {
        let library: Library = serde_json::from_str(r#"{"onboarded":true}"#).unwrap();
        assert!(library.onboarded);
        assert!(library.autoplay);
        assert_eq!(library.volume, 0.8);
    }
}
