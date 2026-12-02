use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://api-v2.soundcloud.com";
/// `/tracks?ids=` accepts at most this many ids per request.
const IDS_PER_REQUEST: usize = 50;

#[derive(Debug, Clone, Deserialize)]
pub struct SearchResponse<T = Track> {
    #[serde(default = "Vec::new")]
    pub collection: Vec<T>,
    #[serde(default)]
    pub total_results: Option<u64>,
    /// Cursor URL for the next page, if there is one.
    #[serde(default)]
    pub next_href: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Track {
    pub id: u64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub duration: u64,
    #[serde(default)]
    pub permalink_url: Option<String>,
    #[serde(default)]
    pub artwork_url: Option<String>,
    #[serde(default)]
    pub streamable: Option<bool>,
    #[serde(default)]
    pub policy: Option<String>,
    #[serde(default)]
    pub monetization_model: Option<String>,
    #[serde(default)]
    pub snipped: Option<bool>,
    #[serde(default)]
    pub user: User,
    #[serde(default)]
    pub media: Option<Media>,
    #[serde(default)]
    pub track_authorization: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub playback_count: Option<u64>,
    #[serde(default)]
    pub likes_count: Option<u64>,
    #[serde(default)]
    pub reposts_count: Option<u64>,
    #[serde(default)]
    pub comment_count: Option<u64>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub tag_list: Option<String>,
    #[serde(default)]
    pub waveform_url: Option<String>,
}

impl Track {
    /// Tags as SoundCloud stores them: space-separated, multi-word tags in quotes.
    pub fn tags(&self) -> Vec<String> {
        let mut tags = Vec::new();
        let mut rest = self.tag_list.as_deref().unwrap_or_default().trim();
        while !rest.is_empty() {
            let (tag, tail) = match rest.strip_prefix('"') {
                Some(quoted) => quoted.split_once('"').unwrap_or((quoted, "")),
                None => rest.split_once(' ').unwrap_or((rest, "")),
            };
            if !tag.trim().is_empty() {
                tags.push(tag.trim().to_string());
            }
            rest = tail.trim_start();
        }
        tags
    }

    pub fn artist(&self) -> &str {
        if self.user.username.is_empty() {
            "неизвестный автор"
        } else {
            &self.user.username
        }
    }

    pub fn duration_text(&self) -> String {
        format_duration_ms(self.duration)
    }

    /// Track artwork, falling back to the uploader's avatar like the web player does.
    pub fn artwork(&self) -> Option<&str> {
        self.artwork_url.as_deref().or(self.user.avatar_url.as_deref())
    }

