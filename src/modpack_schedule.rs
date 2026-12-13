//! Scheduled modpack updates and "install this version" from the Update tab.
//!
//! Each server can have a timer: every <interval>, starting at <HH:MM> in the
//! user's time zone, check for a modpack update and either just report it or
//! install it: skip while players are online (optional), warn them in chat,
//! back up, stop, update, re-apply the server-pack launch fixes and start again.
//!
//! Settings and history live in `./modpack_schedule.json`:
//! `{ "servers": { "<id>": { enabled, interval, start, tz, mode, …, anchor,
//!   last_slot, status, history: [...], job } } }`
//!
//! Routes (admin only):
//!   GET  /servers/{id}/update/schedule
//!   POST /servers/{id}/update/schedule                    save settings
//!   POST /servers/{id}/update/schedule/run                check now
//!   POST /servers/{id}/update/schedule/install/{file_id}  install one version

use super::*;
use chrono::{Duration as CDur, NaiveDate, TimeZone};
use std::path::{Path, PathBuf};

const STATE_FILE: &str = "./modpack_schedule.json";
const MIN_INTERVAL: i64 = 60;
/// A missed slot older than this (e.g. after a reboot) is skipped, not run late.
const CATCH_UP: i64 = 15 * 60;
const HISTORY_MAX: usize = 30;

static STATE: Mutex<Option<serde_json::Value>> = Mutex::new(None);
static RUNNING: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn with_state<R>(f: impl FnOnce(&mut serde_json::Value) -> R) -> R {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        let v = std::fs::read_to_string(STATE_FILE)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .filter(|v| v.get("servers").map(|s| s.is_object()).unwrap_or(false))
            .unwrap_or_else(|| json!({"servers": {}}));
        *g = Some(v);
    }
    f(g.as_mut().unwrap())
}

fn persist(v: &serde_json::Value) {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let tmp = format!("{}.tmp", STATE_FILE);
    let ok = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)
        .and_then(|mut f| f.write_all(serde_json::to_string_pretty(v).unwrap_or_default().as_bytes()));
    if ok.is_ok() {
        let _ = std::fs::rename(&tmp, STATE_FILE);
    }
}

fn update_server<R>(sid: &str, f: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>) -> R) -> R {
    with_state(|st| {
        let servers = st["servers"].as_object_mut().unwrap();
        let e = servers.entry(sid.to_string()).or_insert_with(|| json!({}));
        if !e.is_object() {
            *e = json!({});
        }
        let r = f(e.as_object_mut().unwrap());
        persist(st);
        r
    })
}

fn server_cfg(sid: &str) -> serde_json::Map<String, serde_json::Value> {
    with_state(|st| st["servers"].get(sid).and_then(|v| v.as_object()).cloned().unwrap_or_default())
}

pub fn add_history(sid: &str, kind: &str, text: &str) {
    println!("[modpack] {} {}: {}", sid, kind, text);
    update_server(sid, |c| {
        let h = c.entry("history").or_insert_with(|| json!([]));
        if !h.is_array() {
            *h = json!([]);
        }
        let a = h.as_array_mut().unwrap();
        a.insert(0, json!({"t": chrono::Utc::now().timestamp(), "kind": kind, "text": text}));
        a.truncate(HISTORY_MAX);
    });
}

fn set_status(sid: &str, text: &str) {
    update_server(sid, |c| {
        c.insert("status".into(), json!(text));
    });
}

fn is_running(sid: &str) -> bool {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|s| s == sid)
}

/// Mark a job as started; false if one is already running for this server.
fn begin(sid: &str) -> bool {
    let mut r = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    if r.iter().any(|s| s == sid) {
        return false;
    }
    r.push(sid.to_string());
    true
}

fn end(sid: &str) {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner()).retain(|s| s != sid);
}

// ---------------------------------------------------------------- schedule math

fn parse_hhmm(s: &str) -> Option<(u32, u32)> {
    let (h, m) = s.split_once(':')?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 || !h.chars().chain(m.chars()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h <= 23 && m <= 59).then_some((h, m))
}

