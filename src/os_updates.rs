//! Linux updates (Settings -> Servers -> Linux updates).
//!
//! Installing is done by Debian's unattended-upgrades, as root, outside the
//! panel. The panel only starts fixed actions through a narrow sudo rule
//! (`systemctl start minepanel-os@<action>.service`, see
//! extras/system/minepanel-os-updates) and reads the status file that the
//! script writes to /var/lib/minepanel-os/status.json.
//!
//! The panel decides when the machine may restart for an update (a new
//! kernel, for example): only inside the chosen night window and only when
//! nobody is playing. Running servers are stopped cleanly first and started
//! again after the restart, the same way as for a panel update.
//!
//! Routes: GET/POST /settings/os-updates (admins only).

use super::*;

const STATUS_FILE: &str = "/var/lib/minepanel-os/status.json";
const SETTINGS_FILE: &str = "./os_updates.json";

#[derive(Serialize, Deserialize, Clone)]
pub struct OsSettings {
    /// "off" or "window"
    #[serde(default = "off")]
    pub reboot_mode: String,
    /// hour of day (local time) the restart window opens; it lasts 2 hours
    #[serde(default = "four")]
    pub window_start: u32,
    #[serde(default)]
    pub last_reboot_at: Option<i64>,
}

fn off() -> String {
    "off".to_string()
}
fn four() -> u32 {
    4
}

impl Default for OsSettings {
    fn default() -> Self {
        OsSettings { reboot_mode: off(), window_start: 4, last_reboot_at: None }
    }
}

fn settings() -> OsSettings {
    std::fs::read_to_string(SETTINGS_FILE)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_settings(s: &OsSettings) {
    if let Ok(t) = serde_json::to_string_pretty(s) {
        let tmp = format!("{}.tmp", SETTINGS_FILE);
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(&tmp, SETTINGS_FILE);
        }
    }
}

/// The status the root script last wrote, or None when Linux updates are not
/// set up on this machine (installer without the extras).
fn read_status() -> Option<serde_json::Value> {
    let s = std::fs::read_to_string(STATUS_FILE).ok()?;
    serde_json::from_str(&s).ok()
}

/// Start one of the allowed actions through sudo.
fn run_action(action: &str, no_block: bool) -> Result<(), String> {
    let unit = format!("minepanel-os@{}.service", action);
    let args: Vec<&str> = if no_block { vec!["start", "--no-block", &unit] } else { vec!["start", &unit] };
    let (ok, out) = systemctl_cmd(&args);
    if ok {
        Ok(())
    } else {
        Err(if out.is_empty() { "The action could not be started".to_string() } else { out })
    }
}

fn in_window(start: u32, hour: u32) -> bool {
    let end = (start + 2) % 24;
    if start < end {
        hour >= start && hour < end
    } else {
        hour >= start || hour < end
    }
}

fn status_json() -> serde_json::Value {
    let s = settings();
    let st = read_status();
    json!({
        "available": st.is_some(),
        "status": st,
        // /run/reboot-required is checked live, the status file may be older
        "reboot_required": std::path::Path::new("/run/reboot-required").exists(),
        "reboot_mode": s.reboot_mode,
        "window_start": s.window_start,
        "last_reboot_at": s.last_reboot_at,
    })
}

pub async fn get_os_updates(req: HttpRequest) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    HttpResponse::Ok().json(status_json())
}

pub async fn set_os_updates(req: HttpRequest, body: web::Json<serde_json::Value>) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let mut s = settings();
    if let Some(m) = body.get("reboot_mode").and_then(|v| v.as_str()) {
        if m != "off" && m != "window" {
            return HttpResponse::BadRequest().json(json!({"error": "reboot_mode must be off or window"}));
        }
        s.reboot_mode = m.to_string();
    }
    if let Some(h) = body.get("window_start").and_then(|v| v.as_u64()) {
        if h > 23 {
            return HttpResponse::BadRequest().json(json!({"error": "window_start must be an hour, 0-23"}));
        }
        s.window_start = h as u32;
    }
    save_settings(&s);

    let auto = body.get("auto").and_then(|v| v.as_bool());
    let install = body.get("install_now").and_then(|v| v.as_bool()).unwrap_or(false);
    let res = web::block(move || -> Result<(), String> {
        if let Some(a) = auto {
            run_action(if a { "auto-on" } else { "auto-off" }, false)?;
        }
        if install {
            run_action("install-now", true)?;
        }
        Ok(())
    })
    .await;
    match res {
        Ok(Ok(())) => HttpResponse::Ok().json(status_json()),
        Ok(Err(e)) => HttpResponse::BadRequest().json(json!({"error": format!("Linux updates are not set up on this machine: {}", e)})),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "The action failed"})),
    }
}

/// Every 5 minutes: if an update needs a restart, restarts are allowed and we
/// are inside the window, wait until nobody plays, stop the servers cleanly
/// and restart the machine. The servers start again after the restart.
pub fn spawn_background(state: web::Data<AppState>) {
    tokio::spawn(async move {
        let mut announced = false;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(300)).await;
            let s = settings();
            if s.reboot_mode != "window" || !std::path::Path::new("/run/reboot-required").exists() {
                announced = false;
                continue;
            }
            use chrono::Timelike;
            if !in_window(s.window_start, chrono::Local::now().hour()) {
                continue;
            }
            // never twice within 6 hours (a restart that did not clear the flag)
            if s.last_reboot_at.map(|t| chrono::Utc::now().timestamp() - t < 6 * 3600).unwrap_or(false) {
                continue;
            }
            let running = running_servers_with_players(&state);
            let players: i64 = running.iter().map(|(_, _, n)| *n).sum();
            if players > 0 {
                if !announced {
                    say_all(&state, "[Minepanel] Linux updates need a restart. The server will restart briefly once everyone has left.").await;
                    announced = true;
                }
                continue;
            }
            let ids: Vec<String> = running.into_iter().map(|(id, _, _)| id).collect();
            println!("[os-updates] restarting the machine for updates; {} server(s) will start again", ids.len());
            let resume = json!({"ids": ids, "version": MANAGER_VERSION, "at": chrono::Utc::now().timestamp()});
            let _ = std::fs::create_dir_all("./updates");
            let _ = std::fs::write(RESUME_SERVERS_PATH, resume.to_string());
            if !ids.is_empty() {
                stop_servers_and_wait(&state, &ids).await;
            }
            let mut s2 = settings();
            s2.last_reboot_at = Some(chrono::Utc::now().timestamp());
            save_settings(&s2);
            if let Ok(Err(e)) = web::block(|| run_action("reboot", true)).await {
                eprintln!("[os-updates] could not restart: {}", e);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::in_window;

    #[test]
    fn restart_window() {
        assert!(in_window(4, 4));
        assert!(in_window(4, 5));
        assert!(!in_window(4, 6));
        assert!(!in_window(4, 3));
        // wraps past midnight
        assert!(in_window(23, 23));
        assert!(in_window(23, 0));
        assert!(!in_window(23, 1));
    }
}
