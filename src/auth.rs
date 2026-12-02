//! OAuth authentication module for SoundCloud without third-party application API tokens.
//! Extracts or accepts browser session OAuth tokens, verifies user credentials and Go+ subscription,
//! and persists credentials across restarts.

use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;

use anyhow::{anyhow, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::client_id;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthSession {
    pub token: Option<String>,
    pub datadome_cookie: Option<String>,
    pub user_id: Option<u64>,
    pub username: Option<String>,
    pub avatar_url: Option<String>,
    pub plan: Option<String>,
    pub has_go_plus: bool,
}

static CURRENT_SESSION: RwLock<Option<AuthSession>> = RwLock::new(None);

/// Returns the currently active OAuth token, if logged in.
pub fn get_token() -> Option<String> {
    CURRENT_SESSION
        .read()
        .ok()
        .and_then(|guard| guard.as_ref().and_then(|s| s.token.clone()))
}

/// Returns the currently active DataDome anti-bot cookie, if available.
pub fn get_datadome() -> Option<String> {
    CURRENT_SESSION
        .read()
        .ok()
        .and_then(|guard| guard.as_ref().and_then(|s| s.datadome_cookie.clone()))
}

fn valid_cookie(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 8192
        && value
            .bytes()
            .all(|b| matches!(b, 0x21 | 0x23..=0x2b | 0x2d..=0x3a | 0x3c..=0x5b | 0x5d..=0x7e))
}

/// Keeps the account token and its session cookie together on authenticated requests.
pub(crate) fn session_request(
    request: ureq::Request,
    token: &str,
    cookie: Option<&str>,
) -> Result<ureq::Request> {
    let token = validate_token(token)
        .ok_or_else(|| anyhow!("Некорректный сохранённый токен SoundCloud"))?;
    let mut cookies = format!("oauth_token={token}");
    if let Some(cookie) = cookie {
        if !valid_cookie(cookie) {
            return Err(anyhow!(
                "Некорректная cookie сессии SoundCloud; импортируйте сессию заново"
            ));
        }
        cookies.push_str("; datadome=");
        cookies.push_str(cookie);
    }
    crate::http_response::record_session(cookie.is_some());
    Ok(request
        .set("Authorization", &format!("OAuth {token}"))
        .set("Cookie", &cookies)
        .set("Origin", "https://soundcloud.com")
        .set("Referer", "https://soundcloud.com/"))
}

pub(crate) fn response_datadome(response: &ureq::Response) -> Option<String> {
    response.all("set-cookie").into_iter().find_map(|header| {
        let pair = header.split(';').next()?.trim();
        let (name, value) = pair.split_once('=')?;
        (name.eq_ignore_ascii_case("datadome") && valid_cookie(value)).then(|| value.to_string())
    })
}

fn pasted_datadome(raw: &str) -> Option<String> {
    if raw.len() > 64 * 1024 {
        return None;
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) {
        let cookie = value.get("datadome_cookie")?.as_str()?;
        return valid_cookie(cookie).then(|| cookie.to_string());
    }
    let regex = Regex::new(r"(?i)(?:^|[;\s])datadome=([^;\s]+)").ok()?;
    let captures = regex.captures(raw)?;
    let cookie = captures.get(1)?.as_str();
    valid_cookie(cookie).then(|| cookie.to_string())
}

/// Returns a copy of the current authenticated session.
pub fn current_session() -> Option<AuthSession> {
    CURRENT_SESSION.read().ok().and_then(|guard| guard.clone())
}

/// Alias for `current_session`.
pub fn get_session() -> Option<AuthSession> {
    current_session()
}

/// Updates the DataDome anti-bot cookie in memory and persists directly to auth.json.
pub fn update_datadome_cookie(new_cookie: &str) {
    let trimmed = new_cookie.trim();
    if !valid_cookie(trimmed) {
        return;
    }
    let mut updated = None;
    if let Ok(mut guard) = CURRENT_SESSION.write() {
        if let Some(session) = guard.as_mut() {
            session.datadome_cookie = Some(trimmed.to_string());
            updated = Some(session.clone());
        }
    }
    if let Some(session) = updated {
        if let Some(path) = auth_file_path() {
            if let Ok(json) = serde_json::to_string_pretty(&session) {
                let _ = fs::write(path, json);
            }
        }
    }
}

/// Sets the active session in memory.
pub fn set_session(session: Option<AuthSession>) {
    if let Ok(mut guard) = CURRENT_SESSION.write() {
        *guard = session;
    }
}

fn auth_file_path() -> Option<PathBuf> {
    Some(client_id::app_dir()?.join("auth.json"))
}

/// Saves the session to `auth.json`.
pub fn save_session(session: &AuthSession) -> Result<()> {
    let path =
        auth_file_path().ok_or_else(|| anyhow!("не удалось определить папку данных приложения"))?;
    let json = serde_json::to_string_pretty(session).context("сериализация сессии")?;
    fs::write(&path, json).context("запись auth.json")?;
    set_session(Some(session.clone()));
    Ok(())
}

/// Loads the session from `auth.json`.
pub fn load_session() -> Option<AuthSession> {
    let path = auth_file_path()?;
    if !path.exists() {
        return None;
    }
    let data = fs::read_to_string(&path).ok()?;
    let session: AuthSession = serde_json::from_str(&data).ok()?;
    Some(session)
}

/// Logs out and deletes saved credentials.
pub fn logout() -> Result<()> {
    set_session(None);
    if let Some(path) = auth_file_path() {
        if path.exists() {
            let _ = fs::remove_file(path);
        }
    }
    Ok(())
}

/// Accepts opaque tokens, Authorization headers, cookie/query pairs and OAuth JSON.
/// Token contents have no version-dependent interpretation; `/me` validates them.
pub fn clean_oauth_token(raw: &str) -> Option<String> {
    if raw.len() > 64 * 1024 {
        return None;
    }
    let input = raw.trim();
    if input.starts_with('{') {
        let value: serde_json::Value = serde_json::from_str(input).ok()?;
        let token = value
            .get("access_token")
            .or_else(|| value.get("oauth_token"))?
            .as_str()?;
        return validate_token(token);
    }
    let input = input.trim_matches(['\'', '"']);
    let header =
        Regex::new(r"(?im)^\s*(?:authorization\s*:\s*)?(?:oauth|bearer)\s+([^\s]+)\s*$").ok()?;
    if let Some(captures) = header.captures(input) {
        return validate_token(captures.get(1)?.as_str());
    }
    let pair =
        Regex::new(r"(?i)(?:^|[?#&;\s])(?:oauth_token|access_token)\s*=\s*([^;&#\s]+)").ok()?;
    if let Some(captures) = pair.captures(input) {
        let value = captures.get(1)?.as_str().trim_matches(['\'', '"']);
        let decoded = urlencoding::decode(value).ok()?;
        return validate_token(&decoded);
    }
    validate_token(input)
}

fn validate_token(token: &str) -> Option<String> {
    // RFC 6750 b64token characters also cover legacy tokens and JWTs.
    if !(16..=8192).contains(&token.len()) {
        return None;
    }
    let value = token.trim_end_matches('=');
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~+/".contains(&b))
    {
        return None;
    }
    Some(token.to_string())
}

/// Reads live cookie records; SQLite handles WAL and excludes deleted records.
/// Credentials are taken from one profile and only from SoundCloud's domain.
pub fn extract_browser_credentials() -> (Option<String>, Option<String>) {
    let profiles = if cfg!(windows) {
        std::env::var_os("APPDATA").map(|path| PathBuf::from(path).join("Mozilla/Firefox/Profiles"))
    } else {
        std::env::var_os("HOME").map(|path| PathBuf::from(path).join(".mozilla/firefox"))
    };
    let Some(entries) = profiles.and_then(|path| fs::read_dir(path).ok()) else {
        return (None, None);
    };
    let mut newest = None;
    for entry in entries.flatten().take(64) {
        let database = entry.path().join("cookies.sqlite");
        let Ok(connection) = rusqlite::Connection::open_with_flags(
            database,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        ) else {
            continue;
        };
        let _ = connection.busy_timeout(std::time::Duration::from_millis(250));
        if let Some((token, cookie, accessed)) = read_profile_credentials(&connection) {
            if newest.as_ref().is_none_or(|(_, _, last)| accessed > *last) {
                newest = Some((token, cookie, accessed));
            }
        }
    }
    newest
        .map(|(token, cookie, _)| (Some(token), cookie))
        .unwrap_or((None, None))
}

fn read_profile_credentials(
    connection: &rusqlite::Connection,
) -> Option<(String, Option<String>, i64)> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    let mut statement = connection
        .prepare(
            "SELECT name, value, lastAccessed FROM moz_cookies
         WHERE (host = 'soundcloud.com' OR host = '.soundcloud.com' OR host LIKE '%.soundcloud.com')
           AND name IN ('oauth_token', 'datadome') AND (expiry = 0 OR expiry > ?1)
         ORDER BY lastAccessed DESC LIMIT 256",
        )
        .ok()?;
    let rows = statement
        .query_map([now], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })
        .ok()?;
    let mut token = None;
    let mut cookie = None;
    for row in rows {
        let (name, value, accessed) = row.ok()?;
        if name == "oauth_token" && token.is_none() {
            if let Some(parsed) = clean_oauth_token(&value) {
                token = Some((parsed, accessed));
            }
        } else if name == "datadome" && cookie.is_none() && !value.is_empty() {
            cookie = Some(value);
        }
    }
    token.map(|(token, accessed)| (token, cookie, accessed))
}

