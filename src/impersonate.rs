//! Authenticated SoundCloud writes. Challenges require manual browser completion.

use anyhow::{anyhow, Context, Result};
use serde_json::Value;

use crate::{auth, client_id, http_response};

/// The historical entry point is retained for existing callers.
/// Each action sends one request; failed writes are never replayed automatically.
pub fn execute_impersonated_request(
    method: &str,
    url: &str,
    body: Option<&Value>,
) -> Result<Value> {
    let target = url::Url::parse(url).context("адрес SoundCloud")?;
    if target.scheme() != "https"
        || !matches!(
            target.host_str(),
            Some("api-v2.soundcloud.com" | "api.soundcloud.com")
        )
        || !target.username().is_empty()
        || target.password().is_some()
        || target.port_or_known_default() != Some(443)
    {
        return Err(anyhow!("Недопустимый адрес API SoundCloud"));
    }
    if !matches!(method, "GET" | "POST" | "PUT" | "DELETE") {
        return Err(anyhow!("Неподдерживаемый метод SoundCloud"));
    }
    let session =
        auth::current_session().ok_or_else(|| anyhow!("Требуется вход в аккаунт SoundCloud"))?;
    let token = session.token.ok_or_else(|| {
        anyhow!("Требуется вход в аккаунт SoundCloud для выполнения этого действия")
    })?;
    let agent = client_id::http_agent();
    let request = auth::session_request(
        agent.request(method, url).set("Accept", "application/json"),
        &token,
        session.datadome_cookie.as_deref(),
    )?;
    let response = match body {
        Some(body) => request
            .set("Content-Type", "application/json")
            .send_string(&body.to_string()),
        None => request.call(),
    };
    let rotated_cookie = response.as_ref().ok().and_then(auth::response_datadome);
    let text = http_response::read_response(response)?;
    if auth::get_token().as_deref() == Some(token.as_str()) {
        if let Some(cookie) = rotated_cookie {
            auth::update_datadome_cookie(&cookie);
        }
    }
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(&text).context("SoundCloud вернул неожиданный ответ вместо JSON")
}

/// Создаёт облачный плейлист и затем добавляет треки.
pub fn create_remote_playlist(
    client_id: &str,
    title: &str,
    sharing: &str,
    track_ids: &[u64],
) -> Result<Value> {
    // Шаг 1: Создаём пустой плейлист (ровно так, как это делает официальный веб-интерфейс)
    let url = format!("https://api-v2.soundcloud.com/playlists?client_id={client_id}");
    let empty_payload = serde_json::json!({
        "playlist": {
            "title": title,
            "sharing": sharing,
            "tracks": []
        }
    });

    let created = execute_impersonated_request("POST", &url, Some(&empty_payload))?;

    // Шаг 2: Если переданы треки, добавляем их через PUT-запрос
    if !track_ids.is_empty() {
        if let Some(id) = created.get("id").and_then(|v| v.as_u64()) {
            let put_url =
                format!("https://api-v2.soundcloud.com/playlists/{id}?client_id={client_id}");
            let put_payload = serde_json::json!({
                "playlist": {
                    "tracks": track_ids
                }
            });
            return execute_impersonated_request("PUT", &put_url, Some(&put_payload))
                .with_context(|| format!("Плейлист {id} создан, но добавить треки не удалось"));
        }
        return Err(anyhow!(
            "SoundCloud не вернул ID созданного плейлиста; добавление треков остановлено"
        ));
    }

    Ok(created)
}

/// Добавляет трек в существующий облачный плейлист в SoundCloud.
pub fn add_track_to_remote_playlist(
    client_id: &str,
    playlist_id: u64,
    existing_track_ids: &[u64],
    new_track_id: u64,
) -> Result<Value> {
    let url =
        format!("https://api-v2.soundcloud.com/playlists/{playlist_id}?client_id={client_id}");
    let mut all_ids = existing_track_ids.to_vec();
    if !all_ids.contains(&new_track_id) {
        all_ids.push(new_track_id);
    }
    let payload = serde_json::json!({
        "playlist": {
            "tracks": all_ids
        }
    });

    execute_impersonated_request("PUT", &url, Some(&payload))
}

/// Ставит лайк треку в облачном профиле SoundCloud.
pub fn like_track(client_id: &str, user_id: u64, track_id: u64) -> Result<Value> {
    let url = format!("https://api-v2.soundcloud.com/users/{user_id}/track_likes/{track_id}?client_id={client_id}");
    execute_impersonated_request("PUT", &url, None)
}

/// Удаляет лайк с трека в облачном профиле SoundCloud.
pub fn unlike_track(client_id: &str, user_id: u64, track_id: u64) -> Result<Value> {
    let url = format!("https://api-v2.soundcloud.com/users/{user_id}/track_likes/{track_id}?client_id={client_id}");
    execute_impersonated_request("DELETE", &url, None)
}
