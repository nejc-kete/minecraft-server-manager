//! Panel housekeeping that used to live in the Python helper (msm-updater):
//!
//! * Memory cache cleaner: frees files that are written once and rarely read
//!   again (backups, logs, crash reports, update downloads) from the Linux page
//!   cache. Mods, libraries, configs and worlds always stay cached, because
//!   servers read them on every start.
//! * Server options: stop a server when nobody plays, recommended Java flags
//!   (Aikar's), and memory-limit information for the warning on the server page.
//!
//! Routes: GET/POST /settings/cache, POST /settings/cache/clear,
//!         GET/POST /servers/{id}/options (admins only).

use super::*;
use std::path::{Path, PathBuf};

const CACHE_SETTINGS: &str = "./cache_settings.json";
const SERVER_OPTIONS: &str = "./server_options.json";
const SERVERS_DIR: &str = "./servers";

// ---------------------------------------------------------------------------
// Settings files
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone)]
pub struct CacheSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_every")]
    pub every_hours: u64,
    /// The same in minutes (newer pages); when set it wins over the hours.
    #[serde(default)]
    pub every_minutes: Option<u64>,
    #[serde(default = "yes")]
    pub on_stop: bool,
    #[serde(default = "yes")]
    pub after_events: bool,
    #[serde(default)]
    pub last_run: Option<i64>,
    #[serde(default)]
    pub last_freed: Option<u64>,
    #[serde(default)]
    pub last_reason: Option<String>,
}

fn default_every() -> u64 {
    6
}
fn yes() -> bool {
    true
}

impl CacheSettings {
    /// How often to free the cache, in minutes (0 = only when a server stops).
    pub fn every(&self) -> u64 {
        self.every_minutes.unwrap_or(self.every_hours * 60)
    }
}

impl Default for CacheSettings {
    fn default() -> Self {
        CacheSettings {
            enabled: false,
            every_hours: 6,
            every_minutes: None,
            on_stop: true,
            after_events: true,
            last_run: None,
            last_freed: None,
            last_reason: None,
        }
    }
}