/// The user's time zone (sent by their browser); None = the machine's own.
fn zone(name: &str) -> Option<chrono_tz::Tz> {
    if name.is_empty() {
        None
    } else {
        name.parse().ok()
    }
}

fn local_date(epoch: i64, tz: Option<chrono_tz::Tz>) -> NaiveDate {
    match tz {
        Some(z) => z.timestamp_opt(epoch, 0).single().map(|t| t.date_naive()),
        None => chrono::Local.timestamp_opt(epoch, 0).single().map(|t| t.date_naive()),
    }
    .unwrap_or_default()
}

/// `start` on `date` in the zone, as an epoch. On the night clocks go back
/// the first of the two times is used; on the night they go forward a time
/// that doesn't exist moves on by an hour.
fn at_time(date: NaiveDate, start: &str, tz: Option<chrono_tz::Tz>) -> i64 {
    let (h, m) = parse_hhmm(start).unwrap_or((4, 0));
    let naive = date.and_hms_opt(h, m, 0).unwrap_or_default();
    let resolve = |n: chrono::NaiveDateTime| -> Option<i64> {
        match tz {
            Some(z) => z.from_local_datetime(&n).earliest().map(|t| t.timestamp()),
            None => chrono::Local.from_local_datetime(&n).earliest().map(|t| t.timestamp()),
        }
    };
    resolve(naive).or_else(|| resolve(naive + CDur::hours(1))).unwrap_or(0)
}

fn anchor_for(start: &str, now: i64, tz: &str) -> i64 {
    let z = zone(tz);
    at_time(local_date(now, z), start, z)
}

struct Sched {
    anchor: i64,
    interval: i64,
    start: String,
    tz: Option<chrono_tz::Tz>,
}

impl Sched {
    fn of(c: &serde_json::Map<String, serde_json::Value>) -> Option<Sched> {
        Some(Sched {
            anchor: c.get("anchor")?.as_i64()?,
            interval: c.get("interval").and_then(|v| v.as_i64()).filter(|v| *v >= MIN_INTERVAL)?,
            start: c.get("start").and_then(|v| v.as_str()).unwrap_or("04:00").to_string(),
            tz: zone(c.get("tz").and_then(|v| v.as_str()).unwrap_or("")),
        })
    }

    /// Most recent scheduled time <= now. Whole-day timers keep the same
    /// wall-clock time across daylight-saving changes.
    fn at_or_before(&self, now: i64) -> Option<i64> {
        if now < self.anchor {
            return None;
        }
        if self.interval % 86400 == 0 {
            let days = self.interval / 86400;
            let d0 = local_date(self.anchor, self.tz);
            let mut k = (local_date(now, self.tz) - d0).num_days() / days;
            while k >= 0 {
                let t = at_time(d0 + CDur::days(k * days), &self.start, self.tz);
                if t <= now {
                    return Some(t);
                }
                k -= 1;
            }
            return None;
        }
        Some(self.anchor + ((now - self.anchor) / self.interval) * self.interval)
    }

    fn after(&self, s: i64) -> i64 {
        if self.interval % 86400 == 0 {
            at_time(local_date(s, self.tz) + CDur::days(self.interval / 86400), &self.start, self.tz)
        } else {
            s + self.interval
        }
    }
}

fn next_run(c: &serde_json::Map<String, serde_json::Value>, now: i64) -> Option<i64> {
    if !c.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }
    let s = Sched::of(c)?;
    if now < s.anchor {
        return Some(s.anchor);
    }
    let slot = s.at_or_before(now)?;
    let last = c.get("last_slot").and_then(|v| v.as_i64());
    if last.map(|l| slot > l).unwrap_or(true) {
        Some(slot) // due now; picked up within 10 s
    } else {
        Some(s.after(slot))
    }
}

// ---------------------------------------------------------------- public view

