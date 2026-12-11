//! Extras for the Files, Players, Config and Backup tabs, the CurseForge key
//! test, and background upkeep (start scripts executable, leftover Java
//! processes, duplicate ports on new servers, log limits).
//!
//! Routes (admin only unless noted):
//!   GET  /servers/{id}/files/list?path=      folder listing with sizes and dates
//!   POST /servers/{id}/files/rename          {from, to}
//!   POST /servers/{id}/files/zip             {paths: [...]} -> zip download
//!   GET  /servers/{id}/players/info          known / online / lists (any role)
//!   POST /servers/{id}/players/fix-ids       fill missing UUIDs (server stopped)
//!   GET  /servers/{id}/config/properties     common server.properties + memory
//!   POST /servers/{id}/config/properties
//!   GET  /servers/{id}/backups/labels
//!   POST /servers/{id}/backups/labels        {name, label}
//!   POST /settings/api-key/test

use super::*;
use std::path::{Path, PathBuf};

const LABELS_FILE: &str = "./backup_labels.json";
const KNOWN_FILE: &str = "./known_servers.json";
static LABELS_LOCK: Mutex<()> = Mutex::new(());

fn bad(msg: impl Into<String>) -> HttpResponse {
    HttpResponse::BadRequest().json(json!({"error": msg.into()}))
}

fn admin_only(req: &HttpRequest) -> Option<HttpResponse> {
    deny_unless(req, "admin")
}

/// The server's folder, resolved and checked to be inside ./servers.
pub fn server_dir(state: &AppState, id: &str) -> Result<PathBuf, String> {
    let d = state
        .servers
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(id)
        .map(|s| s.directory.clone())
        .ok_or("No such server")?;
    let base = std::fs::canonicalize("./servers").map_err(|_| "Servers folder missing")?;
    let full = std::fs::canonicalize(&d).map_err(|_| "Server folder missing")?;
    if full == base || !full.starts_with(&base) {
        return Err("bad server".into());
    }
    Ok(full)
}

/// `rel` inside `base` (symlinks resolved). The target must exist.
fn inside(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel = rel.trim().trim_matches('/');
    if rel.contains('\0') {
        return Err("bad path".into());
    }
    let full = std::fs::canonicalize(base.join(rel)).map_err(|_| "Not found".to_string())?;
    if full != base && !full.starts_with(base) {
        return Err("Path is outside the server folder".into());
    }
    Ok(full)
}

fn mtime_secs(m: &std::fs::Metadata) -> i64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------- files

pub fn list_dir(base: &Path, rel: &str) -> Result<serde_json::Value, String> {
    let full = inside(base, rel)?;
    let mut out = Vec::new();
    for e in std::fs::read_dir(&full).map_err(|e| e.to_string())?.flatten() {
        let Ok(m) = std::fs::symlink_metadata(e.path()) else { continue };
        let name = e.file_name().to_string_lossy().to_string();
        let mut item = json!({"name": name, "is_dir": m.is_dir(), "mtime": mtime_secs(&m)});
        if m.is_dir() {
            item["count"] = match std::fs::read_dir(e.path()) {
                Ok(it) => json!(it.take(10_000).count()),
                Err(_) => serde_json::Value::Null,
            };
        } else {
            item["size"] = json!(m.len());
        }
        out.push(item);
    }
    let shown = if full == base {
        String::new()
    } else {
        full.strip_prefix(base).map(|p| p.to_string_lossy().to_string()).unwrap_or_default()
    };
    Ok(json!({"path": shown, "files": out}))
}

pub async fn files_list(
    state: web::Data<AppState>,
    path: web::Path<String>,
    q: web::Query<HashMap<String, String>>,
    req: HttpRequest,
) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    let base = match server_dir(&state, &path.into_inner()) {
        Ok(b) => b,
        Err(e) => return bad(e),
    };
    let rel = q.get("path").cloned().unwrap_or_default();
    match web::block(move || list_dir(&base, &rel)).await {
        Ok(Ok(v)) => HttpResponse::Ok().insert_header(("Cache-Control", "no-store")).json(v),
        Ok(Err(e)) if e == "Not found" => HttpResponse::NotFound().json(json!({"error": e})),
        Ok(Err(e)) => bad(e),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Request failed"})),
    }
}

pub fn rename_in(base: &Path, from: &str, to: &str) -> Result<(), String> {
    let full = inside(base, from)?;
    if full == base {
        return Err("Can't rename the server folder".into());
    }
    if to.is_empty() || to.contains('/') || to == "." || to == ".." || to.contains('\0') || to.len() > 200 {
        return Err("Enter a name without slashes".into());
    }
    let target = full.parent().ok_or("bad path")?.join(to);
    if std::fs::symlink_metadata(&target).is_ok() {
        return Err("Something with that name already exists".into());
    }
    std::fs::rename(&full, &target).map_err(|e| e.to_string())
}

pub async fn files_rename(
    state: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<serde_json::Value>,
    req: HttpRequest,
) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    let base = match server_dir(&state, &path.into_inner()) {
        Ok(b) => b,
        Err(e) => return bad(e),
    };
    let from = body.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let to = body.get("to").and_then(|v| v.as_str()).unwrap_or("").to_string();
    match web::block(move || rename_in(&base, &from, &to)).await {
        Ok(Ok(())) => HttpResponse::Ok().json(json!({"ok": true})),
        Ok(Err(e)) => bad(e),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Request failed"})),
    }
}