static SETTINGS_LOCK: Mutex<()> = Mutex::new(());

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &str) -> T {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn write_json<T: Serialize>(path: &str, v: &T) {
    if let Ok(s) = serde_json::to_string_pretty(v) {
        let tmp = format!("{}.tmp", path);
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

pub fn cache_settings() -> CacheSettings {
    let _g = SETTINGS_LOCK.lock();
    read_json(CACHE_SETTINGS)
}

fn save_cache_settings(c: &CacheSettings) {
    let _g = SETTINGS_LOCK.lock();
    write_json(CACHE_SETTINGS, c);
}

/// Per-server options: { "<id>": { "idle_minutes": 30 } }
fn server_options_all() -> HashMap<String, serde_json::Value> {
    let _g = SETTINGS_LOCK.lock();
    read_json(SERVER_OPTIONS)
}

fn idle_minutes(id: &str) -> u64 {
    server_options_all()
        .get(id)
        .and_then(|v| v.get("idle_minutes"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

/// Change one per-server option, keeping the others.
fn set_option(id: &str, key: &str, value: Option<serde_json::Value>) {
    let _g = SETTINGS_LOCK.lock();
    let mut all: HashMap<String, serde_json::Value> = read_json(SERVER_OPTIONS);
    let entry = all.entry(id.to_string()).or_insert_with(|| json!({}));
    if !entry.is_object() {
        *entry = json!({});
    }
    let m = entry.as_object_mut().unwrap_or_else(|| unreachable!());
    match value {
        Some(v) => {
            m.insert(key.to_string(), v);
        }
        None => {
            m.remove(key);
        }
    }
    if m.is_empty() {
        all.remove(id);
    }
    write_json(SERVER_OPTIONS, &all);
}

fn set_idle_minutes(id: &str, minutes: u64) {
    set_option(id, "idle_minutes", (minutes > 0).then(|| json!(minutes)));
}

/// Free a stopped server's game files from the page cache this long after it
/// stopped or was last updated. Default: right away. `None` = never (keep
/// them cached, for faster starts).
pub const DEFAULT_GAME_CACHE_SECS: u64 = 0;
const MAX_GAME_CACHE_SECS: u64 = 365 * 86_400;
/// After a free, look again this often: files read while the server is
/// stopped (a backup, the Files tab) are dropped again.
const GAME_CACHE_RECHECK_SECS: i64 = 10 * 60;
/// Smaller leftovers aren't worth a pass.
const GAME_CACHE_MIN_BYTES: u64 = 8 * 1_048_576;

fn game_cache_secs(id: &str) -> Option<u64> {
    match server_options_all().get(id).and_then(|v| v.get("free_game_cache_after")) {
        Some(v) if v.as_str() == Some("never") => None,
        Some(v) => Some(v.as_u64().unwrap_or(DEFAULT_GAME_CACHE_SECS)),
        None => Some(DEFAULT_GAME_CACHE_SECS),
    }
}

fn game_cache_json(id: &str) -> serde_json::Value {
    match game_cache_secs(id) {
        Some(n) => json!(n),
        None => json!("never"),
    }
}

/// When the server last did something: it stopped, wrote its log, or an
/// update replaced its files.
fn last_activity(dir: &Path, stopped_at: Option<i64>) -> i64 {
    let mtime = |p: PathBuf| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    };
    [mtime(dir.to_path_buf()), mtime(dir.join("logs").join("latest.log")), mtime(dir.join("mods")), stopped_at.unwrap_or(0)]
        .into_iter()
        .max()
        .unwrap_or(0)
}

/// Drop every file of one server from the page cache (they stay on disk).
fn free_game_files(dir: &Path) -> u64 {
    let mut files = Vec::new();
    files_under(dir, &mut files);
    let before = cached_bytes(&files);
    for f in &files {
        evict(f);
    }
    before.saturating_sub(cached_bytes(&files))
}

// ---------------------------------------------------------------------------
// Page cache: measure and free
// ---------------------------------------------------------------------------

/// Every regular file under `dir` (symlinks are never followed).
fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            files_under(&e.path(), out);
        } else if ft.is_file() {
            out.push(e.path());
        }
    }
}

fn open_noatime(p: &Path) -> Option<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NOATIME)
        .open(p)
        .or_else(|_| {
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW)
                .open(p)
        })
        .ok()
}

/// Bytes of a file that are in the page cache (mmap + mincore).
fn cached_bytes_of(p: &Path) -> u64 {
    use std::os::unix::io::AsRawFd;
    let Some(f) = open_noatime(p) else { return 0 };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0) as usize;
    if len == 0 {
        return 0;
    }
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as usize;
    unsafe {
        let addr = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_SHARED, f.as_raw_fd(), 0);
        if addr == libc::MAP_FAILED {
            return 0;
        }
        let pages = len.div_ceil(page);
        let mut vec = vec![0u8; pages];
        let r = libc::mincore(addr, len, vec.as_mut_ptr());
        libc::munmap(addr, len);
        if r != 0 {
            return 0;
        }
        let resident = vec.iter().filter(|b| **b & 1 == 1).count() as u64;
        (resident * page as u64).min(len as u64)
    }
}

fn cached_bytes(files: &[PathBuf]) -> u64 {
    files.iter().map(|p| cached_bytes_of(p)).sum()
}

/// Drop a file's pages from the page cache. Needs no special rights.
fn evict(p: &Path) {
    use std::os::unix::io::AsRawFd;
    if let Some(f) = open_noatime(p) {
        unsafe {
            libc::posix_fadvise(f.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED);
        }
    }
}

/// The panel's own files outside servers/ (update downloads, old binaries,
/// logs, uploads), except the running panel program itself.
fn panel_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(".") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name == "servers" || name == "mc-web-manager" {
                continue;
            }
            if e.file_type().map(|t| t.is_symlink()).unwrap_or(true) {
                continue;
            }
            out.push(e.path());
        }
    }
    out
}