fn defaults() -> serde_json::Value {
    json!({"enabled": false, "interval": 86400, "start": "04:00", "mode": "install", "backup": true,
           "warn": true, "warn_minutes": 5, "skip_if_players": true, "restart_after": true})
}

fn public(sid: &str) -> serde_json::Value {
    let now = chrono::Utc::now().timestamp();
    let c = server_cfg(sid);
    let mut config = defaults();
    for (k, v) in config.as_object_mut().unwrap().iter_mut() {
        if let Some(x) = c.get(k) {
            *v = x.clone();
        }
    }
    config["tz"] = json!(c.get("tz").and_then(|v| v.as_str()).unwrap_or(""));
    let local = chrono::Local::now();
    json!({
        "server": sid,
        "config": config,
        "next_run": if c.contains_key("anchor") { json!(next_run(&c, now)) } else { serde_json::Value::Null },
        "now": now,
        "tz": local.format("%:z").to_string(),
        "utc_offset_min": local.offset().local_minus_utc() / 60,
        "running": is_running(sid),
        "status": c.get("status").and_then(|v| v.as_str()).unwrap_or(""),
        "history": c.get("history").cloned().unwrap_or(json!([])),
        "job": c.get("job").cloned().unwrap_or(serde_json::Value::Null),
    })
}

// ---------------------------------------------------------------- the job

fn server_status(state: &AppState, sid: &str) -> Option<(ServerStatus, PathBuf)> {
    state
        .servers
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(sid)
        .map(|s| (s.status, s.directory.clone()))
}

fn wait_stopped(state: &AppState, sid: &str, secs: u64) -> bool {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < end {
        match server_status(state, sid) {
            None => return false,
            Some((ServerStatus::Running, _)) | Some((ServerStatus::Starting, _)) | Some((ServerStatus::Stopping, _)) => {}
            Some(_) => return true,
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    false
}

fn api(sid: &str, rest: &str) -> String {
    format!("/servers/{}{}", url_encode_segment(sid), rest)
}

fn say(sid: &str, msg: &str) {
    let _ = internal::call("POST", &api(sid, "/cmd"), Some(json!({"cmd": format!("say {}", msg)})), 30);
}

fn labelled_backup(sid: &str, label: &str) -> Result<(), String> {
    let r = internal::call("POST", &api(sid, "/backup"), None, 1800)?;
    if let Some(name) = r.get("backup").and_then(|v| v.as_str()) {
        let l: String = label.chars().take(60).collect();
        server_extras::set_label(sid, name, &l);
    }
    Ok(())
}

/// Server packs ship variables.txt defaults that fight the panel; re-apply our fixes.
pub fn fix_server_pack(dir: &Path) -> bool {
    let path = dir.join("variables.txt");
    let Ok(txt) = std::fs::read_to_string(&path) else { return false };
    let mut out: Vec<String> = Vec::new();
    for line in txt.split('\n') {
        let mut l = line.to_string();
        if l.starts_with("RESTART=") {
            l = "RESTART=false".into();
        } else if l.starts_with("WAIT_FOR_USER_INPUT=") {
            l = "WAIT_FOR_USER_INPUT=false".into();
        } else if l.starts_with("JAVA_ARGS=\"") {
            let start = "JAVA_ARGS=\"".len();
            let close = l[start..].find('"').map(|i| start + i);
            let end = close.unwrap_or(l.len());
            // -Xms<n>[KMGT] -> -Xms1G (the panel's memory limit is -Xmx)
            let mut seg = l[..end].to_string();
            if let Some(i) = seg.find("-Xms") {
                let digits = seg[i + 4..].chars().take_while(|c| c.is_ascii_digit()).count();
                if digits > 0 {
                    let mut j = i + 4 + digits;
                    if seg[j..].starts_with(|c: char| "KkMmGgTt".contains(c)) {
                        j += 1;
                    }
                    let boundary = seg[j..].chars().next().map(|c| !(c.is_alphanumeric() || c == '_')).unwrap_or(true);
                    if boundary {
                        seg.replace_range(i..j, "-Xms1G");
                    }
                }
            }
            l = format!("{}{}", seg, &l[end..]);
            if close.is_none() {
                l.push('"'); // repair a missing closing quote
            }
        }
        out.push(l);
    }
    let new = out.join("\n");
    if new != txt && std::fs::write(&path, new).is_ok() {
        return true;
    }
    false
}

// An update replaces the server folder, including backups/. Park the backup
// zips (hard links: instant, no extra space) and put them back afterwards.
fn kept_dir(sid: &str) -> PathBuf {
    PathBuf::from("./servers/.msm-kept-backups").join(sid)
}

fn park_backups(dir: &Path, sid: &str) {
    let dst = kept_dir(sid);
    let _ = std::fs::create_dir_all(&dst);
    if let Ok(rd) = std::fs::read_dir(dir.join("backups")) {
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
                let t = dst.join(e.file_name());
                if !t.exists() {
                    let _ = std::fs::hard_link(e.path(), t);
                }
            }
        }
    }
}