/// Automatically searches Firefox profiles on Windows or Linux for a SoundCloud `oauth_token` cookie.
pub fn extract_token_from_firefox() -> Option<String> {
    extract_browser_credentials().0
}

/// Automatically searches Firefox profiles for a SoundCloud DataDome anti-bot cookie.
pub fn extract_datadome_cookie() -> Option<String> {
    extract_browser_credentials().1
}

/// Attempts to automatically discover the user's OAuth token from installed browsers.
pub fn extract_token_from_browser() -> Option<String> {
    extract_token_from_firefox()
}

/// Safely reads plain text from the Windows clipboard without external dependencies.
#[cfg(windows)]
pub fn read_clipboard_text() -> Option<String> {
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: *mut std::ffi::c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(uFormat: u32) -> *mut std::ffi::c_void;
        fn GlobalLock(hMem: *mut std::ffi::c_void) -> *mut u16;
        fn GlobalUnlock(hMem: *mut std::ffi::c_void) -> i32;
    }
    const CF_UNICODETEXT: u32 = 13;

    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let handle = GetClipboardData(CF_UNICODETEXT);
        if handle.is_null() {
            CloseClipboard();
            return None;
        }
        let ptr = GlobalLock(handle);
        if ptr.is_null() {
            CloseClipboard();
            return None;
        }
        let mut len = 0;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let s = String::from_utf16_lossy(slice);
        GlobalUnlock(handle);
        CloseClipboard();
        Some(s)
    }
}