const ZIP_LIMIT: u64 = 1024 * 1024 * 1024;

pub fn zip_selection(base: &Path, rels: &[String]) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut total: u64 = 0;
    let mut added = false;
    for rel in rels.iter().take(500) {
        let full = inside(base, rel)?;
        if full == base {
            return Err("Pick files or folders, not the whole server".into());
        }
        let parent = full.parent().unwrap_or(base).to_path_buf();
        let mut items: Vec<PathBuf> = Vec::new();
        let mut stack = vec![full.clone()];
        while let Some(p) = stack.pop() {
            let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
            if m.file_type().is_symlink() {
                continue;
            }
            if m.is_dir() {
                if let Ok(rd) = std::fs::read_dir(&p) {
                    for e in rd.flatten() {
                        stack.push(e.path());
                    }
                }
            } else if m.is_file() {
                items.push(p);
            }
        }
        for fp in items {
            let size = std::fs::metadata(&fp).map(|m| m.len()).unwrap_or(0);
            total += size;
            if total > ZIP_LIMIT {
                return Err("Selection is over 1 GB; download fewer files at a time".into());
            }
            let name = fp.strip_prefix(&parent).map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
            let data = std::fs::read(&fp).map_err(|e| e.to_string())?;
            z.start_file(name, opts).map_err(|e| e.to_string())?;
            z.write_all(&data).map_err(|e| e.to_string())?;
            added = true;
        }
    }
    if !added {
        return Err("Nothing found to download".into());
    }
    Ok(z.finish().map_err(|e| e.to_string())?.into_inner())
}

pub async fn files_zip(
    state: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<serde_json::Value>,
    req: HttpRequest,
) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    let base = match server_dir(&state, &path.into_inner()) {
        Ok(b) => b,
        Err(e) => return bad(e),
    };
    let rels: Vec<String> = body
        .get("paths")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    if rels.is_empty() {
        return bad("Nothing selected");
    }
    match web::block(move || {
        lower_this_thread_priority();
        zip_selection(&base, &rels)
    })
    .await
    {
        Ok(Ok(data)) => HttpResponse::Ok()
            .content_type("application/zip")
            .insert_header(("Cache-Control", "no-store"))
            .body(data),
        Ok(Err(e)) => bad(e),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Request failed"})),
    }
}

// ---------------------------------------------------------------- players

fn jload(p: &Path) -> serde_json::Value {
    std::fs::read_to_string(p)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(serde_json::Value::Null)
}

/// "… ]: [Not Secure] Steve joined the game" -> ("Steve", true)
pub fn join_line(line: &str) -> Option<(String, bool)> {
    let line = line.trim_end();
    let (rest, joined) = if let Some(r) = line.strip_suffix(" joined the game") {
        (r, true)
    } else if let Some(r) = line.strip_suffix(" left the game") {
        (r, false)
    } else {
        return None;
    };
    let i = rest.rfind("]: ")?;
    let mut name = &rest[i + 3..];
    if name.starts_with('[') {
        let close = name.find("] ")?;
        name = &name[close + 2..];
    }
    let ok = !name.is_empty()
        && name.len() <= 32
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    ok.then(|| (name.to_string(), joined))
}

/// "[08Dec2026 11:29:46] …" or "[11:29:46] …" -> "11:29"
pub fn line_time(line: &str) -> String {
    let Some(mut s) = line.strip_prefix('[') else { return String::new() };
    let b = s.as_bytes();
    if b.len() > 10
        && b[..2].iter().all(|c| c.is_ascii_digit())
        && b[2..5].iter().all(|c| c.is_ascii_alphabetic())
        && b[5..9].iter().all(|c| c.is_ascii_digit())
        && b[9] == b' '
    {
        s = &s[10..];
    }
    let h: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
    if h.is_empty() || h.len() > 2 {
        return String::new();
    }
    let rest = &s[h.len()..];
    let Some(rest) = rest.strip_prefix(':') else { return String::new() };
    let m: String = rest.chars().take(2).collect();
    if m.len() == 2 && m.chars().all(|c| c.is_ascii_digit()) {
        format!("{}:{}", h, m)
    } else {
        String::new()
    }
}

