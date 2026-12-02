//! Shared response validation for SoundCloud requests.

use std::io::Read;

use anyhow::{anyhow, Context, Result};

const MAX_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;
const CHALLENGE_MESSAGE: &str = "SoundCloud требует проверку в браузере. Откройте https://soundcloud.com, пройдите проверку и повторите действие. Если вход истёк, импортируйте сессию заново в Настройках.";

#[cfg(not(test))]
fn record(event: &str) {
    use std::{
        fs::OpenOptions,
        io::Write,
        sync::Mutex,
        time::{SystemTime, UNIX_EPOCH},
    };
    static LOG_LOCK: Mutex<()> = Mutex::new(());
    let Ok(_guard) = LOG_LOCK.lock() else {
        return;
    };
    let Some(directory) = crate::client_id::app_dir() else {
        return;
    };
    if std::fs::create_dir_all(&directory).is_err() {
        return;
    }
    let path = directory.join("http-diagnostics.log");
    let truncate = std::fs::metadata(&path).is_ok_and(|metadata| metadata.len() > 512 * 1024);
    let Ok(mut file) = OpenOptions::new()
        .create(true)
        .write(true)
        .append(!truncate)
        .truncate(truncate)
        .open(path)
    else {
        return;
    };
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let _ = writeln!(file, "time_unix={seconds} {event}");
}

#[cfg(test)]
fn record(_: &str) {}

pub(crate) fn record_session(has_cookie: bool) {
    record(&format!(
        "event=session_request datadome_cookie={has_cookie}"
    ));
}

pub(crate) fn read_response(response: Result<ureq::Response, ureq::Error>) -> Result<String> {
    let response = match response {
        Ok(response) | Err(ureq::Error::Status(_, response)) => response,
        Err(error) => {
            record("event=transport_error");
            return Err(error).context("соединение с SoundCloud");
        }
    };
    let status = response.status();
    let challenge_header =
        response.header("X-DD-B").is_some() || response.header("X-DataDome").is_some();
    let route = url::Url::parse(response.get_url())
        .ok()
        .and_then(|url| {
            url.path_segments()
                .and_then(|mut segments| segments.next())
                .map(str::to_string)
        })
        .filter(|route| matches!(route.as_str(), "me" | "playlists" | "users" | "tracks"))
        .unwrap_or_else(|| "other".to_string());
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut bytes)
        .context("чтение ответа SoundCloud")?;
    if bytes.len() as u64 > MAX_RESPONSE_BYTES {
        return Err(anyhow!("Ответ SoundCloud превышает допустимый размер"));
    }
    let body = String::from_utf8_lossy(&bytes);
    let challenge = is_challenge(status, challenge_header, &body);
    record(&format!("event=response route={route} status={status} bytes={} datadome_header={challenge_header} challenge={challenge} html={}", bytes.len(), body.trim_start().starts_with('<')));
    if challenge {
        if browser_verification(&body) {
            return Err(anyhow!("SoundCloud отклонил запрос: DataDome Browser Verification (HTTP 403, bv). Действие не подтверждено сервером."));
        }
        return Err(anyhow!(CHALLENGE_MESSAGE));
    }
    match status {
        200..=299 => String::from_utf8(bytes).context("ответ SoundCloud не в UTF-8"),
        401 => Err(anyhow!("SoundCloud: токен недействителен или истёк (HTTP 401). Войдите на сайте и импортируйте сессию заново.")),
        403 => Err(anyhow!("SoundCloud отказал в доступе (HTTP 403). Проверьте права аккаунта на это действие.")),
        429 => Err(anyhow!("SoundCloud: превышен лимит запросов (HTTP 429). Повторите действие позже.")),
        _ => Err(anyhow!("Ошибка SoundCloud: HTTP {status}")),
    }
}

fn browser_verification(body: &str) -> bool {
    let Some(url) = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("url")
                .and_then(|url| url.as_str())
                .map(str::to_string)
        })
        .and_then(|url| url::Url::parse(&url).ok())
    else {
        return false;
    };
    url.query_pairs()
        .any(|(key, value)| key == "t" && value == "bv")
}

fn is_challenge(status: u16, challenge_header: bool, body: &str) -> bool {
    // Track descriptions and titles may contain challenge-related words.
    if status < 400 && !body.trim_start().starts_with('<') {
        return false;
    }
    let lower = body.to_ascii_lowercase();
    let marker = lower.contains("captcha-delivery.com")
        || lower.contains("geo.captcha")
        || lower.contains("\"captcha_url\"")
        || lower.contains("\"captchaurl\"")
        || serde_json::from_str::<serde_json::Value>(body)
            .ok()
            .and_then(|value| {
                value
                    .get("captcha_required")
                    .and_then(|flag| flag.as_bool())
            })
            == Some(true)
        || lower.contains("please enable js and disable any ad blocker")
        || lower.contains("verify you are human");
    marker || (matches!(status, 403 | 429) && challenge_header)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_browser_verification_without_exposing_challenge_url() {
        let body = r#"{"url":"https://geo.captcha-delivery.com/captcha/?t=bv&secret=private"}"#;
        let error = read_response(Ok(ureq::Response::new(403, "Forbidden", body).unwrap()))
            .unwrap_err()
            .to_string();
        assert!(error.contains("Browser Verification"));
        assert!(!error.contains("private"));
    }

    #[test]
    fn detects_challenges_without_exposing_response_content() {
        for (status, body) in [
            (
                403,
                r#"{"url":"https://geo.captcha-delivery.com/captcha/?secret=hidden"}"#,
            ),
            (
                200,
                "<html>Please enable JS and disable any ad blocker</html>",
            ),
            (429, r#"{"captcha_required":true}"#),
        ] {
            let response = ureq::Response::new(status, "Response", body).unwrap();
            let error = read_response(Ok(response)).unwrap_err().to_string();
            assert!(error.contains("проверку в браузере"));
            assert!(!error.contains("secret"));
        }
    }

    #[test]
    fn handles_status_errors_and_empty_success() {
        for (status, expected) in [(401, "токен"), (403, "права"), (429, "лимит")] {
            let response = ureq::Response::new(status, "Error", "private server details").unwrap();
            let error = read_response(Err(ureq::Error::Status(status, response))).unwrap_err();
            assert!(error.to_string().contains(expected));
            assert!(!error.to_string().contains("private"));
        }
        assert_eq!(
            read_response(Ok(ureq::Response::new(204, "No Content", "").unwrap())).unwrap(),
            ""
        );
    }

    #[test]
    fn does_not_treat_track_metadata_as_a_challenge() {
        let body = r#"{"title":"Verify you are human", "description":"captcha-delivery.com"}"#;
        assert_eq!(
            read_response(Ok(ureq::Response::new(200, "OK", body).unwrap())).unwrap(),
            body
        );
    }
}