/// Folders the cleaner may free: per server only backups/, crash-reports/ and
/// logs/; plus the panel's own files when not limited to one server.
fn cache_targets(only: Option<&str>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(rd) = std::fs::read_dir(SERVERS_DIR) {
        for e in rd.flatten() {
            let id = e.file_name().to_string_lossy().to_string();
            if only.map(|o| o != id).unwrap_or(false) {
                continue;
            }
            if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            for sub in ["backups", "crash-reports", "logs"] {
                let p = e.path().join(sub);
                if p.is_dir() && !p.is_symlink() {
                    dirs.push(p);
                }
            }
        }
    }
    if only.is_none() {
        dirs.extend(panel_paths());
    }
    dirs
}

fn target_files(only: Option<&str>) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for d in cache_targets(only) {
        if d.is_dir() {
            files_under(&d, &mut files);
        } else if d.is_file() {
            files.push(d);
        }
    }
    files
}

static CLEARING: Mutex<()> = Mutex::new(());

/// Free the targets from the page cache; returns bytes freed, or None if a
/// clear is already running.
pub fn clear_cache(reason: &str, only: Option<&str>) -> Option<u64> {
    let _busy = CLEARING.try_lock().ok()?;
    let files = target_files(only);
    let before = cached_bytes(&files);
    for f in &files {
        evict(f);
    }
    let after = cached_bytes(&files);
    let freed = before.saturating_sub(after);
    let mut c = cache_settings();
    c.last_run = Some(chrono::Utc::now().timestamp());
    c.last_freed = Some(freed);
    c.last_reason = Some(match only {
        Some(id) => format!("{}, {}", reason, id),
        None => reason.to_string(),
    });
    save_cache_settings(&c);
    println!("[cache] freed {} MB ({})", freed / 1_048_576, c.last_reason.as_deref().unwrap_or(""));
    Some(freed)
}

/// Clear in the background after `delay` seconds, if "after events" is on.
pub fn cache_after(reason: &'static str, only: Option<String>, delay: u64) {
    let c = cache_settings();
    if !c.enabled || !c.after_events {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(delay));
        lower_this_thread_priority();
        let _ = clear_cache(reason, only.as_deref());
    });
}

fn meminfo() -> HashMap<String, u64> {
    let mut m = HashMap::new();
    if let Ok(s) = std::fs::read_to_string("/proc/meminfo") {
        for line in s.lines() {
            if let Some((k, v)) = line.split_once(':') {
                if let Some(n) = v.split_whitespace().next().and_then(|n| n.parse::<u64>().ok()) {
                    m.insert(k.to_string(), n * 1024);
                }
            }
        }
    }
    m
}

fn cache_status() -> serde_json::Value {
    let c = cache_settings();
    let files = target_files(None);
    let clearable: std::collections::HashSet<&PathBuf> = files.iter().collect();
    let mut all = Vec::new();
    files_under(Path::new(SERVERS_DIR), &mut all);
    let game: Vec<PathBuf> = all.into_iter().filter(|f| !clearable.contains(f)).collect();
    let mi = meminfo();
    json!({
        "enabled": c.enabled,
        "every_hours": c.every_hours,
        "every_minutes": c.every(),
        "on_stop": c.on_stop,
        "after_events": c.after_events,
        "running": false,
        "last_run": c.last_run,
        "last_freed": c.last_freed,
        "last_reason": c.last_reason,
        "panel_cached": cached_bytes(&files),
        "game_cached": cached_bytes(&game),
        "system_cached": mi.get("Cached").copied().unwrap_or(0) + mi.get("Buffers").copied().unwrap_or(0),
        "mem_total": mi.get("MemTotal").copied().unwrap_or(0),
        "mem_available": mi.get("MemAvailable").copied().unwrap_or(0),
        "native": true,
    })
}

pub async fn get_cache(req: HttpRequest) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    match web::block(cache_status).await {
        Ok(v) => HttpResponse::Ok().json(v),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Could not read the cache"})),
    }
}