pub fn players_info(d: &Path) -> serde_json::Value {
    let mut known: Vec<serde_json::Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    if let Some(arr) = jload(&d.join("usercache.json")).as_array() {
        for e in arr {
            let Some(n) = e.get("name").and_then(|v| v.as_str()) else { continue };
            if n.is_empty() || !seen.insert(n.to_lowercase()) {
                continue;
            }
            // the cache entry expires one month after the last login
            let last = e
                .get("expiresOn")
                .and_then(|v| v.as_str())
                .and_then(|s| chrono::DateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S %z").ok())
                .and_then(|t| t.checked_sub_months(chrono::Months::new(1)))
                .map(|t| t.timestamp());
            known.push(json!({"name": n, "uuid": e.get("uuid").and_then(|v| v.as_str()).unwrap_or(""), "last_seen": last}));
        }
    }
    let mut online: std::collections::BTreeSet<String> = Default::default();
    let mut joined_at = serde_json::Map::new();
    if let Ok(bytes) = std::fs::read(d.join("logs").join("latest.log")) {
        for line in String::from_utf8_lossy(&bytes).lines() {
            if !line.contains("the game") {
                continue;
            }
            if let Some((name, joined)) = join_line(line) {
                let n = name.to_lowercase();
                if joined {
                    joined_at.insert(n.clone(), json!(line_time(line)));
                    online.insert(n);
                } else {
                    online.remove(&n);
                }
            }
        }
    }
    let mut lists = serde_json::Map::new();
    for (key, file) in [("ops", "ops.json"), ("whitelist", "whitelist.json"), ("banned_players", "banned-players.json"), ("banned_ips", "banned-ips.json")] {
        let v = jload(&d.join(file));
        lists.insert(key.into(), if v.is_array() { v } else { json!([]) });
    }
    let missing = ["ops", "whitelist", "banned_players"]
        .iter()
        .filter_map(|k| lists.get(*k).and_then(|v| v.as_array()))
        .flatten()
        .filter(|e| e.get("uuid").and_then(|v| v.as_str()).map(|s| s.is_empty()).unwrap_or(true))
        .count();
    json!({"known": known, "online": online, "joined_at": joined_at, "lists": lists, "missing_ids": missing})
}

pub async fn players_get(state: web::Data<AppState>, path: web::Path<String>, req: HttpRequest) -> impl Responder {
    if current_user(&req).is_none() {
        return HttpResponse::Unauthorized().json(json!({"error": "Authentication required"}));
    }
    let d = match server_dir(&state, &path.into_inner()) {
        Ok(b) => b,
        Err(e) => return bad(e),
    };
    match web::block(move || players_info(&d)).await {
        Ok(v) => HttpResponse::Ok().insert_header(("Cache-Control", "no-store")).json(v),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Request failed"})),
    }
}

pub fn fix_ids(d: &Path) -> Result<serde_json::Value, String> {
    let ids: HashMap<String, String> = jload(&d.join("usercache.json"))
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    let n = e.get("name")?.as_str()?.to_lowercase();
                    let u = e.get("uuid")?.as_str()?.to_string();
                    (!u.is_empty()).then_some((n, u))
                })
                .collect()
        })
        .unwrap_or_default();
    let mut fixed = 0;
    let mut unknown: std::collections::BTreeSet<String> = Default::default();
    for file in ["ops.json", "whitelist.json", "banned-players.json"] {
        let p = d.join(file);
        let mut v = jload(&p);
        let Some(arr) = v.as_array_mut() else { continue };
        let mut changed = false;
        for e in arr.iter_mut() {
            let has = e.get("uuid").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false);
            let Some(name) = e.get("name").and_then(|v| v.as_str()).map(|s| s.to_string()) else { continue };
            if has || name.is_empty() {
                continue;
            }
            match ids.get(&name.to_lowercase()) {
                Some(u) => {
                    e["uuid"] = json!(u);
                    fixed += 1;
                    changed = true;
                }
                None => {
                    unknown.insert(name);
                }
            }
        }
        if changed {
            let tmp = p.with_extension("json.msm-tmp");
            std::fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &p).map_err(|e| e.to_string())?;
        }
    }
    Ok(json!({"fixed": fixed, "unknown": unknown}))
}

pub async fn players_fix_ids(state: web::Data<AppState>, path: web::Path<String>, req: HttpRequest) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    let id = path.into_inner();
    let running = state
        .servers
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(&id)
        .map(|s| s.status == ServerStatus::Running)
        .unwrap_or(false);
    if running {
        return HttpResponse::Conflict().json(json!({"error": "Stop the server first; while it runs, Minecraft fixes IDs itself"}));
    }
    let d = match server_dir(&state, &id) {
        Ok(b) => b,
        Err(e) => return bad(e),
    };
    match web::block(move || fix_ids(&d)).await {
        Ok(Ok(v)) => HttpResponse::Ok().json(v),
        Ok(Err(e)) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Request failed"})),
    }
}

// ---------------------------------------------------------------- server.properties + memory

enum Spec {
    Int(i64, i64),
    Enum(&'static [&'static str]),
    Str(usize),
    Bool,
}