    /// Playlist stubs carry only an id; they must be fetched before they can play.
    pub fn is_stub(&self) -> bool {
        self.media.is_none()
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct User {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub permalink_url: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub followers_count: Option<u64>,
    #[serde(default)]
    pub track_count: Option<u64>,
    #[serde(default)]
    pub followings_count: Option<u64>,
    #[serde(default)]
    pub likes_count: Option<u64>,
    #[serde(default)]
    pub playlist_count: Option<u64>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub country_code: Option<String>,
    #[serde(default)]
    pub verified: bool,
    #[serde(default)]
    pub visuals: Option<Visuals>,
}

impl User {
    /// Profile banner, sized like the web profile header.
    pub fn banner(&self) -> Option<String> {
        let visual = self.visuals.as_ref()?.visuals.first()?;
        Some(visual.visual_url.replace("-original.", "-t1240x260."))
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Visuals {
    #[serde(default)]
    pub visuals: Vec<Visual>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Visual {
    pub visual_url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Comment {
    #[serde(default)]
    pub body: String,
    /// Position in the track, in milliseconds.
    #[serde(default)]
    pub timestamp: Option<u64>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub user: User,
}

/// Lists shown on a track page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackSection {
    Comments,
    Likers,
    Playlists,
    Related,
}

impl TrackSection {
    fn path(self, track_id: u64) -> String {
        match self {
            Self::Comments => format!("/tracks/{track_id}/comments?threaded=1&filter_replies=0"),
            Self::Likers => format!("/tracks/{track_id}/likers"),
            Self::Playlists => format!("/tracks/{track_id}/playlists_without_albums"),
            Self::Related => format!("/tracks/{track_id}/related"),
        }
    }
}

/// A like or repost: either a track or a playlist.
#[derive(Debug, Clone, Deserialize)]
pub struct Activity {
    #[serde(default)]
    pub track: Option<Track>,
    #[serde(default)]
    pub playlist: Option<Playlist>,
}

/// Sections of an artist profile, as tabs on the web profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UserSection {
    TopTracks,
    Tracks,
    Albums,
    Playlists,
    Reposts,
    Likes,
    Followings,
    Followers,
}

impl UserSection {
    fn path(self, user_id: u64) -> String {
        match self {
            Self::TopTracks => format!("/users/{user_id}/toptracks"),
            Self::Tracks => format!("/users/{user_id}/tracks"),
            Self::Albums => format!("/users/{user_id}/albums"),
            Self::Playlists => format!("/users/{user_id}/playlists_without_albums"),
            Self::Reposts => format!("/stream/users/{user_id}/reposts"),
            Self::Likes => format!("/users/{user_id}/likes"),
            Self::Followings => format!("/users/{user_id}/followings"),
            Self::Followers => format!("/users/{user_id}/followers"),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Playlist {
    pub id: u64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artwork_url: Option<String>,
    #[serde(default)]
    pub user: User,
    #[serde(default)]
    pub track_count: Option<u64>,
    #[serde(default)]
    pub tracks: Vec<Track>,
}

impl Playlist {
    pub fn artwork(&self) -> Option<&str> {
        self.artwork_url
            .as_deref()
            .or_else(|| self.tracks.iter().find_map(Track::artwork))
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Media {
    #[serde(default)]
    pub transcodings: Vec<Transcoding>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Transcoding {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub format: TranscodingFormat,
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub snipped: Option<bool>,
    #[serde(default)]
    pub quality: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TranscodingFormat {
    #[serde(default)]
    pub protocol: String,
    #[serde(default)]
    pub mime_type: String,
}

#[derive(Debug, Clone, Deserialize)]
struct StreamResponse {
    #[serde(default)]
    url: Option<String>,
}

#[derive(Debug, Clone)]
pub enum StreamSource {
    /// Signed HLS playlist (`application/vnd.apple.mpegurl`).
    Hls(String),
    /// Direct progressive file, normally MP3.
    Progressive(String),
}

pub fn search(
    agent: &ureq::Agent,
    client_id: &str,
    query: &str,
    limit: u32,
) -> Result<SearchResponse> {
    let path = format!(
        "/search/tracks?q={}&limit={limit}&offset=0",
        urlencoding::encode(query)
    );
    get_public_json(agent, client_id, &path, "поиск треков")
}

pub fn search_users(
    agent: &ureq::Agent,
    client_id: &str,
    query: &str,
    limit: u32,
) -> Result<SearchResponse<User>> {
    let path = format!("/search/users?q={}&limit={limit}", urlencoding::encode(query));
    get_public_json(agent, client_id, &path, "поиск артистов")
}

pub fn search_playlists(
    agent: &ureq::Agent,
    client_id: &str,
    query: &str,
    limit: u32,
) -> Result<SearchResponse<Playlist>> {
    let path = format!(
        "/search/playlists_without_albums?q={}&limit={limit}",
        urlencoding::encode(query)
    );
    get_public_json(agent, client_id, &path, "поиск плейлистов")
}

/// Popular tracks tagged with a genre (what the web "discover" shelves show).
pub fn genre_tracks(
    agent: &ureq::Agent,
    client_id: &str,
    genre: &str,
    limit: u32,
) -> Result<SearchResponse> {
    let path = format!(
        "/search/tracks?q=*&filter.genre_or_tag={}&limit={limit}",
        urlencoding::encode(genre)
    );
    get_json(agent, client_id, &path, "подборка по жанру")
}

/// Full track (lists can carry only a part of it).
pub fn track(agent: &ureq::Agent, client_id: &str, track_id: u64) -> Result<Track> {
    get_json(agent, client_id, &format!("/tracks/{track_id}"), "трек")
}

/// One page of a track page list; pass the previous page's `next_href` to continue.
/// `T` is `Comment`, `User`, `Playlist` or `Track`, depending on the section.
pub fn track_section<T: for<'de> Deserialize<'de>>(
    agent: &ureq::Agent,
    client_id: &str,
    track_id: u64,
    section: TrackSection,
    limit: u32,
    next: Option<&str>,
) -> Result<SearchResponse<T>> {
    let path = match next {
        Some(next) => next.to_string(),
        None => with_query(&section.path(track_id), &[("limit", &limit.to_string())]),
    };
    get_json(agent, client_id, &path, "данные трека")
}

#[derive(Deserialize)]
struct WaveformData {
    #[serde(default)]
    height: f32,
    #[serde(default)]
    samples: Vec<f32>,
}

/// Waveform peaks normalized to 0..1. SoundCloud serves them as JSON next to the PNG.
pub fn waveform(agent: &ureq::Agent, url: &str) -> Result<Vec<f32>> {
    let url = url.replace(".png", ".json");
    let body = agent
        .get(&url)
        .call()
        .context("загрузка волны")?
        .into_string()
        .context("чтение волны")?;
    let data: WaveformData = parse_json(&body)?;
    Ok(shape_peaks(&data.samples, data.height))
}

/// Loud masters sit at 80–100 % of the scale, which draws as a flat block. Like the web
/// player, scale to the track's own loudest point and spread the top of the range with a
/// curve, so 0.9 → 0.79 and 0.7 → 0.46 while quiet parts stay quiet.
fn shape_peaks(samples: &[f32], height: f32) -> Vec<f32> {
    let loudest = samples.iter().copied().fold(0.0, f32::max).max(height.max(1.0) * 0.05);
    samples.iter().map(|sample| (sample / loudest).clamp(0.0, 1.0).powf(2.2)).collect()
}

#[cfg(test)]
mod wave_tests {
    #[test]
    fn loud_master_keeps_its_dynamics() {
        let peaks = super::shape_peaks(&[126.0, 140.0, 98.0, 14.0], 140.0);
        assert!((peaks[1] - 1.0).abs() < 1e-4);
        assert!(peaks[0] < 0.8 && peaks[2] < 0.5 && peaks[3] < 0.01);
    }
}

pub use crate::lyrics::{
    clean_artist_name, clean_title, is_junk_uploader, lyrics, parse_lrc, parse_track_title,
    Lyrics, LyricsSource, ParsedSong, SyncedLine, Word,
};

/// Full profile (the search results carry only a part of it).
pub fn user(agent: &ureq::Agent, client_id: &str, user_id: u64) -> Result<User> {
    get_json(agent, client_id, &format!("/users/{user_id}"), "профиль артиста")
}

/// One page of a profile section; pass the previous page's `next_href` to continue.
/// `T` is `Track`, `Playlist`, `Activity` or `User`, depending on the section.
pub fn user_section<T: for<'de> Deserialize<'de>>(
    agent: &ureq::Agent,
    client_id: &str,
    user_id: u64,
    section: UserSection,
    limit: u32,
    next: Option<&str>,
) -> Result<SearchResponse<T>> {
    let path = match next {
        Some(next) => next.to_string(),
        None => format!("{}?limit={limit}", section.path(user_id)),
    };
    get_json(agent, client_id, &path, "раздел профиля")
}

#[derive(Deserialize)]
struct LikeItem {
    #[allow(dead_code)]
    #[serde(default)]
    created_at: Option<String>,
    #[allow(dead_code)]
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    track: Option<Track>,
}

#[derive(Deserialize)]
struct LikesCollectionResponse {
    #[serde(default)]
    collection: Vec<LikeItem>,
    #[serde(default)]
    next_href: Option<String>,
}

/// Выгружает все треки из раздела «Лайки» пользователя SoundCloud.
/// Автоматически обрабатывает пагинацию через `next_href`.
pub fn fetch_all_user_likes(
    agent: &ureq::Agent,
    client_id: &str,
    user_id: u64,
) -> Result<Vec<Track>> {
    let mut tracks = Vec::new();
    let mut url_opt = Some(format!("https://api-v2.soundcloud.com/users/{user_id}/track_likes?limit=50"));

    while let Some(current_url) = url_opt.take() {
        let base_url = if current_url.contains("client_id=") {
            current_url
        } else if current_url.contains('?') {
            format!("{current_url}&client_id={client_id}")
        } else {
            format!("{current_url}?client_id={client_id}")
        };

        let mut req = agent.get(&base_url).set("Accept", "application/json");
        if let Some(token) = crate::auth::get_token() {
            req = req.set("Authorization", &format!("OAuth {token}"));
        }

        let resp_str = req
            .call()
            .context("запрос списка лайков с SoundCloud")?
            .into_string()
            .context("чтение ответа списка лайков")?;

        let parsed: LikesCollectionResponse = serde_json::from_str(&resp_str)
            .context("парсинг списка лайков")?;

        let count_on_page = parsed.collection.len();
        for item in parsed.collection {
            if let Some(track) = item.track {
                if !tracks.iter().any(|existing: &Track| existing.id == track.id) {
                    tracks.push(track);
                }
            }
        }

        if count_on_page > 0 {
            url_opt = parsed.next_href;
        }
    }

    Ok(tracks)
}

pub fn related_tracks(
    agent: &ureq::Agent,
    client_id: &str,
    track_id: u64,
    limit: u32,
) -> Result<SearchResponse> {
    let path = format!("/tracks/{track_id}/related?limit={limit}");
    get_json(agent, client_id, &path, "похожие треки")
}

/// Full playlist with every track playable (stubs are fetched by id).
pub fn playlist(agent: &ureq::Agent, client_id: &str, playlist_id: u64) -> Result<Playlist> {
    let mut playlist: Playlist =
        get_json(agent, client_id, &format!("/playlists/{playlist_id}"), "плейлист")?;

    let stub_ids: Vec<u64> = playlist
        .tracks
        .iter()
        .filter(|track| track.is_stub())
        .map(|track| track.id)
        .collect();
    let mut full = tracks_by_ids(agent, client_id, &stub_ids)?;

    // Keep playlist order; drop stubs the API refused to return (private/removed).
    playlist.tracks = playlist
        .tracks
        .into_iter()
        .filter_map(|track| {
            if !track.is_stub() {
                return Some(track);
            }
            let index = full.iter().position(|candidate| candidate.id == track.id)?;
            Some(full.swap_remove(index))
        })
        .collect();
    Ok(playlist)
}

/// A playlist (or album) from a SoundCloud link, with every track loaded. Short
/// `on.soundcloud.com` share links are followed to the full address first.
pub fn playlist_from_link(agent: &ureq::Agent, client_id: &str, link: &str) -> Result<Playlist> {
    let link = link.trim();
    if !link.contains("soundcloud.com/") {
        return Err(anyhow!("это не ссылка на SoundCloud"));
    }
    let full = if link.contains("on.soundcloud.com/") {
        agent
            .get(link)
            .call()
            .context("открытие короткой ссылки")?
            .get_url()
            .to_string()
    } else {
        link.to_string()
    };

    #[derive(Deserialize)]
    struct Resolved {
        #[serde(default)]
        kind: String,
        id: u64,
    }
    let path = format!("/resolve?url={}", urlencoding::encode(&full));
    let resolved: Resolved = get_json(agent, client_id, &path, "разбор ссылки")?;
    match resolved.kind.as_str() {
        "playlist" => playlist(agent, client_id, resolved.id),
        "track" => Err(anyhow!("это ссылка на трек, а нужна ссылка на плейлист")),
        "user" => Err(anyhow!("это ссылка на профиль, а нужна ссылка на плейлист")),
        other => Err(anyhow!("по ссылке не плейлист ({other})")),
    }
}

pub fn tracks_by_ids(agent: &ureq::Agent, client_id: &str, ids: &[u64]) -> Result<Vec<Track>> {
    let mut tracks = Vec::with_capacity(ids.len());
    for chunk in ids.chunks(IDS_PER_REQUEST) {
        let ids = chunk
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let part: Vec<Track> =
            get_json(agent, client_id, &format!("/tracks?ids={ids}"), "загрузка треков")?;
        tracks.extend(part);
    }
    Ok(tracks)
}

/// Оценивает качество транскодинга. Чем выше число, тем выше битрейт.
/// 256k AAC (Go+ HQ, студийный эквивалент 320k MP3) / явный 320k -> 1000
/// 160k AAC (SQ) -> 800
/// 128k MP3 -> 500
/// 96k AAC (LQ) -> 300
fn transcoding_quality_score(t: &Transcoding) -> u32 {
    let preset = t.preset.as_deref().unwrap_or_default();
    let quality = t.quality.as_deref().unwrap_or_default();
    let mime = t.format.mime_type.to_ascii_lowercase();

    // Плейлисты abr_sq на api-v2 не являются прямыми аудиопотоками и отдают 404
    if preset.starts_with("abr") || mime == "audio/mpegurl" {
        return 0;
    }

    // 1. Максимальное качество: 256k AAC (Go+ HQ, студийный эквивалент 320k MP3) или явный 320k
    if preset.contains("256k")
        || preset.contains("320k")
        || (quality.eq_ignore_ascii_case("hq") && !preset.contains("96k"))
    {
        return 1000;
    }

    // 2. Высокое стандартное качество: 160k AAC
    if (preset.contains("160k") || quality.eq_ignore_ascii_case("sq"))
        && (mime.contains("mp4") || mime.contains("aac"))
    {
        return 800;
    }

    // 3. Стандартный MP3 (128k - 320k progressive / hls)
    if preset.contains("mp3") || mime == "audio/mpeg" || mime.starts_with("audio/mpeg;") {
        return 500;
    }

    // 4. Обычный AAC 96k (стандартный SoundCloud HLS поток)
    if preset.contains("96k")
        || quality.eq_ignore_ascii_case("lq")
        || mime.contains("mp4")
        || mime.contains("aac")
    {
        return 300;
    }

    100
}

/// Находит все чистые и поддерживаемые транскодинги, отсортированные по убыванию качества
/// (начиная с максимального: 256k AAC / 320k MP3 / 160k AAC).
pub fn clean_transcodings(track: &Track) -> Vec<&Transcoding> {
    let Some(media) = track.media.as_ref() else {
        return Vec::new();
    };
    let is_short = track.duration <= 35_000;

    let mut list: Vec<&Transcoding> = media
        .transcodings
        .iter()
        .filter(|t| {
            let proto = t.format.protocol.to_ascii_lowercase();
            let is_proto_ok = proto == "hls" || proto == "progressive";
            if !is_proto_ok || t.url.is_empty() {
                return false;
            }

            // DRM протоколы отсекаются
            if proto.contains("encrypted") || proto.contains("drm") {
                return false;
            }

            let mime = t.format.mime_type.to_ascii_lowercase();
            let preset = t.preset.as_deref().unwrap_or_default();

            // abr_sq и mpegurl плейлисты не являются потоками и отдают 404
            if preset.starts_with("abr") || mime == "audio/mpegurl" {
                return false;
            }

            // Поддерживаемые декодером форматы (AAC в fMP4/MP4, MP3)
            let is_supported =
                mime.contains("mp4") || mime.contains("aac") || mime.contains("mpeg");
            if !is_supported {
                return false;
            }

            // Не должен быть snipped (превью), если только сам трек не короткий от природы
            let is_not_snipped = t.snipped != Some(true) || is_short;
            is_not_snipped
        })
        .collect();

    list.sort_by_key(|t| std::cmp::Reverse(transcoding_quality_score(t)));
    list
}

/// Выбирает транскодинг с МАКСИМАЛЬНЫМ битрейтом и качеством звука.
fn find_clean_transcoding(track: &Track) -> Option<&Transcoding> {
    clean_transcodings(track).into_iter().next()
}

fn fetch_stream_from_transcoding(
    agent: &ureq::Agent,
    client_id: &str,
    track: &Track,
    transcoding: &Transcoding,
) -> Result<StreamSource> {
    let authorization = track
        .track_authorization
        .as_deref()
        .ok_or_else(|| anyhow!("в ответе API нет track_authorization"))?;

    let url = with_query(
        &transcoding.url,
        &[
            ("client_id", client_id),
            ("track_authorization", authorization),
        ],
    );

    let mut req = agent.get(&url).set("Accept", "application/json");
    if let Some(token) = crate::auth::get_token() {
        req = req.set("Authorization", &format!("OAuth {token}"));
    }

    let body = req
        .call()
        .context("получение подписанного URL потока")?
        .into_string()
        .context("чтение ответа транскодинга")?;

    let response: StreamResponse = parse_json(&body)?;
    let signed_url = response
        .url
        .filter(|value| !value.is_empty())
        .ok_or_else(|| anyhow!("SoundCloud вернул пустой URL потока"))?;

    let is_hls =
        transcoding.format.protocol.eq_ignore_ascii_case("hls") || signed_url.contains(".m3u8");

    if is_hls {
        Ok(StreamSource::Hls(signed_url))
    } else {
        Ok(StreamSource::Progressive(signed_url))
    }
}

/// Очищает заголовок трека от лишнего студийного мусора для точного поиска дубликатов.
fn clean_track_title(title: &str) -> String {
    let mut clean = title.to_string();
    let noise = [
        "(Album Version Explicit)",
        "(Album Version)",
        "(Explicit Version)",
        "(Explicit)",
        "[Explicit]",
        "(Clean Version)",
        "(Clean)",
        "[Clean]",
        "(Official Audio)",
        "[Official Audio]",
        "(Official Music Video)",
        "[Official Music Video]",
        "(Official Video)",
        "[Official Video]",
        "(Music Video)",
        "[Music Video]",
        "(Visualizer)",
        "[Visualizer]",
        "(Lyric Video)",
        "[Lyric Video]",
        "(Official Lyric Video)",
        "[Official Lyric Video]",
        "(Lyrics)",
        "[Lyrics]",
        "(Audio)",
        "[Audio]",
    ];
    for n in noise {
        clean = clean.replace(n, "");
    }
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Вычисляет штрафной балл кандидата для подстановки потока. Чем меньше балл, тем лучше совпадение.
fn score_candidate(orig: &Track, candidate: &Track) -> u64 {
    let is_orig_snipped = orig.policy.as_deref() == Some("SNIP")
        || orig.snipped == Some(true)
        || orig.duration <= 35_000;

    // Если кандидат сам является 30-секундным огрызком (превью), отсекаем его
    if candidate.duration <= 35_000 || candidate.snipped == Some(true) {
        return 999_999;
    }

    let orig_dur_s = (orig.duration / 1000) as i64;
    let cand_dur_s = (candidate.duration / 1000) as i64;

    let mut score = if is_orig_snipped {
        // Исходный трек был обрезан до превью. Предпочитаем нормальную песню (2-6 минут)
        if (120..=360).contains(&cand_dur_s) {
            0
        } else {
            (cand_dur_s - 210).unsigned_abs() * 5
        }
    } else {
        (orig_dur_s - cand_dur_s).unsigned_abs() * 10
    };

    let orig_lower = orig.title.to_lowercase();
    let cand_lower = candidate.title.to_lowercase();

    // Штрафы за ремиксы, mashup и каверы, если в оригинале их не было:
    let penalty_words = [
        "remix", "mashup", "slowed", "reverb", "sped up", "speed up",
        "instrumental", "karaoke", "cover", "tribute", "outro", "intro",
        "edit", "flip", "bootleg", "nightcore", "live", "acoustic", "parody",
    ];

    for word in penalty_words {
        let in_orig = orig_lower.contains(word);
        let in_cand = cand_lower.contains(word);
        if !in_orig && in_cand {
            score += 1500;
        } else if in_orig && in_cand {
            score = score.saturating_sub(100);
        }
    }

    // Бонус за совпадение имени исполнителя
    let orig_artist = orig.artist().to_lowercase();
    let cand_artist = candidate.artist().to_lowercase();
    if cand_artist.contains(&orig_artist) || orig_artist.contains(&cand_artist) {
        score = score.saturating_sub(250);
    }

    // Бонус за высокое качество аудиопотока кандидата (HQ 256k AAC / 320k MP3 / 160k)
    if let Some(tc) = find_clean_transcoding(candidate) {
        let quality = transcoding_quality_score(tc);
        score = score.saturating_sub(quality as u64);
    }

    score
}

/// Интеллектуальный обход DRM (KeyOS / Widevine) и Go+ (SNIP) без входа в платный аккаунт.
/// Находит на платформе свободный аудиопоток для исходного трека и подставляет его.
fn resolve_drm_bypass(agent: &ureq::Agent, client_id: &str, track: &Track) -> Result<StreamSource> {
    eprintln!(
        "[DRM/Go+ обход] Трек «{} — {}» защищён DRM/Go+. Ищем свободный аудиопоток...",
        track.artist(),
        track.title
    );

    let clean_artist = track.artist().trim();
    let clean_title = clean_track_title(&track.title);

    let queries = [
        format!("{clean_artist} {clean_title}"),
        clean_title.to_string(),
    ];

    for query in &queries {
        if query.trim().is_empty() {
            continue;
        }

        if let Ok(results) = search(agent, client_id, query, 30) {
            let mut candidates: Vec<(u64, &Track, &Transcoding)> = Vec::new();

            for candidate in &results.collection {
                if candidate.id == track.id {
                    continue;
                }
                if candidate.streamable == Some(false) {
                    continue;
                }
                if candidate.track_authorization.is_none() {
                    continue;
                }
                if let Some(clean_tc) = find_clean_transcoding(candidate) {
                    let score = score_candidate(track, candidate);
                    candidates.push((score, candidate, clean_tc));
                }
            }

            candidates.sort_by_key(|(score, _, _)| *score);

            for (score, candidate, tc) in candidates {
                if score >= 100_000 {
                    continue;
                }

                eprintln!(
                    "[DRM/Go+ обход] Подставлен поток [{}]: «{} — {}» (разница: {}с, score: {})",
                    tc.preset.as_deref().unwrap_or(tc.quality.as_deref().unwrap_or("HQ")),
                    candidate.artist(),
                    candidate.title,
                    ((candidate.duration as i64 - track.duration as i64).abs() / 1000),
                    score
                );

                if let Ok(source) = fetch_stream_from_transcoding(agent, client_id, candidate, tc) {
                    return Ok(source);
                }
            }
        }
    }

    Err(anyhow!(
        "SoundCloud защищает трек «{} — {}» DRM (KeyOS/Widevine) или подпиской Go+. Свободный дубликат не найден.",
        track.artist(),
        track.title
    ))
}

/// Resolve a track's playable URL. SoundCloud currently prefers HLS/fMP4 (AAC 96k/160k/256k),
/// but progressive MP3 is still accepted when the API offers it.
/// If the track is restricted by DRM (Widevine/KeyOS) or Go+ subscription (policy=SNIP),
/// it automatically bypasses restrictions and resolves a clean playable stream.
pub fn resolve_stream(agent: &ureq::Agent, client_id: &str, track: &Track) -> Result<StreamSource> {
    // Если трек является заглушкой (is_stub) или у него отсутствует track_authorization,
    // подгружаем полные актуальные метаданные трека через API.
    let owned_track;
    let track = if track.is_stub() || track.track_authorization.is_none() {
        if let Ok(mut fetched) = tracks_by_ids(agent, client_id, &[track.id]) {
            if let Some(fresh) = fetched.pop() {
                owned_track = fresh;
                &owned_track
            } else {
                track
            }
        } else {
            track
        }
    } else {
        track
    };

    let is_snipped = track.policy.as_deref() == Some("SNIP")
        || track.snipped == Some(true)
        || (track.duration > 35_000
            && track.media.as_ref().map_or(false, |m| {
                !m.transcodings.is_empty() && m.transcodings.iter().all(|t| t.snipped == Some(true))
            }));
    let is_streamable = track.streamable != Some(false);

    // 1. Для обычных незаблокированных треков пробуем все доступные чистые потоки
    // в порядке убывания качества (256k AAC -> 160k AAC -> 320k/128k MP3 -> 96k AAC)
    if is_streamable && !is_snipped {
        let tcs = clean_transcodings(track);
        let mut last_error = None;
        for tc in tcs {
            match fetch_stream_from_transcoding(agent, client_id, track, tc) {
                Ok(source) => return Ok(source),
                Err(err) => {
                    last_error = Some(err);
                }
            }
        }
        if let Some(err) = last_error {
            eprintln!(
                "[Прямой поток трека «{} — {}» недоступен ({:#})], ищем альтернативу...",
                track.artist(),
                track.title,
                err
            );
        }
    }

    // 2. Если трек закрыт DRM (cbc/ctr-encrypted-hls), имеет policy=SNIP (Go+) или прямой поток не сработал:
    resolve_drm_bypass(agent, client_id, track)
}

pub fn is_auth_error(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<ureq::Error>(),
        Some(ureq::Error::Status(401, _))
    )
}

#[cfg(test)]
mod auth_error_tests {
    #[test]
    fn forbidden_is_not_a_stale_client_id() {
        for (status, expected) in [(401, true), (403, false), (429, false)] {
            let response = ureq::Response::new(status, "Error", "").unwrap();
            let error = anyhow::Error::new(ureq::Error::Status(status, response)).context("request");
            assert_eq!(super::is_auth_error(&error), expected);
        }
    }
}

/// Bigger variant of a SoundCloud image URL (`-large` is 100x100).
pub fn image_size(url: &str, size: &str) -> String {
    url.replace("-large.", &format!("-{size}."))
}

fn get_json<T: for<'de> Deserialize<'de>>(
    agent: &ureq::Agent,
    client_id: &str,
    path: &str,
    what: &'static str,
) -> Result<T> {
    get_json_with_session(agent, client_id, path, what, true)
}

fn get_public_json<T: for<'de> Deserialize<'de>>(
    agent: &ureq::Agent,
    client_id: &str,
    path: &str,
    what: &'static str,
) -> Result<T> {
    get_json_with_session(agent, client_id, path, what, false)
}

fn get_json_with_session<T: for<'de> Deserialize<'de>>(
    agent: &ureq::Agent,
    client_id: &str,
    path: &str,
    what: &'static str,
    use_session: bool,
) -> Result<T> {
    // `next_href` cursors come back as absolute URLs.
    let base = if path.starts_with("https://") {
        path.to_string()
    } else {
        format!("{API_BASE}{path}")
    };
    let url = with_query(&base, &[("client_id", client_id)]);
    let mut req = agent.get(&url).set("Accept", "application/json");
    let token = if use_session { crate::auth::get_token() } else { None };
    if let Some(token) = &token {
        req = req.set("Authorization", &format!("OAuth {token}"));
    }
    let response = req.call();
    // Public reads can continue when account credentials expire. Writes never take this path.
    let response = match response {
        Err(ureq::Error::Status(401, _)) if token.is_some() =>
            agent.get(&url).set("Accept", "application/json").call(),
        other => other,
    };
    let body = response
        .context(what)?
        .into_string()
        .with_context(|| format!("чтение ответа: {what}"))?;

    parse_json(&body)
}

fn with_query(base: &str, params: &[(&str, &str)]) -> String {
    let separator = if base.contains('?') { '&' } else { '?' };
    let query = params
        .iter()
        .map(|(key, value)| format!("{key}={}", urlencoding::encode(value)))
        .collect::<Vec<_>>()
        .join("&");
    format!("{base}{separator}{query}")
}

fn parse_json<T: for<'de> Deserialize<'de>>(body: &str) -> Result<T> {
    let body = to_nfc(body);
    serde_json::from_str(&body).with_context(|| {
        let preview: String = body.chars().take(240).collect();
        format!("неожиданный JSON от API: {preview}")
    })
}

/// Composes letters with their accents (NFC). Some titles arrive decomposed, as a base
/// letter plus combining marks, which egui draws as separate, misplaced glyphs.
pub fn to_nfc(value: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    value.nfc().collect()
}

pub fn format_duration_ms(ms: u64) -> String {
    let total_seconds = ms / 1000;
    let seconds = total_seconds % 60;
    let minutes = (total_seconds / 60) % 60;
    let hours = total_seconds / 3600;

    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Short counter like the web player shows: 950, 12 тыс., 1,2 млн.
pub fn format_count(value: u64) -> String {
    let (scaled, suffix) = match value {
        0..=999 => return value.to_string(),
        1_000..=999_999 => (value as f64 / 1_000.0, "тыс."),
        _ => (value as f64 / 1_000_000.0, "млн"),
    };
    let text = if scaled < 10.0 {
        format!("{scaled:.1}").replace(".0", "").replace('.', ",")
    } else {
        format!("{scaled:.0}")
    };
    format!("{text} {suffix}")
}

/// Seconds since the Unix epoch for an API timestamp like `2026-10-25T16:58:46Z`.
fn parse_timestamp(value: &str) -> Option<u64> {
    let part = |range: std::ops::Range<usize>| value.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (part(0..4)?, part(5..7)?, part(8..10)?);
    let (hour, minute, second) = (part(11..13)?, part(14..16)?, part(17..19)?);

    // Days from civil date (Howard Hinnant's algorithm).
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;

    u64::try_from(days * 86_400 + hour * 3_600 + minute * 60 + second).ok()
}

/// "5 мин. назад" for an API timestamp, relative to `now` (Unix seconds).
pub fn time_ago(value: &str, now: u64) -> Option<String> {
    let seconds = now.saturating_sub(parse_timestamp(value)?);
    Some(match seconds {
        0..=59 => "только что".to_string(),
        60..=3_599 => format!("{} мин. назад", seconds / 60),
        3_600..=86_399 => format!("{} ч назад", seconds / 3_600),
        86_400..=2_591_999 => format!("{} дн. назад", seconds / 86_400),
        2_592_000..=31_535_999 => format!("{} мес. назад", seconds / 2_592_000),
        _ => format!("{} г. назад", seconds / 31_536_000),
    })
}

/// "17.09.2026" for an API timestamp.
pub fn format_date(value: &str) -> Option<String> {
    let (year, month, day) = (value.get(0..4)?, value.get(5..7)?, value.get(8..10)?);
    Some(format!("{day}.{month}.{year}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_timestamps() {
        assert_eq!(parse_timestamp("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_timestamp("2026-10-25T16:58:46Z"), Some(1_792_947_526));
        assert_eq!(parse_timestamp("garbage"), None);
    }

    #[test]
    fn relative_times() {
        let now = parse_timestamp("2026-10-25T17:00:00Z").unwrap();
        assert_eq!(time_ago("2026-10-25T16:58:46Z", now).unwrap(), "1 мин. назад");
        assert_eq!(time_ago("2026-10-20T17:00:00Z", now).unwrap(), "5 дн. назад");
        assert_eq!(time_ago("2023-10-25T17:00:00Z", now).unwrap(), "3 г. назад");
        assert_eq!(format_date("2026-09-17T19:43:19Z").unwrap(), "17.09.2026");
    }

    #[test]
    fn splits_tags() {
        let track: Track = serde_json::from_value(serde_json::json!({
            "id": 1,
            "tag_list": "chill \"lo fi\"  beats \"\" "
        }))
        .unwrap();
        assert_eq!(track.tags(), vec!["chill", "lo fi", "beats"]);
    }

    #[test]
    fn parses_lrc() {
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
    fn cleans_soundcloud_titles() {
        assert_eq!(clean_title("one way ticket [prod. someone]"), "one way ticket");
        assert_eq!(clean_title("Song Name (feat. X) #2016"), "Song Name");
        assert_eq!(clean_title("Track ft. Y | free dl"), "Track");
    }

    #[test]
    fn cleans_complex_soundcloud_titles() {
        let parsed = parse_track_title("**VIDEO IN DESCRIPTION** Travis Scott - HIGHEST IN THE ROOM");
        assert_eq!(parsed.title_artist.as_deref(), Some("Travis Scott"));
        assert_eq!(parsed.track_title, "HIGHEST IN THE ROOM");

        let parsed = parse_track_title("[OFFICIAL AUDIO] Eminem - Mockingbird (Lyrics)");
        assert_eq!(parsed.title_artist.as_deref(), Some("Eminem"));
        assert_eq!(parsed.track_title, "Mockingbird");

        let parsed = parse_track_title("Lil Peep - Star Shopping (Prod. Kryptik)");
        assert_eq!(parsed.title_artist.as_deref(), Some("Lil Peep"));
        assert_eq!(parsed.track_title, "Star Shopping");

        let parsed = parse_track_title("Kendrick Lamar - Not Like Us [Official Music Video]");
        assert_eq!(parsed.title_artist.as_deref(), Some("Kendrick Lamar"));
        assert_eq!(parsed.track_title, "Not Like Us");

        let parsed = parse_track_title("The Weeknd - Blinding Lights (Slowed + Reverb)");
        assert_eq!(parsed.title_artist.as_deref(), Some("The Weeknd"));
        assert_eq!(parsed.track_title, "Blinding Lights");

        let parsed = parse_track_title("Fred again.. & Baby Keem - leavemealone [OUT NOW]");
        assert_eq!(parsed.title_artist.as_deref(), Some("Fred again.. & Baby Keem"));
        assert_eq!(parsed.track_title, "leavemealone");

        let parsed = parse_track_title("Drake - God's Plan | Free DL");
        assert_eq!(parsed.title_artist.as_deref(), Some("Drake"));
        assert_eq!(parsed.track_title, "God's Plan");

        let parsed = parse_track_title("Queen - Bohemian Rhapsody (Remastered 2011)");
        assert_eq!(parsed.title_artist.as_deref(), Some("Queen"));
        assert_eq!(parsed.track_title, "Bohemian Rhapsody");
    }

    #[test]
    fn identifies_junk_uploaders() {
        assert!(is_junk_uploader("user-849204820"));
        assert!(is_junk_uploader("hiphop_repost"));
        assert!(is_junk_uploader("SoundCloud Archive"));
        assert!(is_junk_uploader("slowed + reverb vibe"));
        assert!(!is_junk_uploader("Daft Punk"));
        assert!(!is_junk_uploader("Eminem"));
    }

    /// Hits the network; prints only counts, never the text.
    #[test]
    #[ignore]
    fn lyrics_live() {
        let agent = crate::client_id::http_agent();
        let found = lyrics(&agent, "Mockingbird", "Eminem", 250_000).unwrap();
        let Some((Lyrics::Synced(lines), source)) = found else { panic!("no synced lyrics") };
        println!("source {source:?}, lines {}", lines.len());
        assert!(!lines.is_empty());
    }

    #[test]
    fn composes_decomposed_letters() {
        // "Ư" + combining acute, as some Vietnamese titles arrive.
        assert_eq!(to_nfc("U\u{31B}\u{301}"), "\u{1EE8}");
    }

    #[test]
    fn formats_counts() {
        assert_eq!(format_count(950), "950");
        assert_eq!(format_count(2_288), "2,3 тыс.");
        assert_eq!(format_count(280_779), "281 тыс.");
        assert_eq!(format_count(1_000_000), "1 млн");
        assert_eq!(format_count(12_400_000), "12 млн");
    }

    #[test]
    fn upsizes_artwork() {
        assert_eq!(
            image_size("https://i1.sndcdn.com/artworks-abc-large.jpg", "t300x300"),
            "https://i1.sndcdn.com/artworks-abc-t300x300.jpg"
        );
    }

    #[test]
    fn with_query_keeps_existing_params() {
        assert_eq!(
            with_query("https://x/tracks?ids=1", &[("client_id", "a b")]),
            "https://x/tracks?ids=1&client_id=a%20b"
        );
    }
}