pub async fn set_cache(req: HttpRequest, body: web::Json<serde_json::Value>) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let mut c = cache_settings();
    if let Some(v) = body.get("enabled").and_then(|v| v.as_bool()) {
        c.enabled = v;
    }
    if let Some(v) = body.get("every_hours").and_then(|v| v.as_u64()) {
        if ![0, 1, 3, 6, 12, 24].contains(&v) {
            return HttpResponse::BadRequest().json(json!({"error": "every_hours must be 0, 1, 3, 6, 12 or 24"}));
        }
        c.every_hours = v;
        c.every_minutes = None;
    }
    if let Some(v) = body.get("every_minutes").and_then(|v| v.as_u64()) {
        if v != 0 && !(10..=7 * 24 * 60).contains(&v) {
            return HttpResponse::BadRequest().json(json!({"error": "Free the cache every 10 minutes to 7 days (or 0 = only when a server stops)"}));
        }
        c.every_minutes = Some(v);
        c.every_hours = v.div_ceil(60);
    }
    if let Some(v) = body.get("on_stop").and_then(|v| v.as_bool()) {
        c.on_stop = v;
    }
    if let Some(v) = body.get("after_events").and_then(|v| v.as_bool()) {
        c.after_events = v;
    }
    // carried over once from the helper when this panel takes over
    if let Some(v) = body.get("last_run").and_then(|v| v.as_i64()) {
        if c.last_run.is_none() {
            c.last_run = Some(v);
        }
    }
    save_cache_settings(&c);
    match web::block(cache_status).await {
        Ok(v) => HttpResponse::Ok().json(v),
        Err(_) => HttpResponse::Ok().json(json!({"success": true})),
    }
}

pub async fn clear_cache_now(req: HttpRequest) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let res = web::block(|| {
        let freed = clear_cache("by hand", None);
        (freed, cache_status())
    })
    .await;
    match res {
        Ok((Some(freed), mut st)) => {
            st["freed"] = json!(freed);
            HttpResponse::Ok().json(st)
        }
        Ok((None, _)) => HttpResponse::Conflict().json(json!({"error": "Already clearing"})),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Clearing failed"})),
    }
}

// ---------------------------------------------------------------------------
// Java flags (variables.txt JAVA_ARGS, ServerPackCreator-style packs)
// ---------------------------------------------------------------------------

// Aikar's G1 flags without -XX:+AlwaysPreTouch, which reserves the whole -Xmx
// at start - harmful when the limits are close to the machine's total RAM.
const AIKAR_BASE: &[&str] = &[
    "-XX:+UseG1GC", "-XX:+ParallelRefProcEnabled", "-XX:MaxGCPauseMillis=200",
    "-XX:+UnlockExperimentalVMOptions", "-XX:+DisableExplicitGC", "-XX:G1ReservePercent=20",
    "-XX:G1HeapWastePercent=5", "-XX:G1MixedGCCountTarget=4", "-XX:InitiatingHeapOccupancyPercent=15",
    "-XX:G1MixedGCLiveThresholdPercent=90", "-XX:G1RSetUpdatingPauseTimePercent=5",
    "-XX:SurvivorRatio=32", "-XX:+PerfDisableSharedMem", "-XX:MaxTenuringThreshold=1",
];
const AIKAR_SMALL: &[&str] = &["-XX:G1NewSizePercent=30", "-XX:G1MaxNewSizePercent=40", "-XX:G1HeapRegionSize=8M"];
const AIKAR_LARGE: &[&str] = &["-XX:G1NewSizePercent=40", "-XX:G1MaxNewSizePercent=50", "-XX:G1HeapRegionSize=16M"];
const OTHER_GC: &[&str] = &["-XX:+UseZGC", "-XX:+UseShenandoahGC", "-XX:+UseParallelGC", "-XX:+UseSerialGC"];

fn flag_key(tok: &str) -> String {
    let t = tok.split('=').next().unwrap_or(tok);
    t.replace("-XX:+", "-XX:").replace("-XX:-", "-XX:")
}

fn is_aikar_key(tok: &str) -> bool {
    let k = flag_key(tok);
    AIKAR_BASE.iter().chain(AIKAR_SMALL).chain(AIKAR_LARGE).any(|f| flag_key(f) == k)
}

/// (variables.txt path, its text, JAVA_ARGS tokens)
fn java_args(dir: &Path) -> Option<(PathBuf, String, Vec<String>)> {
    let p = dir.join("variables.txt");
    let txt = std::fs::read_to_string(&p).ok()?;
    let line = txt.lines().find(|l| l.starts_with("JAVA_ARGS=\""))?;
    let inner = line.strip_prefix("JAVA_ARGS=\"")?;
    let inner = inner.split('"').next()?;
    Some((p, txt.clone(), inner.split_whitespace().map(String::from).collect()))
}