fn restore_backups(dir: &Path, sid: &str) {
    let src = kept_dir(sid);
    let Ok(rd) = std::fs::read_dir(&src) else { return };
    let dst = dir.join("backups");
    let _ = std::fs::create_dir_all(&dst);
    for e in rd.flatten() {
        let t = dst.join(e.file_name());
        if !t.exists() {
            let _ = std::fs::hard_link(e.path(), &t);
        }
        let _ = std::fs::remove_file(e.path());
    }
    let _ = std::fs::remove_dir(&src);
}

fn plural(n: i64) -> &'static str {
    if n == 1 { "" } else { "s" }
}

fn run_job(state: web::Data<AppState>, sid: String, check_only: bool) {
    if !begin(&sid) {
        return;
    }
    let cfg = server_cfg(&sid);
    let flag = |k: &str, d: bool| cfg.get(k).and_then(|v| v.as_bool()).unwrap_or(d);
    let mut installed = false;
    let res: Result<(), String> = (|| {
        set_status(&sid, "Checking for updates…");
        let chk = internal::call("GET", &api(&sid, "/update/check"), None, 120)?;
        if chk.get("not_linked").and_then(|v| v.as_bool()).unwrap_or(false) {
            return Err("not linked to a CurseForge modpack (link it in the Update tab)".to_string());
        }
        let cur = chk.get("current_version").and_then(|v| v.as_str()).unwrap_or("current");
        let cur = cur.trim_start_matches("curseforge-").replace(".zip", "");
        let latest = chk.get("latest_file_name").and_then(|v| v.as_str()).unwrap_or("").replace(".zip", "");
        if !chk.get("has_update").and_then(|v| v.as_bool()).unwrap_or(false) {
            add_history(&sid, "info", &format!("Checked · up to date ({})", cur));
            return Ok(());
        }
        if check_only || cfg.get("mode").and_then(|v| v.as_str()) != Some("install") {
            add_history(&sid, "update", &format!("Update available: {} → {}", cur, latest));
            return Ok(());
        }
        let (status, dir) = server_status(&state, &sid).ok_or("No such server")?;
        let was_running = status == ServerStatus::Running;
        let players = if was_running { count_online_players(&dir.to_string_lossy()) } else { 0 };
        if players > 0 && flag("skip_if_players", true) {
            add_history(&sid, "skip", &format!("Skipped · {} player{} online · {} waiting", players, plural(players), latest));
            return Ok(());
        }
        if players > 0 && flag("warn", true) {
            let mins = cfg.get("warn_minutes").and_then(|v| v.as_i64()).unwrap_or(5).clamp(1, 60);
            set_status(&sid, &format!("Warning players ({} min)…", mins));
            say(&sid, &format!("[Auto-update] Server restarts in {} minute{} to update the modpack.", mins, plural(mins)));
            std::thread::sleep(std::time::Duration::from_secs((mins * 60 - 30).max(0) as u64));
            say(&sid, "[Auto-update] Restarting in 30 seconds.");
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
        let mut backed = false;
        if flag("backup", true) {
            set_status(&sid, "Backing up…");
            labelled_backup(&sid, &format!("Before update to {}", latest))?;
            backed = true;
        }
        if was_running {
            set_status(&sid, "Stopping server…");
            internal::call("POST", &api(&sid, "/stop"), None, 120)?;
            if !wait_stopped(&state, &sid, 240) {
                add_history(&sid, "error", "Update aborted · server did not stop");
                return Ok(());
            }
        }
        set_status(&sid, &format!("Installing {}…", latest));
        park_backups(&dir, &sid);
        let r = internal::call("POST", &api(&sid, "/update/perform"), None, 3600);
        restore_backups(&dir, &sid);
        if let Err(e) = r {
            add_history(&sid, "error", &format!("Update to {} failed: {}{}", latest, e, if backed { " · backup made" } else { "" }));
            if was_running && flag("restart_after", true) {
                let _ = internal::call("POST", &api(&sid, "/start"), None, 60);
            }
            return Ok(());
        }
        let dir = server_status(&state, &sid).map(|(_, d)| d).unwrap_or(dir);
        let fixed = fix_server_pack(&dir);
        let mut restarted = "";
        if was_running && flag("restart_after", true) {
            set_status(&sid, "Starting server…");
            std::thread::sleep(std::time::Duration::from_secs(6)); // start scripts made executable first
            internal::call("POST", &api(&sid, "/start"), None, 60)?;
            restarted = " · restarted";
        }
        installed = true;
        add_history(&sid, "ok", &format!(
            "Updated {} → {}{}{}{}",
            cur, latest,
            if backed { " · backup made" } else { "" },
            if fixed { " · launch settings fixed" } else { "" },
            restarted
        ));
        Ok(())
    })();
    if let Err(e) = res {
        add_history(&sid, "error", &format!("Failed: {}", e));
    }
    end(&sid);
    set_status(&sid, "");
    if installed {
        maintenance::cache_after("after modpack update", Some(sid), 60);
    }
}

fn run_version(state: web::Data<AppState>, sid: String, file_id: i64, label: String) {
    if !begin(&sid) {
        return;
    }
    update_server(&sid, |c| {
        c.insert("job".into(), json!({"type": "version", "label": label, "started": chrono::Utc::now().timestamp()}));
    });
    let mut installed = false;
    let res: Result<(), String> = (|| {
        let (status, dir) = server_status(&state, &sid).ok_or("No such server")?;
        let was_running = status == ServerStatus::Running;
        set_status(&sid, "Backing up…");
        labelled_backup(&sid, &format!("Before installing {}", label))?;
        if was_running {
            set_status(&sid, "Stopping server…");
            internal::call("POST", &api(&sid, "/stop"), None, 120)?;
            if !wait_stopped(&state, &sid, 240) {
                add_history(&sid, "error", &format!("Install of {} aborted · server did not stop · backup made", label));
                return Ok(());
            }
        }
        set_status(&sid, &format!("Downloading and installing {}…", label));
        park_backups(&dir, &sid);
        let r = internal::call("POST", &api(&sid, &format!("/update/install/{}", file_id)), None, 3600);
        restore_backups(&dir, &sid);
        if let Err(e) = r {
            add_history(&sid, "error", &format!("Install of {} failed: {} · backup made", label, e));
            if was_running {
                let _ = internal::call("POST", &api(&sid, "/start"), None, 60);
            }
            return Ok(());
        }
        let dir = server_status(&state, &sid).map(|(_, d)| d).unwrap_or(dir);
        let fixed = fix_server_pack(&dir);
        if was_running {
            set_status(&sid, "Starting server…");
            std::thread::sleep(std::time::Duration::from_secs(6));
            internal::call("POST", &api(&sid, "/start"), None, 60)?;
        }
        installed = true;
        add_history(&sid, "ok", &format!(
            "Installed {} (chosen by hand) · backup made{}{}",
            label,
            if fixed { " · launch settings fixed" } else { "" },
            if was_running { " · restarted" } else { "" }
        ));
        Ok(())
    })();
    if let Err(e) = res {
        add_history(&sid, "error", &format!("Install of {} failed: {}", label, e));
    }
    end(&sid);
    update_server(&sid, |c| {
        if let Some(j) = c.get_mut("job").and_then(|j| j.as_object_mut()) {
            j.insert("finished".into(), json!(chrono::Utc::now().timestamp()));
        }
        c.insert("status".into(), json!(""));
    });
    if installed {
        maintenance::cache_after("after modpack update", Some(sid), 60);
    }
}

/// Every 10 s: start the check for any server whose slot came up.
pub fn spawn_scheduler(state: web::Data<AppState>) {
    // a job that was interrupted by a panel restart must not stay "running"
    with_state(|st| {
        if let Some(m) = st["servers"].as_object_mut() {
            for c in m.values_mut() {
                if let Some(o) = c.as_object_mut() {
                    o.insert("status".into(), json!(""));
                }
            }
        }
        persist(st);
    });
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(10));
        let now = chrono::Utc::now().timestamp();
        let items: Vec<(String, serde_json::Map<String, serde_json::Value>)> = with_state(|st| {
            st["servers"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .filter_map(|(k, v)| v.as_object().map(|o| (k.clone(), o.clone())))
                        .filter(|(_, o)| o.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false))
                        .collect()
                })
                .unwrap_or_default()
        });
        for (sid, cfg) in items {
            let Some(s) = Sched::of(&cfg) else { continue };
            let Some(slot) = s.at_or_before(now) else { continue };
            let last = cfg.get("last_slot").and_then(|v| v.as_i64()).unwrap_or(0);
            if slot <= last {
                continue;
            }
            update_server(&sid, |c| {
                c.insert("last_slot".into(), json!(slot));
            });
            if now - slot > CATCH_UP {
                let when = chrono::Local.timestamp_opt(slot, 0).single().map(|t| t.format("%a %H:%M").to_string()).unwrap_or_default();
                add_history(&sid, "skip", &format!("Missed {} (server was off) · waiting for next time", when));
                continue;
            }
            if state.servers.read().unwrap_or_else(|e| e.into_inner()).contains_key(&sid) {
                let st = state.clone();
                std::thread::spawn(move || run_job(st, sid, false));
            }
        }
    });
}