#[cfg(not(windows))]
pub fn read_clipboard_text() -> Option<String> {
    None
}

#[derive(Deserialize)]
struct MeResponse {
    id: u64,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    avatar_url: Option<String>,
    #[serde(default)]
    plan: Option<PlanInfo>,
    #[serde(default)]
    subscriptions: Vec<SubInfo>,
}

#[derive(Deserialize)]
struct PlanInfo {
    #[serde(default)]
    id: Option<String>,
}

#[derive(Deserialize)]
struct SubInfo {
    #[serde(default)]
    plan: Option<PlanInfo>,
    #[serde(default)]
    product: Option<PlanInfo>,
}

/// Verifies an OAuth token with SoundCloud `/me` endpoint and extracts user details + Go+ tier.
pub fn verify_token(agent: &ureq::Agent, client_id: &str, token: &str) -> Result<AuthSession> {
    let cookie = current_session()
        .filter(|s| s.token.as_deref() == Some(token))
        .and_then(|s| s.datadome_cookie);
    verify_token_with_cookie(agent, client_id, token, cookie.as_deref())
}

/// Checks saved credentials with one read-only request, without modifying auth.json.
pub fn check_saved_session(agent: &ureq::Agent, client_id: &str) -> Result<()> {
    let saved = load_session().ok_or_else(|| anyhow!("Сохранённая сессия отсутствует"))?;
    let token = saved
        .token
        .ok_or_else(|| anyhow!("В сохранённой сессии нет токена"))?;
    verify_token_with_cookie(agent, client_id, &token, saved.datadome_cookie.as_deref())?;
    Ok(())
}