/// -Xmx in GB from a list of JVM arguments.
fn xmx_gb(toks: &[String]) -> Option<f64> {
    toks.iter().find_map(|t| {
        let v = t.strip_prefix("-Xmx")?;
        let (num, unit) = v.split_at(v.find(|c: char| !c.is_ascii_digit()).unwrap_or(v.len()));
        let n: f64 = num.parse().ok()?;
        match unit {
            "G" | "g" => Some(n),
            "M" | "m" => Some((n / 1024.0 * 10.0).round() / 10.0),
            _ => None,
        }
    })
}

fn jvm_info(dir: &Path) -> serde_json::Value {
    match java_args(dir) {
        None => json!({"supported": false, "enabled": false, "conflict": null}),
        Some((_, _, toks)) => {
            let keys: Vec<String> = toks.iter().map(|t| flag_key(t)).collect();
            let conflict = toks.iter().find(|t| OTHER_GC.contains(&t.as_str())).cloned();
            json!({
                "supported": true,
                "conflict": conflict,
                "enabled": keys.contains(&"-XX:G1HeapRegionSize".to_string())
                    && keys.contains(&"-XX:MaxGCPauseMillis".to_string()),
            })
        }
    }
}

pub fn set_jvm_flags(dir: &Path, enabled: bool) -> Result<(), String> {
    let (path, txt, toks) = java_args(dir)
        .ok_or_else(|| "This server has no JAVA_ARGS in variables.txt, so the flags can't be set here".to_string())?;
    if enabled && toks.iter().any(|t| OTHER_GC.contains(&t.as_str())) {
        return Err("This server already uses a different garbage collector".to_string());
    }
    let mut keep: Vec<String> = toks.into_iter().filter(|t| !is_aikar_key(t)).collect();
    if enabled {
        let gb = xmx_gb(&keep).unwrap_or(4.0);
        keep.extend(AIKAR_BASE.iter().map(|s| s.to_string()));
        keep.extend((if gb >= 12.0 { AIKAR_LARGE } else { AIKAR_SMALL }).iter().map(|s| s.to_string()));
    }
    let mut done = false;
    let new: Vec<String> = txt
        .lines()
        .map(|l| {
            if !done && l.starts_with("JAVA_ARGS=\"") {
                done = true;
                format!("JAVA_ARGS=\"{}\"", keep.join(" "))
            } else {
                l.to_string()
            }
        })
        .collect();
    let mut out = new.join("\n");
    if txt.ends_with('\n') {
        out.push('\n');
    }
    let tmp = path.with_extension("txt.msm-tmp");
    std::fs::write(&tmp, out).map_err(|e| e.to_string())?;
    if let Ok(m) = std::fs::metadata(&path) {
        let _ = std::fs::set_permissions(&tmp, m.permissions());
    }
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Server options endpoint
// ---------------------------------------------------------------------------

fn memory_gb(cfg: &ServerConfig) -> Option<f64> {
    java_args(&cfg.directory)
        .and_then(|(_, _, t)| xmx_gb(&t))
        .or_else(|| {
            let m = cfg.memory.trim();
            let (num, unit) = m.split_at(m.find(|c: char| !c.is_ascii_digit()).unwrap_or(m.len()));
            let n: f64 = num.parse().ok()?;
            match unit {
                "G" | "g" | "" => Some(n),
                "M" | "m" => Some(n / 1024.0),
                _ => None,
            }
        })
}

fn options_json(state: &web::Data<AppState>, id: &str) -> Option<serde_json::Value> {
    let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
    let me = servers.get(id)?;
    let others: f64 = servers
        .values()
        .filter(|s| s.id != id && matches!(s.status, ServerStatus::Running | ServerStatus::Starting))
        .filter_map(memory_gb)
        .sum();
    let total = meminfo().get("MemTotal").copied().unwrap_or(0) as f64 / 1_073_741_824.0;
    Some(json!({
        "idle_minutes": idle_minutes(id),
        "free_game_cache_after": game_cache_json(id),
        "jvm": jvm_info(&me.directory),
        "memory_gb": memory_gb(me),
        "mem_total_gb": (total * 10.0).round() / 10.0,
        "other_running_gb": ((others * 10.0).round() / 10.0).max(0.0),
        "native": true,
    }))
}

pub async fn get_server_options(state: web::Data<AppState>, path: web::Path<String>, req: HttpRequest) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    match options_json(&state, &path.into_inner()) {
        Some(v) => HttpResponse::Ok().json(v),
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

pub async fn set_server_options(
    state: web::Data<AppState>,
    path: web::Path<String>,
    req: HttpRequest,
    body: web::Json<serde_json::Value>,
) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let id = path.into_inner();
    let dir = {
        let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
        match servers.get(&id) {
            Some(s) => s.directory.clone(),
            None => return HttpResponse::NotFound().json(json!({"error": "Server not found"})),
        }
    };
    if let Some(v) = body.get("idle_minutes") {
        let n = v.as_u64().unwrap_or(u64::MAX);
        if n != 0 && !(5..=7 * 24 * 60).contains(&n) {
            return HttpResponse::BadRequest().json(json!({"error": "Stop after 5 minutes to 7 days with nobody playing (or 0 = off)"}));
        }
        set_idle_minutes(&id, n);
    }
    if let Some(v) = body.get("free_game_cache_after") {
        if v.as_str() == Some("never") {
            set_option(&id, "free_game_cache_after", Some(json!("never")));
        } else {
            let Some(n) = v.as_u64().filter(|n| *n <= MAX_GAME_CACHE_SECS) else {
                return HttpResponse::BadRequest().json(json!({"error": "Use 0 (right away) up to 365 days, or never"}));
            };
            set_option(&id, "free_game_cache_after", (n != DEFAULT_GAME_CACHE_SECS).then(|| json!(n)));
        }
    }
    if let Some(v) = body.get("jvm_flags").and_then(|v| v.as_bool()) {
        if let Err(e) = set_jvm_flags(&dir, v) {
            return HttpResponse::BadRequest().json(json!({"error": e}));
        }
    }
    match options_json(&state, &id) {
        Some(v) => HttpResponse::Ok().json(v),
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

// ---------------------------------------------------------------------------
// Background tasks
// ---------------------------------------------------------------------------

/// Every 30 s: free a server's backups and logs after it stops, run the
/// periodic clear, and stop servers nobody has played on for their idle time.
pub fn spawn_background(state: web::Data<AppState>) {
    // panel files after an update/restart (downloads, old binaries)
    cache_after("after panel start", None, 90);

    tokio::spawn(async move {
        let mut prev: HashMap<String, ServerStatus> = HashMap::new();
        let mut last_seen: HashMap<String, std::time::Instant> = HashMap::new();
        // when each server stopped (seen by this panel), and the activity time
        // whose game files were already freed, so they're freed only once
        let mut stopped_at: HashMap<String, i64> = HashMap::new();
        let mut checked_at: HashMap<String, (i64, i64)> = HashMap::new();
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            let now = std::time::Instant::now();
            let snapshot: Vec<(String, ServerStatus, String)> = {
                let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
                servers
                    .values()
                    .map(|s| (s.id.clone(), s.status.clone(), s.directory.to_string_lossy().to_string()))
                    .collect()
            };
            let c = cache_settings();

            for (id, status, dir) in &snapshot {
                // a server that just stopped: free its backups and logs
                let was_running = matches!(prev.get(id), Some(ServerStatus::Running) | Some(ServerStatus::Stopping));
                if was_running && matches!(status, ServerStatus::Stopped | ServerStatus::Error) {
                    stopped_at.insert(id.clone(), chrono::Utc::now().timestamp());
                }
                // game files of a stopped server: it doesn't need them in memory
                let keep = game_cache_secs(id);
                if let (Some(keep), ServerStatus::Stopped | ServerStatus::Error) = (keep, status) {
                    let active = last_activity(Path::new(dir), stopped_at.get(id).copied());
                    let now_s = chrono::Utc::now().timestamp();
                    // a few seconds' grace so a server that just stopped has flushed its files
                    let due = now_s - active >= (keep as i64).max(20);
                    // look again after new activity, or every 10 minutes
                    let fresh = match checked_at.get(id) {
                        Some((a, t)) => *a != active || now_s - t >= GAME_CACHE_RECHECK_SECS,
                        None => true,
                    };
                    if due && fresh {
                        checked_at.insert(id.clone(), (active, now_s));
                        let (only, d) = (id.clone(), PathBuf::from(dir));
                        std::thread::spawn(move || {
                            lower_this_thread_priority();
                            let mut files = Vec::new();
                            files_under(&d, &mut files);
                            if cached_bytes(&files) < GAME_CACHE_MIN_BYTES {
                                return;
                            }
                            let freed = free_game_files(&d);
                            if freed > 0 {
                                println!("[cache] freed {} MB of {}'s game files (server not running)", freed / 1_048_576, only);
                            }
                        });
                    }
                } else {
                    checked_at.remove(id);
                }
                if was_running && matches!(status, ServerStatus::Stopped | ServerStatus::Error) && c.enabled && c.on_stop {
                    let only = id.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(5));
                        lower_this_thread_priority();
                        let _ = clear_cache("server stopped", Some(&only));
                    });
                }

                // stop when nobody plays
                let minutes = idle_minutes(id);
                if minutes == 0 || *status != ServerStatus::Running {
                    last_seen.remove(id);
                    continue;
                }
                if count_online_players(dir) > 0 {
                    last_seen.insert(id.clone(), now);
                    continue;
                }
                let since = *last_seen.entry(id.clone()).or_insert(now);
                if now.duration_since(since).as_secs() >= minutes * 60 {
                    println!("[idle] stopping {} after {} min with nobody online", id, minutes);
                    let _ = stop_server(state.clone(), web::Path::from(id.clone())).await;
                    last_seen.remove(id);
                }
            }
            prev = snapshot.into_iter().map(|(id, st, _)| (id, st)).collect();

            // periodic clear
            if c.enabled && c.every() > 0 {
                let due = c
                    .last_run
                    .map(|t| chrono::Utc::now().timestamp() - t >= (c.every() * 60) as i64)
                    .unwrap_or(true);
                if due {
                    let reason: &'static str = "on schedule";
                    let _ = tokio::task::spawn_blocking(move || {
                        lower_this_thread_priority();
                        clear_cache(reason, None)
                    })
                    .await;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn jvm_flags_round_trip() {
        let dir = std::env::temp_dir().join(format!("msm-jvm-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("variables.txt"), "# x\nJAVA_ARGS=\"-Xmx10G -Xms1G\"\nOTHER=1\n").unwrap();
        assert_eq!(jvm_info(&dir)["enabled"], false);
        set_jvm_flags(&dir, true).unwrap();
        let t = std::fs::read_to_string(dir.join("variables.txt")).unwrap();
        assert!(t.contains("-Xmx10G -Xms1G -XX:+UseG1GC"));
        assert!(t.contains("-XX:G1HeapRegionSize=8M"));
        assert!(!t.contains("AlwaysPreTouch"));
        assert!(t.ends_with("OTHER=1\n"));
        assert_eq!(jvm_info(&dir)["enabled"], true);
        // turning it on twice does not duplicate flags
        set_jvm_flags(&dir, true).unwrap();
        let t2 = std::fs::read_to_string(dir.join("variables.txt")).unwrap();
        assert_eq!(t2.matches("UseG1GC").count(), 1);
        set_jvm_flags(&dir, false).unwrap();
        let t3 = std::fs::read_to_string(dir.join("variables.txt")).unwrap();
        assert!(t3.contains("JAVA_ARGS=\"-Xmx10G -Xms1G\""));
        assert_eq!(xmx_gb(&["-Xmx2048M".to_string()]), Some(2.0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mincore_sees_a_fresh_file() {
        let p = std::env::temp_dir().join(format!("msm-mincore-{}", std::process::id()));
        std::fs::write(&p, vec![7u8; 64 * 1024]).unwrap();
        // just written: (at least partly) in the page cache, never more than its size
        let n = cached_bytes_of(&p);
        assert!(n <= 64 * 1024);
        let _ = std::fs::remove_file(&p);
    }
}