fn prop_spec(k: &str) -> Option<Spec> {
    Some(match k {
        "max-players" => Spec::Int(1, 1000),
        "view-distance" | "simulation-distance" => Spec::Int(2, 32),
        "difficulty" => Spec::Enum(&["peaceful", "easy", "normal", "hard"]),
        "gamemode" => Spec::Enum(&["survival", "creative", "adventure", "spectator"]),
        "motd" => Spec::Str(200),
        "white-list" | "pvp" => Spec::Bool,
        _ => return None,
    })
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

fn to_latin1(s: &str) -> Vec<u8> {
    s.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect()
}

pub fn prop_unescape(v: &str) -> String {
    let c: Vec<char> = v.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '\\' && i + 1 < c.len() {
            let n = c[i + 1];
            if n == 'u' && i + 6 <= c.len() {
                let hex: String = c[i + 2..i + 6].iter().collect();
                if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    out.push(ch);
                    i += 6;
                    continue;
                }
            }
            out.push(match n {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                o => o,
            });
            i += 2;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

pub fn prop_escape(v: &str) -> String {
    let mut s = String::new();
    for c in v.chars() {
        let o = c as u32;
        if c == '\\' {
            s.push_str("\\\\");
        } else if c == '\n' || c == '\r' {
            s.push(' ');
        } else if !(32..=126).contains(&o) {
            if o < 0x10000 {
                s.push_str(&format!("\\u{:04x}", o));
            } else {
                s.push('?');
            }
        } else {
            s.push(c);
        }
    }
    s
}

fn mem_info_gb() -> (f64, f64) {
    let mut tot = 0f64;
    let mut avail = 0f64;
    if let Ok(t) = std::fs::read_to_string("/proc/meminfo") {
        for line in t.lines() {
            let mut it = line.split_whitespace();
            match (it.next(), it.next().and_then(|v| v.parse::<f64>().ok())) {
                (Some("MemTotal:"), Some(v)) => tot = v,
                (Some("MemAvailable:"), Some(v)) => avail = v,
                _ => {}
            }
        }
    }
    let r = |kb: f64| (kb / 1048576.0 * 10.0).round() / 10.0;
    (r(tot), r(avail))
}

/// First `-Xmx<n><G|M>` / `-Xms…` in `s`: (start, end, n, is_gb)
fn find_flag(s: &str, flag: &str) -> Option<(usize, usize, u64, bool)> {
    let mut from = 0;
    while let Some(i) = s[from..].find(flag) {
        let start = from + i;
        let digits: String = s[start + flag.len()..].chars().take_while(|c| c.is_ascii_digit()).collect();
        let unit_at = start + flag.len() + digits.len();
        let unit = s[unit_at..].chars().next();
        if !digits.is_empty() {
            if let (Ok(n), Some(u)) = (digits.parse::<u64>(), unit) {
                if "GgMm".contains(u) {
                    return Some((start, unit_at + 1, n, "Gg".contains(u)));
                }
            }
        }
        from = start + flag.len();
    }
    None
}

/// The `JAVA_ARGS="…` part of variables.txt: (line index, end of the quoted value)
fn java_args_line(lines: &[String]) -> Option<(usize, usize)> {
    let (i, line) = lines.iter().enumerate().find(|(_, l)| l.starts_with("JAVA_ARGS=\""))?;
    let start = "JAVA_ARGS=\"".len();
    let end = line[start..].find('"').map(|j| start + j).unwrap_or(line.len());
    Some((i, end))
}

fn pack_memory_gb(d: &Path) -> Option<f64> {
    let txt = std::fs::read_to_string(d.join("variables.txt")).ok()?;
    let lines: Vec<String> = txt.split('\n').map(|s| s.to_string()).collect();
    let (i, end) = java_args_line(&lines)?;
    let (_, _, n, gb) = find_flag(&lines[i][..end], "-Xmx")?;
    Some(if gb { n as f64 } else { (n as f64 / 1024.0 * 10.0).round() / 10.0 })
}

pub fn read_props(d: &Path) -> serde_json::Value {
    let mut props = serde_json::Map::new();
    let path = d.join("server.properties");
    if let Ok(bytes) = std::fs::read(&path) {
        for line in latin1(&bytes).lines() {
            let t = line.trim_start();
            if t.is_empty() || t.starts_with('#') || t.starts_with('!') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim();
                if prop_spec(k).is_some() {
                    props.insert(k.to_string(), json!(prop_unescape(v)));
                }
            }
        }
    }
    let (tot, avail) = mem_info_gb();
    json!({
        "props": props,
        "has_properties": path.exists(),
        "pack_memory_gb": pack_memory_gb(d),
        "machine": {"total_gb": tot, "available_gb": avail},
    })
}

pub fn write_props(d: &Path, body: &serde_json::Value) -> Result<serde_json::Value, String> {
    let mut clean: Vec<(String, String)> = Vec::new();
    if let Some(obj) = body.get("props").and_then(|v| v.as_object()) {
        for (k, v) in obj {
            let Some(spec) = prop_spec(k) else { continue };
            let as_text = match v {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let val = match spec {
                Spec::Int(lo, hi) => {
                    let n: i64 = as_text.trim().parse().map_err(|_| format!("{} must be a number", k))?;
                    if n < lo || n > hi {
                        return Err(format!("{} must be {}–{}", k, lo, hi));
                    }
                    n.to_string()
                }
                Spec::Enum(opts) => {
                    if !opts.contains(&as_text.as_str()) {
                        return Err(format!("bad {}", k));
                    }
                    as_text
                }
                Spec::Bool => (if v == &json!(true) || as_text == "true" { "true" } else { "false" }).to_string(),
                Spec::Str(max) => prop_escape(&as_text).chars().take(max * 6).collect(),
            };
            clean.push((k.clone(), val));
        }
    }
    let path = d.join("server.properties");
    if !clean.is_empty() && path.exists() {
        let text = latin1(&std::fs::read(&path).map_err(|e| e.to_string())?);
        let mut lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
        let mut seen = std::collections::HashSet::new();
        for line in lines.iter_mut() {
            let t = line.trim_start();
            if t.starts_with('#') || t.starts_with('!') {
                continue;
            }
            if let Some((k, _)) = line.split_once('=') {
                let k = k.trim().to_string();
                if let Some((_, v)) = clean.iter().find(|(ck, _)| *ck == k) {
                    *line = format!("{}={}", k, v);
                    seen.insert(k);
                }
            }
        }
        let extra: Vec<String> = clean.iter().filter(|(k, _)| !seen.contains(k)).map(|(k, v)| format!("{}={}", k, v)).collect();
        if !extra.is_empty() {
            if lines.last().map(|l| l.is_empty()).unwrap_or(false) {
                lines.pop();
                lines.extend(extra);
                lines.push(String::new());
            } else {
                lines.extend(extra);
            }
        }
        let tmp = d.join("server.properties.msm-tmp");
        std::fs::write(&tmp, to_latin1(&lines.join("\n"))).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    }

    let vt = d.join("variables.txt");
    if let Some(mem) = body.get("memory_gb").filter(|v| !v.is_null()) {
        if vt.exists() {
            let g = mem
                .as_i64()
                .or_else(|| mem.as_f64().map(|f| f as i64))
                .or_else(|| mem.as_str().and_then(|s| s.trim().parse().ok()))
                .ok_or("Memory must be a number")?;
            let (tot, _) = mem_info_gb();
            let max = (tot as i64).max(1);
            if g < 1 || g > max {
                return Err(format!("Memory must be 1–{} GB", max));
            }
            let txt = std::fs::read_to_string(&vt).map_err(|e| e.to_string())?;
            let mut lines: Vec<String> = txt.split('\n').map(|s| s.to_string()).collect();
            if let Some((i, end)) = java_args_line(&lines) {
                let (head, tail) = lines[i].split_at(end);
                let mut seg = head.to_string();
                let tail = tail.to_string();
                match find_flag(&seg, "-Xmx") {
                    Some((s, e, _, _)) => seg.replace_range(s..e, &format!("-Xmx{}G", g)),
                    None => seg.insert_str("JAVA_ARGS=\"".len(), &format!("-Xmx{}G ", g)),
                }
                if let Some((s, e, n, gb)) = find_flag(&seg, "-Xms") {
                    let ms_gb = if gb { n as f64 } else { n as f64 / 1024.0 };
                    if ms_gb > g as f64 {
                        seg.replace_range(s..e, &format!("-Xms{}G", g.min(1)));
                    }
                }
                let new_line = format!("{}{}", seg, tail);
                if new_line != lines[i] {
                    lines[i] = new_line;
                    let mode = std::fs::metadata(&vt).map(|m| {
                        use std::os::unix::fs::PermissionsExt;
                        m.permissions().mode() & 0o777
                    });
                    let tmp = d.join("variables.txt.msm-tmp");
                    std::fs::write(&tmp, lines.join("\n")).map_err(|e| e.to_string())?;
                    if let Ok(mode) = mode {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode));
                    }
                    std::fs::rename(&tmp, &vt).map_err(|e| e.to_string())?;
                }
            }
        }
    }
    Ok(read_props(d))
}

