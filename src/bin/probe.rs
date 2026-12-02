use std::io::Read;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::{Context, Result};
use sc_desktop::api::{self, StreamSource};
use sc_desktop::audio;
use sc_desktop::client_id;
use sc_desktop::hls;

fn main() {
    if let Err(error) = run() {
        eprintln!("ОШИБКА: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut query = "lofi".to_string();
    let mut track_id: Option<u64> = None;
    let mut wav_path: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--diagnose-search" => {
                let query = args.next().unwrap_or_else(|| "sematary".to_string());
                let resolved = client_id::quick_client_id();
                let agent = client_id::http_agent();
                let saved = sc_desktop::auth::load_session();
                for (label, session) in [("anonymous", None), ("saved-session", saved)] {
                    sc_desktop::auth::set_session(session);
                    match api::search(&agent, &resolved.id, &query, 30) {
                        Ok(response) => println!("{label}: OK, tracks={}", response.collection.len()),
                        Err(error) => println!("{label}: {error:#}"),
                    }
                }
                return Ok(());
            }
            "--refresh-client-id" => {
                let resolved = client_id::resolve_client_id(true);
                println!("client_id source: {}", resolved.source);
                if let Some(warning) = resolved.warning {
                    anyhow::bail!("{warning}");
                }
                let response = client_id::http_agent()
                    .get("https://api-v2.soundcloud.com/search/tracks")
                    .query("client_id", &resolved.id)
                    .query("q", "lofi")
                    .query("limit", "1")
                    .call()
                    .context("проверка полученного client_id")?;
                println!("Search validation HTTP {}", response.status());
                return Ok(());
            }
            "--check-write" => {
                let resolved = client_id::quick_client_id();
                sc_desktop::auth::check_saved_session(&client_id::http_agent(), &resolved.id)?;
                let saved = sc_desktop::auth::load_session().context("сохранённая сессия")?;
                sc_desktop::auth::set_session(Some(saved));
                let result = sc_desktop::impersonate::create_remote_playlist(
                    &resolved.id,
                    "SC Desktop session check (temporary)",
                    "private",
                    &[],
                )?;
                let id = result
                    .get("id")
                    .and_then(|value| value.as_u64())
                    .context("SoundCloud не вернул ID тестового плейлиста")?;
                let url = format!(
                    "https://api-v2.soundcloud.com/playlists/{id}?client_id={}",
                    resolved.id
                );
                sc_desktop::impersonate::execute_impersonated_request("DELETE", &url, None)
                    .with_context(|| {
                        format!(
                            "Тестовый приватный плейлист {id} создан, но удалить его не удалось"
                        )
                    })?;
                println!("Проверка записи пройдена: приватный тестовый плейлист создан и удалён.");
                return Ok(());
            }
            "--auth-status" => {
                let resolved = client_id::quick_client_id();
                sc_desktop::auth::check_saved_session(&client_id::http_agent(), &resolved.id)?;
                println!("Сохранённая сессия подтверждена сервером (/me). Запросов записи не выполнялось.");
                return Ok(());
            }
            "--auth" => {
                let resolved = client_id::resolve_client_id(false);
                let agent = client_id::http_agent();
                println!("Проверка обнаружения браузерного OAuth токена...");
                match sc_desktop::auth::extract_token_from_browser() {
                    Some(token) => {
                        println!("Найден токен в браузере: {}", mask(&token));
                        match sc_desktop::auth::verify_token(&agent, &resolved.id, &token) {
                            Ok(session) => {
                                println!("Авторизация успешна!");
                                println!("  User: {:?}", session.username);
                                println!("  ID: {:?}", session.user_id);
                                println!("  Plan: {:?}", session.plan);
                                println!("  Go+ status: {}", session.has_go_plus);
                            }
                            Err(e) => println!("Ошибка проверки токена: {e:#}"),
                        }
                    }
                    None => println!("В браузере (Firefox) токен не обнаружен"),
                }
                return Ok(());
            }
            "--create-playlist" => {
                let title = args.next().unwrap_or_else(|| "AntiBot Test".to_string());
                let resolved = client_id::resolve_client_id(false);
                let agent = client_id::http_agent();
                if sc_desktop::auth::get_token().is_none() {
                    let _ = sc_desktop::auth::import_from_browser(&agent, &resolved.id);
                }
                println!("Создание плейлиста «{}» через TLS Impersonation...", title);
                match sc_desktop::impersonate::create_remote_playlist(
                    &resolved.id,
                    &title,
                    "public",
                    &[],
                ) {
                    Ok(val) => {
                        println!("Плейлист успешно создан!");
                        println!("  ID: {:?}", val.get("id"));
                        println!("  Permalink: {:?}", val.get("permalink_url"));
                        println!("  Title: {:?}", val.get("title"));
                    }
                    Err(e) => println!("Ошибка создания: {e:#}"),
                }
                return Ok(());
            }
            "--import-likes" => {
                let resolved = client_id::resolve_client_id(false);
                let agent = client_id::http_agent();
                if sc_desktop::auth::get_token().is_none() {
                    let _ = sc_desktop::auth::import_from_browser(&agent, &resolved.id);
                }
                let session = sc_desktop::auth::get_session().expect("сессия аккаунта");
                let uid = session.user_id.expect("ID пользователя");
                println!("Загрузка всех лайков для пользователя ID {}...", uid);
                match sc_desktop::api::fetch_all_user_likes(&agent, &resolved.id, uid) {
                    Ok(tracks) => {
                        println!("Успешно получено {} лайков из SoundCloud!", tracks.len());
                        for (i, t) in tracks.iter().take(10).enumerate() {
                            println!("  [{}] {} — {} (ID: {})", i + 1, t.artist(), t.title, t.id);
                        }
                        if tracks.len() > 10 {
                            println!("  ... и ещё {} треков", tracks.len() - 10);
                        }
                    }
                    Err(e) => println!("Ошибка загрузки лайков: {e:#}"),
                }
                return Ok(());
            }
            "--id" => {
                if let Some(id_str) = args.next() {
                    track_id = id_str.parse().ok();
                }
            }
            "--wav" => {
                wav_path = Some(PathBuf::from(
                    args.next().unwrap_or_else(|| "probe.wav".to_string()),
                ));
            }
            "--help" | "-h" => {
                println!("usage: probe [query] [--id track_id] [--wav out.wav]");
                return Ok(());
            }
            other => query = other.to_string(),
        }
    }

    let started = Instant::now();
    let resolved = client_id::resolve_client_id(false);
    println!(
        "client_id: {} (источник: {}) [{:?}]",
        mask(&resolved.id),
        resolved.source,
        started.elapsed()
    );
    if let Some(warning) = &resolved.warning {
        println!("предупреждение: {warning}");
    }

    let agent = client_id::http_agent();
    let stage = Instant::now();
    let search = api::search(&agent, &resolved.id, &query, 8)?;
    println!(
        "поиск «{}»: найдено {}, получено {} [{:?}]",
        query,
        search.total_results.unwrap_or(0),
        search.collection.len(),
        stage.elapsed()
    );
    println!(
        "доступно потоков: {:?}",
        std::thread::available_parallelism().map(|value| value.get())
    );

    for (index, track) in search.collection.iter().enumerate() {
        println!(
            "  [{}] {} — {} ({}) streamable={:?}",
            index + 1,
            track.title,
            track.artist(),
            track.duration_text(),
            track.streamable
        );
    }

    let target_track = if let Some(id) = track_id {
        let fetched = api::tracks_by_ids(&agent, &resolved.id, &[id])?;
        fetched
            .into_iter()
            .next()
            .context("трек по указанному ID не найден")?
    } else {
        search
            .collection
            .iter()
            .find(|track| track.streamable != Some(false))
            .or_else(|| search.collection.first())
            .cloned()
            .context("поиск не вернул треков")?
    };
    let track = &target_track;

    println!("\nвыбран: {} — {}", track.title, track.artist());
    let stage = Instant::now();
    let source = api::resolve_stream(&agent, &resolved.id, track)?;
    println!("поток разрешён [{:?}]", stage.elapsed());

    let stage = Instant::now();
    let bytes = match &source {
        StreamSource::Hls(url) => {
            println!("HLS: {}", short_url(url));
            let parts = hls::fetch_playlist(&agent, url)?;
            println!(
                "сегментов: {}, init: {}",
                parts.segments.len(),
                parts.init.is_some()
            );
            hls::download_fmp4(&agent, url)?
        }
        StreamSource::Progressive(url) => {
            println!("progressive: {}", short_url(url));
            let mut data = Vec::new();
            agent
                .get(url)
                .set("Accept", "*/*")
                .call()
                .context("загрузка progressive-потока")?
                .into_reader()
                .read_to_end(&mut data)?;
            data
        }
    };

    println!("скачано: {} KB [{:?}]", bytes.len() / 1024, stage.elapsed());
    let stage = Instant::now();
    let decoded = audio::decode(bytes)?;
    println!(
        "декодировано: {} Hz, {} кан., {:?}, {} сэмплов [{:?}]",
        decoded.sample_rate,
        decoded.channels,
        decoded.duration,
        decoded.samples.len(),
        stage.elapsed()
    );

    if let Some(path) = wav_path {
        audio::write_wav(&path, &decoded)?;
        println!("WAV сохранён: {}", path.display());
    }

    println!("готово за {:?}", started.elapsed());
    Ok(())
}

fn mask(value: &str) -> String {
    if value.len() <= 8 {
        return "***".to_string();
    }
    format!("{}…{}", &value[..4], &value[value.len() - 4..])
}

fn short_url(value: &str) -> String {
    if value.len() <= 110 {
        value.to_string()
    } else {
        format!("{}…", &value[..110])
    }
}