// ---------------------------------------------------------------- handlers

fn exists(state: &AppState, sid: &str) -> bool {
    state.servers.read().unwrap_or_else(|e| e.into_inner()).contains_key(sid)
}

pub async fn get_schedule(state: web::Data<AppState>, path: web::Path<String>, req: HttpRequest) -> impl Responder {
    if let Some(r) = deny_unless(&req, "admin") {
        return r;
    }
    let sid = path.into_inner();
    if !exists(&state, &sid) {
        return HttpResponse::NotFound().json(json!({"error": "No such server"}));
    }
    HttpResponse::Ok().insert_header(("Cache-Control", "no-store")).json(public(&sid))
}

pub async fn set_schedule(
    state: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<serde_json::Value>,
    req: HttpRequest,
) -> impl Responder {
    if let Some(r) = deny_unless(&req, "admin") {
        return r;
    }
    let sid = path.into_inner();
    if !exists(&state, &sid) {
        return HttpResponse::NotFound().json(json!({"error": "No such server"}));
    }
    let b = body.into_inner();
    let interval = b.get("interval").and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())));
    let Some(interval) = interval.filter(|i| (MIN_INTERVAL..=365 * 86400).contains(i)) else {
        return HttpResponse::BadRequest().json(json!({"error": "interval must be between 1 minute and 365 days"}));
    };
    let start = b.get("start").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if parse_hhmm(&start).is_none() {
        return HttpResponse::BadRequest().json(json!({"error": "start must be HH:MM"}));
    }
    let tz: String = b.get("tz").and_then(|v| v.as_str()).unwrap_or("").chars().take(64).collect();
    let tz = if zone(&tz).is_some() { tz } else { String::new() };
    let d = defaults();
    let flag = |k: &str| b.get(k).and_then(|v| v.as_bool()).unwrap_or_else(|| d[k].as_bool().unwrap_or(true));
    let enabled = b.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
    let now = chrono::Utc::now().timestamp();
    let anchor = anchor_for(&start, now, &tz);
    let warn_minutes = b.get("warn_minutes").and_then(|v| v.as_i64()).unwrap_or(5).clamp(1, 60);
    let mode = if b.get("mode").and_then(|v| v.as_str()) == Some("notify") { "notify" } else { "install" };
    let (backup, warn, skip, restart) = (flag("backup"), flag("warn"), flag("skip_if_players"), flag("restart_after"));
    update_server(&sid, |c| {
        for (k, v) in [
            ("enabled", json!(enabled)),
            ("interval", json!(interval)),
            ("start", json!(start)),
            ("mode", json!(mode)),
            ("tz", json!(tz)),
            ("backup", json!(backup)),
            ("warn", json!(warn)),
            ("skip_if_players", json!(skip)),
            ("restart_after", json!(restart)),
            ("warn_minutes", json!(warn_minutes)),
            ("anchor", json!(anchor)),
        ] {
            c.insert(k.into(), v);
        }
        // never fire immediately on save
        let s = Sched::of(c).and_then(|s| s.at_or_before(now));
        c.insert("last_slot".into(), json!(s));
    });
    if enabled {
        // turn off the panel's own minute-based check so updates don't happen twice
        let p = api(&sid, "/update/config");
        let _ = web::block(move || internal::call("POST", &p, Some(json!({"update_check_interval_minutes": 0})), 30)).await;
    }
    HttpResponse::Ok().json(public(&sid))
}