pub async fn props_get(state: web::Data<AppState>, path: web::Path<String>, req: HttpRequest) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    match server_dir(&state, &path.into_inner()) {
        Ok(d) => HttpResponse::Ok().insert_header(("Cache-Control", "no-store")).json(read_props(&d)),
        Err(e) => bad(e),
    }
}

pub async fn props_set(
    state: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<serde_json::Value>,
    req: HttpRequest,
) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    let d = match server_dir(&state, &path.into_inner()) {
        Ok(d) => d,
        Err(e) => return bad(e),
    };
    let body = body.into_inner();
    match web::block(move || write_props(&d, &body)).await {
        Ok(Ok(v)) => HttpResponse::Ok().json(v),
        Ok(Err(e)) => bad(e),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Request failed"})),
    }
}

// ---------------------------------------------------------------- backup labels

fn label_ok(l: &str) -> bool {
    let n = l.chars().count();
    (1..=60).contains(&n) && l.chars().all(|c| c.is_alphanumeric() || c == '_' || " .:()-→+".contains(c))
}

fn backup_name_ok(n: &str) -> bool {
    let Some(stem) = n.strip_suffix(".zip") else { return false };
    !stem.is_empty() && stem.chars().count() <= 120 && stem.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.' || c == '-')
}

fn labels_all() -> serde_json::Map<String, serde_json::Value> {
    std::fs::read_to_string(LABELS_FILE)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

pub fn set_label(sid: &str, name: &str, label: &str) -> bool {
    if !backup_name_ok(name) || !label_ok(label) {
        return false;
    }
    let _g = LABELS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = labels_all();
    let entry = all.entry(sid.to_string()).or_insert_with(|| json!({}));
    if !entry.is_object() {
        *entry = json!({});
    }
    let m = entry.as_object_mut().unwrap();
    m.insert(name.to_string(), json!(label));
    if m.len() > 200 {
        let mut keys: Vec<String> = m.keys().cloned().collect();
        keys.sort();
        for k in keys.iter().take(m.len() - 200) {
            m.remove(k);
        }
    }
    let tmp = format!("{}.tmp", LABELS_FILE);
    std::fs::write(&tmp, serde_json::to_string(&all).unwrap_or_default()).is_ok() && std::fs::rename(&tmp, LABELS_FILE).is_ok()
}

pub async fn labels_get(path: web::Path<String>, req: HttpRequest) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    let sid = path.into_inner();
    let _g = LABELS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let l = labels_all().get(&sid).cloned().unwrap_or(json!({}));
    HttpResponse::Ok().insert_header(("Cache-Control", "no-store")).json(json!({"labels": l}))
}

