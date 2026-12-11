//! Background jobs (modpack schedule, port and log upkeep) use the panel's own
//! HTTP actions, so a scheduled backup or update goes through exactly the same
//! checks as one clicked in the browser. They sign in with an in-memory admin
//! session named "minepanel" that exists only while the panel runs; it shows
//! up under that name in the activity log.

use super::*;
use std::sync::OnceLock;

static TOKEN: OnceLock<String> = OnceLock::new();
static BASE: OnceLock<String> = OnceLock::new();
pub const SYSTEM_NAME: &str = "minepanel";

pub fn init(state: &web::Data<AppState>, bind: &str, port: u16) {
    let host = match bind.parse::<std::net::IpAddr>() {
        Ok(ip) if ip.is_unspecified() => "127.0.0.1".to_string(),
        Ok(std::net::IpAddr::V6(v6)) => format!("[{}]", v6),
        Ok(ip) => ip.to_string(),
        Err(_) => "127.0.0.1".to_string(),
    };
    let _ = BASE.set(format!("http://{}:{}", host, port));
    let token = TOKEN.get_or_init(new_session_token).clone();
    refresh(state, &token);
    // keep the session inside its 7-day lifetime
    let st = state.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
        refresh(&st, &token);
    });
}

fn refresh(state: &web::Data<AppState>, token: &str) {
    state.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(
        token.to_string(),
        Session {
            username: SYSTEM_NAME.to_string(),
            permission_level: "admin".to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
        },
    );
}

/// Blocking call to the panel's own API. Run it from a plain thread or
/// `spawn_blocking`, never directly on an async worker.
pub fn call(method: &str, path: &str, body: Option<serde_json::Value>, timeout_secs: u64) -> Result<serde_json::Value, String> {
    let base = BASE.get().ok_or("panel not ready")?;
    let token = TOKEN.get().ok_or("panel not ready")?;
    let req = ureq::request(method, &format!("{}{}", base, path))
        .set("Authorization", &format!("Bearer {}", token))
        .timeout(std::time::Duration::from_secs(timeout_secs));
    let res = match body {
        Some(b) => req.set("Content-Type", "application/json").send_string(&b.to_string()),
        None => req.call(),
    };
    match res {
        Ok(r) => {
            let txt = r.into_string().unwrap_or_default();
            if txt.trim().is_empty() {
                Ok(json!({}))
            } else {
                Ok(serde_json::from_str(&txt).unwrap_or_else(|_| json!({"raw": txt})))
            }
        }
        Err(ureq::Error::Status(code, r)) => {
            let txt = r.into_string().unwrap_or_default();
            let v: serde_json::Value = serde_json::from_str(&txt).unwrap_or(json!({}));
            Err(v
                .get("error")
                .or_else(|| v.get("message"))
                .and_then(|x| x.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("HTTP {}", code)))
        }
        Err(e) => Err(e.to_string()),
    }
}