pub async fn run_now(state: web::Data<AppState>, path: web::Path<String>, req: HttpRequest) -> impl Responder {
    if let Some(r) = deny_unless(&req, "admin") {
        return r;
    }
    let sid = path.into_inner();
    if !exists(&state, &sid) {
        return HttpResponse::NotFound().json(json!({"error": "No such server"}));
    }
    if is_running(&sid) {
        return HttpResponse::Conflict().json(json!({"error": "Already running"}));
    }
    let (st, id) = (state.clone(), sid.clone());
    std::thread::spawn(move || run_job(st, id, true));
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    HttpResponse::Accepted().json(public(&sid))
}

pub async fn install_version(
    state: web::Data<AppState>,
    path: web::Path<(String, i64)>,
    body: Option<web::Json<serde_json::Value>>,
    req: HttpRequest,
) -> impl Responder {
    if let Some(r) = deny_unless(&req, "admin") {
        return r;
    }
    let (sid, file_id) = path.into_inner();
    if !exists(&state, &sid) {
        return HttpResponse::NotFound().json(json!({"error": "No such server"}));
    }
    if is_running(&sid) {
        return HttpResponse::Conflict().json(json!({"error": "Something is already running for this server"}));
    }
    let label: String = body
        .and_then(|b| b.get("label").and_then(|v| v.as_str()).map(|s| s.to_string()))
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("file {}", file_id))
        .chars()
        .take(120)
        .collect();
    let (st, id) = (state.clone(), sid.clone());
    std::thread::spawn(move || run_version(st, id, file_id, label));
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    HttpResponse::Accepted().json(public(&sid))
}