pub async fn labels_set(path: web::Path<String>, body: web::Json<serde_json::Value>, req: HttpRequest) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let label = body.get("label").and_then(|v| v.as_str()).unwrap_or("");
    if set_label(&path.into_inner(), name, label) {
        HttpResponse::Ok().json(json!({"ok": true}))
    } else {
        bad("Invalid name or label")
    }
}

// ---------------------------------------------------------------- CurseForge key test

pub async fn test_cf_key(state: web::Data<AppState>, req: HttpRequest) -> impl Responder {
    if let Some(r) = admin_only(&req) {
        return r;
    }
    let key = state.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).trim().to_string();
    if key.is_empty() {
        return HttpResponse::Ok().json(json!({"ok": false, "message": "No key saved"}));
    }
    let res = web::block(move || {
        ureq::get("https://api.curseforge.com/v1/games/432")
            .set("x-api-key", &key)
            .set("Accept", "application/json")
            .set("User-Agent", "minepanel")
            .timeout(std::time::Duration::from_secs(15))
            .call()
            .map(|r| serde_json::from_str::<serde_json::Value>(&r.into_string().unwrap_or_default()).unwrap_or(json!({})))
    })
    .await;
    let out = match res {
        Ok(Ok(d)) => {
            let name = d.pointer("/data/name").and_then(|v| v.as_str()).unwrap_or("Minecraft").to_string();
            json!({"ok": true, "message": format!("Works · connected to CurseForge ({})", name)})
        }
        Ok(Err(ureq::Error::Status(code, _))) => json!({"ok": false, "message": match code {
            401 | 403 => "CurseForge rejected this key".to_string(),
            c => format!("CurseForge answered HTTP {}", c),
        }}),
        Ok(Err(e)) => json!({"ok": false, "message": format!("Couldn't reach CurseForge: {}", e)}),
        Err(_) => json!({"ok": false, "message": "Request failed"}),
    };
    HttpResponse::Ok().json(out)
}

// ---------------------------------------------------------------- background upkeep

/// Server packs ship start.sh and friends without the executable bit; the
/// panel's "./start.sh" then fails. Checks each server folder and one level
/// below it every 5 s.
fn make_scripts_executable() {
    use std::os::unix::fs::PermissionsExt;
    let skip = ["world", "mods", "libraries", "config", "logs", "backups", "crash-reports"];
    let Ok(rd) = std::fs::read_dir("./servers") else { return };
    for s in rd.flatten() {
        let name = s.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || !s.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let mut dirs = vec![s.path()];
        if let Ok(sub) = std::fs::read_dir(s.path()) {
            for e in sub.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !skip.contains(&n.as_str()) {
                    dirs.push(e.path());
                }
            }
        }
        for dir in dirs {
            let Ok(files) = std::fs::read_dir(&dir) else { continue };
            for f in files.flatten() {
                if !f.file_name().to_string_lossy().ends_with(".sh") {
                    continue;
                }
                let Ok(m) = std::fs::symlink_metadata(f.path()) else { continue };
                if !m.is_file() {
                    continue;
                }
                let mode = m.permissions().mode();
                if mode & 0o100 == 0 && std::fs::set_permissions(f.path(), std::fs::Permissions::from_mode(mode | 0o110)).is_ok() {
                    println!("[upkeep] made executable: {}", f.path().display());
                }
            }
        }
    }
}

/// Java processes of this account running inside a server folder: (pid, server id, folder deleted)
fn java_processes() -> Vec<(i32, String, bool)> {
    let me = unsafe { libc::getuid() };
    let Ok(base) = std::fs::canonicalize("./servers") else { return vec![] };
    let mut out = vec![];
    let Ok(rd) = std::fs::read_dir("/proc") else { return out };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Ok(pid) = name.parse::<i32>() else { continue };
        use std::os::unix::fs::MetadataExt;
        if std::fs::metadata(e.path()).map(|m| m.uid()).ok() != Some(me) {
            continue;
        }
        if std::fs::read_to_string(e.path().join("comm")).map(|c| c.trim() != "java").unwrap_or(true) {
            continue;
        }
        let Ok(cwd) = std::fs::read_link(e.path().join("cwd")) else { continue };
        let cwd = cwd.to_string_lossy().to_string();
        let deleted = cwd.ends_with(" (deleted)");
        let path = PathBuf::from(cwd.trim_end_matches(" (deleted)"));
        let Ok(rel) = path.strip_prefix(&base) else { continue };
        let Some(sid) = rel.components().next().map(|c| c.as_os_str().to_string_lossy().to_string()) else { continue };
        out.push((pid, sid, deleted));
    }
    out
}