fn verify_token_with_cookie(
    agent: &ureq::Agent,
    client_id: &str,
    token: &str,
    cookie: Option<&str>,
) -> Result<AuthSession> {
    let url = format!("https://api-v2.soundcloud.com/me?client_id={client_id}");
    let response = session_request(
        agent.get(&url).set("Accept", "application/json"),
        token,
        cookie,
    )?
    .call();
    let new_cookie = match &response {
        Ok(response) => response_datadome(response),
        Err(_) => None,
    };
    let body = crate::http_response::read_response(response)
        .context("проверка токена через SoundCloud API (/me)")?;

    let me: MeResponse = serde_json::from_str(&body).context("разбор ответа профиля")?;

    let plan_name = me.plan.and_then(|p| p.id).unwrap_or_default();
    let has_go_plus = plan_name.to_lowercase().contains("go")
        || plan_name.to_lowercase().contains("plus")
        || plan_name.to_lowercase().contains("high")
        || me.subscriptions.iter().any(|sub| {
            let p1 = sub
                .plan
                .as_ref()
                .and_then(|p| p.id.as_deref())
                .unwrap_or_default()
                .to_lowercase();
            let p2 = sub
                .product
                .as_ref()
                .and_then(|p| p.id.as_deref())
                .unwrap_or_default()
                .to_lowercase();
            p1.contains("go") || p1.contains("plus") || p2.contains("go") || p2.contains("plus")
        });

    Ok(AuthSession {
        token: Some(token.to_string()),
        datadome_cookie: new_cookie.or_else(|| cookie.map(str::to_string)),
        user_id: Some(me.id),
        username: me.username,
        avatar_url: me.avatar_url,
        plan: if plan_name.is_empty() {
            None
        } else {
            Some(plan_name)
        },
        has_go_plus,
    })
}

/// Automatically imports the token from the user's browser, verifies it, and saves the session.
pub fn import_from_browser(agent: &ureq::Agent, client_id: &str) -> Result<AuthSession> {
    let (token, cookie) = extract_browser_credentials();
    let token = token.ok_or_else(|| {
        anyhow!("В браузере (Firefox) не найден активный вход на soundcloud.com. Авторизуйтесь на сайте или вставьте токен вручную.")
    })?;

    let session = verify_token_with_cookie(agent, client_id, &token, cookie.as_deref())?;
    save_session(&session)?;
    Ok(session)
}

/// Parses a raw user-supplied string (from paste or text input), verifies it, and saves the session.
pub fn login_with_raw_token(
    agent: &ureq::Agent,
    client_id: &str,
    raw: &str,
) -> Result<AuthSession> {
    let token = clean_oauth_token(raw).ok_or_else(|| {
        anyhow!("Не удалось прочитать токен. Вставьте токен целиком, заголовок Authorization, oauth_token=… или JSON с access_token.")
    })?;

    let cookie = pasted_datadome(raw).or_else(|| {
        current_session()
            .filter(|s| s.token.as_deref() == Some(token.as_str()))
            .and_then(|s| s.datadome_cookie)
    });
    let session = verify_token_with_cookie(agent, client_id, &token, cookie.as_deref())?;
    save_session(&session)?;
    Ok(session)
}