/// One-time move of the old helper's saved state (copied next to the panel
/// by the installer as `./msm-updater-state.json`) into the panel's files.
pub fn migrate_from_helper() {
    let src = "./msm-updater-state.json";
    let Ok(t) = std::fs::read_to_string(src) else { return };
    let Ok(old) = serde_json::from_str::<serde_json::Value>(&t) else { return };
    if !Path::new(STATE_FILE).exists() {
        let mut servers = old.get("servers").cloned().unwrap_or(json!({}));
        if let Some(m) = servers.as_object_mut() {
            for c in m.values_mut() {
                if let Some(o) = c.as_object_mut() {
                    o.insert("status".into(), json!(""));
                }
            }
        }
        let v = json!({"servers": servers});
        persist(&v);
        *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(v);
    }
    if !Path::new("./backup_labels.json").exists() {
        if let Some(l) = old.get("backup_labels") {
            let _ = std::fs::write("./backup_labels.json", l.to_string());
        }
    }
    if !Path::new("./known_servers.json").exists() {
        if let Some(k) = old.get("known_servers") {
            let _ = std::fs::write("./known_servers.json", k.to_string());
        }
    }
    let _ = std::fs::rename(src, format!("{}.migrated", src));
    println!("[modpack] moved schedules, backup labels and known servers over from the old helper");
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;

    fn cfg(anchor: i64, interval: i64, start: &str, tz: &str) -> serde_json::Map<String, serde_json::Value> {
        json!({"enabled": true, "anchor": anchor, "interval": interval, "start": start, "tz": tz})
            .as_object()
            .unwrap()
            .clone()
    }

    #[test]
    fn daily_keeps_wall_clock_across_dst() {
        let tz: chrono_tz::Tz = "Europe/Ljubljana".parse().unwrap();
        // 2026-03-27 04:00 local (CET), daily
        let a = tz.with_ymd_and_hms(2026, 3, 27, 4, 0, 0).unwrap().timestamp();
        let c = cfg(a, 86400, "04:00", "Europe/Ljubljana");
        let s = Sched::of(&c).unwrap();
        // 2026-03-30 10:00 local (after the switch to CEST on the 29th)
        let now = tz.with_ymd_and_hms(2026, 3, 30, 10, 0, 0).unwrap().timestamp();
        let slot = s.at_or_before(now).unwrap();
        let local = tz.timestamp_opt(slot, 0).unwrap();
        assert_eq!((local.day(), local.format("%H:%M").to_string()), (30, "04:00".to_string()));
        let next = tz.timestamp_opt(s.after(slot), 0).unwrap();
        assert_eq!((next.day(), next.format("%H:%M").to_string()), (31, "04:00".to_string()));
    }

    #[test]
    fn short_interval_and_next_run() {
        let c0 = cfg(1_000_000, 600, "16:50", "");
        let s = Sched::of(&c0).unwrap();
        assert_eq!(s.at_or_before(999_999), None);
        assert_eq!(s.at_or_before(1_000_650), Some(1_000_600));
        let mut c = c0.clone();
        c.insert("last_slot".into(), json!(1_000_600));
        assert_eq!(next_run(&c, 1_000_650), Some(1_001_200));
        c.insert("last_slot".into(), json!(1_000_000));
        assert_eq!(next_run(&c, 1_000_650), Some(1_000_600));
    }

    #[test]
    fn hhmm() {
        assert_eq!(parse_hhmm("04:00"), Some((4, 0)));
        assert_eq!(parse_hhmm("4:05"), Some((4, 5)));
        assert_eq!(parse_hhmm("24:00"), None);
        assert_eq!(parse_hhmm("4:5"), None);
    }

    #[test]
    fn server_pack_fixes() {
        let d = std::env::temp_dir().join(format!("msm-pack-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        std::fs::write(d.join("variables.txt"), "RESTART=true\nWAIT_FOR_USER_INPUT=true\nJAVA_ARGS=\"-Xms8G -Xmx10G\n").unwrap();
        assert!(fix_server_pack(&d));
        let t = std::fs::read_to_string(d.join("variables.txt")).unwrap();
        assert_eq!(t, "RESTART=false\nWAIT_FOR_USER_INPUT=false\nJAVA_ARGS=\"-Xms1G -Xmx10G\"\n");
        assert!(!fix_server_pack(&d));
        let _ = std::fs::remove_dir_all(&d);
    }
}