fn listening_ports() -> std::collections::HashSet<u16> {
    let mut ports = std::collections::HashSet::new();
    for f in ["/proc/net/tcp", "/proc/net/tcp6"] {
        if let Ok(t) = std::fs::read_to_string(f) {
            for line in t.lines().skip(1) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() > 3 && parts[3] == "0A" {
                    if let Some(p) = parts[1].rsplit(':').next().and_then(|h| u16::from_str_radix(h, 16).ok()) {
                        ports.insert(p);
                    }
                }
            }
        }
    }
    ports
}

/// A new server is created on 25565; if another server already uses that
/// port, move the new one to the next free port. Existing servers are never changed.
fn fix_new_server_ports(state: &AppState) {
    let servers: Vec<(String, String)> = state
        .servers
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .map(|s| (s.id.clone(), if s.server_port.is_empty() { "25565".into() } else { s.server_port.clone() }))
        .collect();
    let ids: Vec<String> = servers.iter().map(|(i, _)| i.clone()).collect();
    let known: Option<Vec<String>> = std::fs::read_to_string(KNOWN_FILE).ok().and_then(|t| serde_json::from_str(&t).ok());
    let Some(mut known) = known else {
        // first run: remember what exists, change nothing
        let _ = std::fs::write(KNOWN_FILE, serde_json::to_string(&ids).unwrap_or_default());
        return;
    };
    let before = known.clone();
    for (sid, port) in &servers {
        if known.contains(sid) {
            continue;
        }
        let others: std::collections::HashSet<String> = servers.iter().filter(|(i, _)| i != sid).map(|(_, p)| p.clone()).collect();
        if others.contains(port) {
            let mut used: std::collections::HashSet<u16> = others.iter().filter_map(|p| p.parse().ok()).collect();
            used.extend(listening_ports());
            let mut n: u16 = 25566;
            while used.contains(&n) || n == 8081 || n == 8090 {
                n += 1;
            }
            let path = format!("/servers/{}", url_encode_segment(sid));
            let res = internal::call("GET", &path, None, 30).and_then(|full| {
                let keys = [
                    "name", "log_location", "autostart_delay", "server_ip", "memory", "shutdown_timeout", "remove_old_logs",
                    "auto_start", "crash_detection", "auto_update", "directory", "java_override", "execution_command", "stop_command",
                ];
                let mut body = serde_json::Map::new();
                for k in keys {
                    if let Some(v) = full.get(k) {
                        body.insert(k.to_string(), v.clone());
                    }
                }
                body.insert("server_port".into(), json!(n.to_string()));
                internal::call("POST", &format!("{}/config", path), Some(serde_json::Value::Object(body)), 30)
            });
            match res {
                Ok(_) => {
                    println!("[ports] new server {} was on {} like another server; moved it to {}", sid, port, n);
                    modpack_schedule::add_history(sid, "ok", &format!("Port set to {} ({} was taken by another server)", n, port));
                }
                Err(e) => eprintln!("[ports] {}: {}", sid, e),
            }
        }
        known.push(sid.clone());
    }
    known.retain(|i| ids.contains(i));
    if known != before {
        let _ = std::fs::write(KNOWN_FILE, serde_json::to_string(&known).unwrap_or_default());
    }
}

/// The panel applies log limits only when they are saved; re-apply them each hour.
fn reapply_log_limits(state: &AppState) {
    let list: Vec<(String, PathBuf, u32, i32)> = state
        .servers
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .map(|s| (s.id.clone(), s.directory.join("logs"), s.max_logs.unwrap_or(10), s.remove_old_logs))
        .collect();
    for (id, dir, max, days) in list {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let files: Vec<std::fs::Metadata> = rd
            .flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                n != "latest.log" && n != "server.log" && e.file_type().map(|t| t.is_file()).unwrap_or(false)
            })
            .filter_map(|e| e.metadata().ok())
            .collect();
        let cut = chrono::Utc::now().timestamp() - days as i64 * 86400;
        let needed = (max > 0 && files.len() > max as usize) || (days > 0 && files.iter().any(|m| mtime_secs(m) < cut));
        if needed {
            let body = json!({"max_logs": max, "remove_old_logs": days});
            match internal::call("POST", &format!("/servers/{}/logs/config", url_encode_segment(&id)), Some(body), 60) {
                Ok(_) => println!("[logs] {}: re-applied limits (max {}, older than {} days)", id, max, days),
                Err(e) => eprintln!("[logs] {}: {}", id, e),
            }
        }
    }
}