/// Activates verified credentials, falling back to the browser if the saved token fails.
pub fn init_auth(agent: &ureq::Agent, client_id: &str) {
    set_session(None);
    if let Some(saved) = load_session() {
        if let Some(token) = &saved.token {
            // A saved token is activated only after the server verifies it.
            if let Ok(verified) =
                verify_token_with_cookie(agent, client_id, token, saved.datadome_cookie.as_deref())
            {
                let _ = save_session(&verified);
                return;
            }
        }
    }

    // Auto-detect browser login if available
    let _ = import_from_browser(agent, client_id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_cookie_is_validated_and_attached() {
        let token = "opaque-token-0123456789";
        let request = session_request(
            ureq::get("https://api-v2.soundcloud.com/me"),
            token,
            Some("cookie-value~123"),
        )
        .unwrap();
        assert_eq!(
            request.header("Cookie"),
            Some("oauth_token=opaque-token-0123456789; datadome=cookie-value~123")
        );
        assert_eq!(
            request.header("Authorization"),
            Some("OAuth opaque-token-0123456789")
        );
        for invalid in ["abc; another=bad", "abc\r\nInjected: bad", ""] {
            assert!(session_request(
                ureq::get("https://api-v2.soundcloud.com/me"),
                token,
                Some(invalid)
            )
            .is_err());
        }
    }

    #[test]
    fn reads_datadome_from_pasted_session_without_mixing_accounts() {
        assert_eq!(
            pasted_datadome("Cookie: oauth_token=opaque-token-0123456789; datadome=cookie~value"),
            Some("cookie~value".to_string())
        );
        assert_eq!(
            pasted_datadome(
                r#"{"access_token":"opaque-token-0123456789","datadome_cookie":"cookie~value"}"#
            ),
            Some("cookie~value".to_string())
        );
        assert_eq!(pasted_datadome(r#"{"datadome_cookie":"bad;cookie"}"#), None);
    }

    #[test]
    fn preserves_opaque_tokens_and_all_supported_wrappers() {
        for token in [
            "2-329470-1438384991-pf74epieclptT",
            "5-new-format-soundcloud-secret-that-must-not-be-truncated",
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjMifQ.signature_1234567890",
            "AbCdEf0123456789+/~==",
        ] {
            for input in [
                token.to_string(),
                format!("OAuth {token}"),
                format!("Authorization: Bearer {token}"),
                format!("Cookie: other=1; oauth_token={token}; next=2"),
                format!(
                    "https://soundcloud.com/?access_token={}",
                    urlencoding::encode(token)
                ),
                serde_json::json!({"access_token": token, "expires_in": 3600}).to_string(),
            ] {
                assert_eq!(clean_oauth_token(&input).as_deref(), Some(token));
            }
        }
        let long = format!("5-{}", "x".repeat(200));
        assert_eq!(clean_oauth_token(&long), Some(long));
    }

    #[test]
    fn rejects_invalid_or_ambiguous_input() {
        for input in [
            "",
            "short",
            "a token with spaces",
            "<html>not a token</html>",
            "{broken json}",
            r#"{"refresh_token":"AbCdEf0123456789"}"#,
            "AbCdEf0123456789\r\nX-Injected: yes",
            "AbCdEf=0123456789",
        ] {
            assert_eq!(clean_oauth_token(input), None);
        }
        assert_eq!(clean_oauth_token(&"x".repeat(8193)), None);
    }

    #[test]
    fn cookie_query_uses_live_soundcloud_records() {
        let connection = rusqlite::Connection::open_in_memory().unwrap();
        connection.execute_batch(
            "CREATE TABLE moz_cookies (host TEXT, name TEXT, value TEXT, lastAccessed INTEGER, expiry INTEGER);
             INSERT INTO moz_cookies VALUES
             ('evil-soundcloud.com', 'oauth_token', 'wrong-domain-0123456789', 999, 9999999999),
             ('.soundcloud.com', 'oauth_token', 'expired-token-0123456789', 998, 1),
             ('.soundcloud.com', 'oauth_token', 'deleted-token-0123456789', 997, 9999999999),
             ('.soundcloud.com', 'oauth_token', 'new-opaque-token-0123456789', 100, 9999999999),
             ('soundcloud.com', 'oauth_token', 'older-token-0123456789', 50, 9999999999),
             ('.soundcloud.com', 'datadome', 'same-profile-cookie', 101, 9999999999);
             DELETE FROM moz_cookies WHERE lastAccessed = 997;"
        ).unwrap();
        let (token, cookie, accessed) = read_profile_credentials(&connection).unwrap();
        assert_eq!(token, "new-opaque-token-0123456789");
        assert_eq!(cookie.as_deref(), Some("same-profile-cookie"));
        assert_eq!(accessed, 100);
    }
}