pub fn spawn_background(state: web::Data<AppState>) {
    // start scripts: every 5 s
    std::thread::spawn(|| loop {
        make_scripts_executable();
        std::thread::sleep(std::time::Duration::from_secs(5));
    });

    // leftover Java: every 30 s. If the panel says a server is stopped (or it
    // is gone, its folder was replaced, or it is stuck stopping) but its Java
    // still runs, ask it to stop (it saves), and force it after a minute.
    let st = state.clone();
    std::thread::spawn(move || {
        let mut seen: HashMap<i32, (String, std::time::Instant)> = HashMap::new();
        let mut termed: HashMap<i32, std::time::Instant> = HashMap::new();
        std::thread::sleep(std::time::Duration::from_secs(90));
        loop {
            let procs = java_processes();
            let status: HashMap<String, ServerStatus> = st
                .servers
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .values()
                .map(|s| (s.id.clone(), s.status))
                .collect();
            let now = std::time::Instant::now();
            let alive: std::collections::HashSet<i32> = procs.iter().map(|p| p.0).collect();
            for (pid, sid, deleted) in procs {
                let reason = if deleted {
                    Some(("deleted-folder", 60))
                } else {
                    match status.get(&sid) {
                        None => Some(("gone", 60)),
                        Some(ServerStatus::Stopped) => Some(("Stopped", 60)),
                        Some(ServerStatus::Stopping) => Some(("Stopping", 180)),
                        _ => None,
                    }
                };
                let Some((why, grace)) = reason else {
                    seen.remove(&pid);
                    continue;
                };
                let first = seen.entry(pid).or_insert_with(|| (why.to_string(), now)).1;
                if now.duration_since(first).as_secs() < grace {
                    continue;
                }
                match termed.get(&pid) {
                    None => {
                        unsafe { libc::kill(pid, libc::SIGTERM) };
                        termed.insert(pid, now);
                        println!("[cleanup] {} Java (pid {}) still running while the panel says {}; asked it to stop", sid, pid, why);
                    }
                    Some(t) if now.duration_since(*t).as_secs() > 60 => {
                        unsafe { libc::kill(pid, libc::SIGKILL) };
                        println!("[cleanup] {} Java (pid {}) ignored the stop request; force-stopped it", sid, pid);
                    }
                    _ => {}
                }
            }
            seen.retain(|p, _| alive.contains(p));
            termed.retain(|p, _| alive.contains(p));
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    });

    // ports of new servers: every 20 s; log limits: every hour
    let st = state.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(60));
        let mut last_logs = std::time::Instant::now() - std::time::Duration::from_secs(3600 - 60);
        loop {
            fix_new_server_ports(&st);
            if last_logs.elapsed().as_secs() >= 3600 {
                reapply_log_limits(&st);
                last_logs = std::time::Instant::now();
            }
            std::thread::sleep(std::time::Duration::from_secs(20));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_lines() {
        assert_eq!(join_line("[11:29:46] [Server thread/INFO]: Steve joined the game"), Some(("Steve".into(), true)));
        assert_eq!(join_line("[08Dec2026 11:29:46.123] [Server thread/INFO] [minecraft/MinecraftServer]: Alex_1 left the game"), Some(("Alex_1".into(), false)));
        assert_eq!(join_line("[11:29:46] [Server thread/INFO]: [Not Secure] Bob joined the game"), Some(("Bob".into(), true)));
        assert_eq!(join_line("[11:29:46] [Server thread/INFO]: <Steve> I joined the game"), None);
        assert_eq!(line_time("[08Dec2026 11:29:46] x"), "11:29");
        assert_eq!(line_time("[9:05:01] x"), "9:05");
    }

    #[test]
    fn props_escape_round_trip() {
        let s = "Hello §a world \\ ünï";
        assert_eq!(prop_unescape(&prop_escape(s)), s);
        assert_eq!(prop_escape("a\nb"), "a b");
    }

    #[test]
    fn labels() {
        assert!(label_ok("Before update to v1.5 → v1.6"));
        assert!(!label_ok("<script>"));
        assert!(backup_name_ok("backup_20261211_120000.zip"));
        assert!(!backup_name_ok("../x.zip"));
    }

    #[test]
    fn memory_and_props_files() {
        let d = std::env::temp_dir().join(format!("msm-props-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        std::fs::write(d.join("variables.txt"), "MODLOADER=Forge\nJAVA_ARGS=\"-Xms4G -Xmx10G -XX:+UseG1GC\"\n").unwrap();
        std::fs::write(d.join("server.properties"), "#c\nmax-players=10\nmotd=Hi\npvp=true\n").unwrap();
        let r = read_props(&d);
        assert_eq!(r["pack_memory_gb"], json!(10.0));
        assert_eq!(r["props"]["max-players"], json!("10"));
        let body = json!({"props": {"max-players": 20, "white-list": true, "difficulty": "hard"}, "memory_gb": 2});
        let r = write_props(&d, &body).unwrap();
        assert_eq!(r["props"]["max-players"], json!("20"));
        assert_eq!(r["props"]["white-list"], json!("true"));
        let vt = std::fs::read_to_string(d.join("variables.txt")).unwrap();
        assert!(vt.contains("JAVA_ARGS=\"-Xms1G -Xmx2G -XX:+UseG1GC\""), "{}", vt);
        assert!(write_props(&d, &json!({"props": {"max-players": 5000}})).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn files_stay_inside() {
        let d = std::env::temp_dir().join(format!("msm-files-{}", std::process::id()));
        let _ = std::fs::create_dir_all(d.join("sub"));
        std::fs::write(d.join("sub/a.txt"), "hello").unwrap();
        let base = std::fs::canonicalize(&d).unwrap();
        let l = list_dir(&base, "").unwrap();
        assert_eq!(l["files"][0]["name"], json!("sub"));
        assert!(list_dir(&base, "../..").is_err());
        let z = zip_selection(&base, &["sub".into()]).unwrap();
        assert!(z.len() > 20);
        rename_in(&base, "sub/a.txt", "b.txt").unwrap();
        assert!(base.join("sub/b.txt").exists());
        assert!(rename_in(&base, "sub/b.txt", "../x").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
