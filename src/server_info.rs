//! Server page and server list information that used to come from the Python
//! helper (step 2 of moving it into the panel):
//!
//! * GET /servers-overview - per server: memory limit, last online, loader and
//!   Minecraft version, max players, last backup.
//! * GET /servers-cpu      - per server CPU use in percent of the whole machine,
//!   sampled every second while someone is looking (stops 90 s after the last request).
//! * GET /servers/{id}/history - the last 24 hours of CPU, memory and players,
//!   recorded every second for each running server, whether anyone looks or not.
//!
//! Both answer any signed-in user (viewers included): they show nothing secret.

use super::*;
use std::path::Path;
use std::sync::atomic::AtomicI64;

// ---------------------------------------------------------------------------
// Overview
// ---------------------------------------------------------------------------

/// value of KEY=... in variables.txt (quotes stripped, at most 40 characters)
fn var_value(txt: &str, key: &str) -> Option<String> {
    let line = txt.lines().find(|l| l.starts_with(&format!("{}=", key)))?;
    let v = line[key.len() + 1..].trim().trim_matches(|c| c == '"' || c == '\'').trim();
    if v.is_empty() || v.len() > 40 {
        None
    } else {
        Some(v.to_string())
    }
}

fn xmx_gb_from(txt: &str) -> Option<f64> {
    let line = txt.lines().find(|l| l.starts_with("JAVA_ARGS=\""))?;
    line["JAVA_ARGS=".len()..].split_whitespace().find_map(|t| {
        let v = t.trim_matches('"').strip_prefix("-Xmx")?;
        let cut = v.find(|c: char| !c.is_ascii_digit()).unwrap_or(v.len());
        let n: f64 = v[..cut].parse().ok()?;
        match &v[cut..] {
            "G" | "g" => Some(n),
            "M" | "m" => Some((n / 1024.0 * 10.0).round() / 10.0),
            _ => None,
        }
    })
}

fn mtime_secs(p: &Path) -> Option<i64> {
    let m = std::fs::metadata(p).ok()?.modified().ok()?;
    Some(m.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64)
}

fn overview_of(dir: &Path) -> serde_json::Value {
    let mut item = json!({
        "memory_gb": null, "last_online": null, "loader": null, "mc_version": null,
        "max_players": null, "last_backup": null,
    });
    if let Ok(vt) = std::fs::read_to_string(dir.join("variables.txt")) {
        item["loader"] = json!(var_value(&vt, "MODLOADER"));
        item["mc_version"] = json!(var_value(&vt, "MINECRAFT_VERSION"));
        if let Some(gb) = xmx_gb_from(&vt) {
            // whole numbers as integers, like the helper did ("10" not "10.0")
            item["memory_gb"] = if gb.fract() == 0.0 { json!(gb as i64) } else { json!(gb) };
        }
    }
    item["last_online"] = json!(mtime_secs(&dir.join("logs").join("latest.log")));
    if let Ok(raw) = std::fs::read(dir.join("server.properties")) {
        let txt = String::from_utf8_lossy(&raw);
        if let Some(n) = txt
            .lines()
            .find_map(|l| l.strip_prefix("max-players="))
            .and_then(|v| v.trim().parse::<u32>().ok())
            .filter(|n| *n < 100_000)
        {
            item["max_players"] = json!(n);
        }
    }
    if let Ok(rd) = std::fs::read_dir(dir.join("backups")) {
        item["last_backup"] = json!(rd
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".zip"))
            .filter_map(|e| mtime_secs(&e.path()))
            .max());
    }
    item
}

pub async fn servers_overview(state: web::Data<AppState>) -> impl Responder {
    let dirs: Vec<(String, std::path::PathBuf)> = {
        let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
        servers.values().map(|s| (s.id.clone(), s.directory.clone())).collect()
    };
    let out = web::block(move || {
        let mut m = serde_json::Map::new();
        for (id, dir) in dirs {
            m.insert(id, overview_of(&dir));
        }
        serde_json::Value::Object(m)
    })
    .await
    .unwrap_or_else(|_| json!({}));
    HttpResponse::Ok().json(out)
}

// ---------------------------------------------------------------------------
// CPU
// ---------------------------------------------------------------------------

static CPU_WANTED: AtomicI64 = AtomicI64::new(0);
static CPU_NOW: Mutex<Option<HashMap<String, f64>>> = Mutex::new(None);

fn cores() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

fn clk_tck() -> f64 {
    let t = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if t > 0 { t as f64 } else { 100.0 }
}

/// (children by parent pid, utime+stime ticks by pid, resident pages by pid)
/// for every visible process
fn proc_table() -> (HashMap<i32, Vec<i32>>, HashMap<i32, u64>, HashMap<i32, u64>) {
    let mut kids: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut ticks: HashMap<i32, u64> = HashMap::new();
    let mut rss: HashMap<i32, u64> = HashMap::new();
    let Ok(rd) = std::fs::read_dir("/proc") else { return (kids, ticks, rss) };
    for e in rd.flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<i32>().ok()) else { continue };
        let Ok(s) = std::fs::read_to_string(format!("/proc/{}/stat", pid)) else { continue };
        // fields after "(comm)": state ppid pgrp ... utime(14) stime(15)
        let Some(close) = s.rfind(')') else { continue };
        let rest: Vec<&str> = s[close + 2..].split_whitespace().collect();
        if rest.len() < 22 {
            continue;
        }
        let ppid: i32 = rest[1].parse().unwrap_or(0);
        let ut: u64 = rest[11].parse().unwrap_or(0);
        let st: u64 = rest[12].parse().unwrap_or(0);
        kids.entry(ppid).or_default().push(pid);
        ticks.insert(pid, ut + st);
        rss.insert(pid, rest[21].parse().unwrap_or(0)); // rss, field 24
    }
    (kids, ticks, rss)
}

// ---------------------------------------------------------------------------
// History: CPU, memory and players over the last 24 hours
// ---------------------------------------------------------------------------

const HISTORY_EVERY_SECS: i64 = 1;
const HISTORY_KEEP_SECS: i64 = 24 * 3600;

/// One reading: 16 bytes, so a day of readings is about 1.4 MB per server.
#[derive(Clone, Copy)]
struct Sample {
    t: u32,
    cpu: f32,
    mem_mb: f32,
    players: u16,
}

static HISTORY: Mutex<Option<HashMap<String, std::collections::VecDeque<Sample>>>> = Mutex::new(None);

fn record(samples: Vec<(String, Sample)>, keep: &[String]) {
    let Ok(mut h) = HISTORY.lock() else { return };
    let map = h.get_or_insert_with(HashMap::new);
    map.retain(|id, _| keep.contains(id)); // deleted servers
    for (id, smp) in samples {
        let q = map.entry(id).or_default();
        q.push_back(smp);
        while q.front().is_some_and(|f| (smp.t - f.t) as i64 > HISTORY_KEEP_SECS) {
            q.pop_front();
        }
    }
}

/// Memory limit of a server in MB: -Xmx in variables.txt, else its memory setting.
fn limit_mb(s: &ServerConfig) -> Option<f64> {
    if let Some(gb) = std::fs::read_to_string(s.directory.join("variables.txt")).ok().as_deref().and_then(xmx_gb_from) {
        return Some(gb * 1024.0);
    }
    let m = s.memory.trim().to_uppercase();
    let (num, unit) = m.split_at(m.trim_end_matches(char::is_alphabetic).len());
    let n: f64 = num.parse().ok()?;
    match unit {
        "G" | "GB" => Some(n * 1024.0),
        "M" | "MB" => Some(n),
        _ => None,
    }
}

#[derive(Deserialize)]
pub struct HistoryQuery {
    since: Option<i64>,
    max: Option<usize>,
}

/// Condense readings to at most `max` points: average CPU and memory, the
/// highest player count and CPU peak of each group. Each point is
/// [t, cpu %, memory MB, players, cpu peak %].
fn condense(samples: &[Sample], max: usize) -> Vec<serde_json::Value> {
    let per = samples.len().div_ceil(max.max(1)).max(1);
    samples
        .chunks(per)
        .map(|g| {
            let n = g.len() as f32;
            let cpu = g.iter().map(|s| s.cpu).sum::<f32>() / n;
            let mem = g.iter().map(|s| s.mem_mb).sum::<f32>() / n;
            let players = g.iter().map(|s| s.players).max().unwrap_or(0);
            let peak = g.iter().map(|s| s.cpu).fold(0.0f32, f32::max);
            json!([g[0].t, (cpu * 10.0).round() / 10.0, mem.round(), players, (peak * 10.0).round() / 10.0])
        })
        .collect()
}

/// GET /servers/{id}/history?since=<unix seconds>&max=<points>
/// {"interval":1,"limit_mb":..,"max_players":..,"samples":[[t,cpu,mem MB,players,peak],...]}
/// Without `max` at most 5000 points are sent; the page asks for about one
/// point per pixel, then only for the new readings.
pub async fn server_history(state: web::Data<AppState>, path: web::Path<String>, q: web::Query<HistoryQuery>) -> impl Responder {
    let id = path.into_inner();
    let (limit, dir) = {
        let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
        let Some(s) = servers.get(&id) else {
            return HttpResponse::NotFound().json(json!({"error": "Server not found"}));
        };
        (limit_mb(s), s.directory.clone())
    };
    let max_players = std::fs::read_to_string(dir.join("server.properties")).ok().and_then(|t| {
        t.lines().find_map(|l| l.strip_prefix("max-players=").and_then(|v| v.trim().parse::<u32>().ok()))
    });
    let since = q.since.unwrap_or(0);
    let picked: Vec<Sample> = HISTORY
        .lock()
        .ok()
        .and_then(|h| h.as_ref().and_then(|m| m.get(&id).map(|q| q.iter().filter(|s| s.t as i64 > since).copied().collect())))
        .unwrap_or_default();
    let samples = condense(&picked, q.max.unwrap_or(5000).clamp(1, 5000));
    HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(json!({
            "interval": HISTORY_EVERY_SECS,
            "limit_mb": limit,
            "max_players": max_players,
            "samples": samples,
        }))
}

/// The root process of a running server: the pid the panel started, else the
/// server.pid file some start scripts write.
fn root_pid(s: &ServerConfig) -> Option<i32> {
    s.pid.filter(|p| *p > 1).or_else(|| {
        std::fs::read_to_string(s.directory.join("server.pid"))
            .ok()
            .and_then(|t| t.trim().parse::<i32>().ok())
            .filter(|p| crate::pid_runs_in(*p, &s.directory))
    })
}

pub fn spawn_cpu_sampler(state: web::Data<AppState>) {
    tokio::spawn(async move {
        let mut prev: HashMap<String, (i32, u64)> = HashMap::new();
        let mut prev_t: Option<std::time::Instant> = None;
        let mut last_record = 0i64;
        let page_kb = (unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) / 1024) as u64;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            let now_s = chrono::Utc::now().timestamp();
            let wanted = now_s - CPU_WANTED.load(Ordering::Relaxed) <= 90;
            let record_due = now_s - last_record >= HISTORY_EVERY_SECS;
            if !wanted {
                if let Ok(mut c) = CPU_NOW.lock() {
                    *c = None;
                }
            }
            let (roots, dirs, all_ids): (Vec<(String, i32)>, HashMap<String, String>, Vec<String>) = {
                let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
                let roots: Vec<(String, i32)> = servers.values().filter_map(|s| root_pid(s).map(|p| (s.id.clone(), p))).collect();
                let dirs = servers.values().map(|s| (s.id.clone(), s.directory.to_string_lossy().to_string())).collect();
                (roots, dirs, servers.keys().cloned().collect())
            };
            // nothing running, or neither a viewer nor the history needs a reading now
            if roots.is_empty() || (!wanted && !record_due) {
                if roots.is_empty() {
                    prev.clear();
                    prev_t = None;
                }
                continue;
            }
            let (kids, ticks, rss) = match tokio::task::spawn_blocking(proc_table).await {
                Ok(t) => t,
                Err(_) => continue,
            };
            let now = std::time::Instant::now();
            let mut cur: HashMap<String, (i32, u64)> = HashMap::new();
            let mut mem: HashMap<String, f32> = HashMap::new();
            for (id, root) in roots {
                if !ticks.contains_key(&root) {
                    continue;
                }
                let (mut tot, mut pages, mut todo) = (0u64, 0u64, vec![root]);
                while let Some(q) = todo.pop() {
                    tot += ticks.get(&q).copied().unwrap_or(0);
                    pages += rss.get(&q).copied().unwrap_or(0);
                    if let Some(k) = kids.get(&q) {
                        todo.extend(k);
                    }
                }
                mem.insert(id.clone(), (pages * page_kb) as f32 / 1024.0);
                cur.insert(id, (root, tot));
            }
            let mut out: HashMap<String, f64> = HashMap::new();
            if let Some(pt) = prev_t {
                let dt = now.duration_since(pt).as_secs_f64();
                for (id, (root, tot)) in &cur {
                    if let Some((proot, ptot)) = prev.get(id) {
                        if proot == root && dt > 0.0 {
                            let pct = (tot.saturating_sub(*ptot)) as f64 / clk_tck() / dt / cores() as f64 * 100.0;
                            out.insert(id.clone(), (pct.max(0.0) * 10.0).round() / 10.0);
                        }
                    }
                }
            }
            if record_due && !out.is_empty() {
                last_record = now_s;
                let samples: Vec<(String, Sample)> = out
                    .iter()
                    .map(|(id, cpu)| {
                        let players = dirs.get(id).map(|d| crate::count_online_players(d)).unwrap_or(0);
                        let smp = Sample { t: now_s as u32, cpu: *cpu as f32, mem_mb: mem.get(id).copied().unwrap_or(0.0), players: players.clamp(0, u16::MAX as i64) as u16 };
                        (id.clone(), smp)
                    })
                    .collect();
                record(samples, &all_ids);
            }
            if wanted {
                if let Ok(mut c) = CPU_NOW.lock() {
                    *c = Some(out);
                }
            }
            prev = cur;
            prev_t = Some(now);
        }
    });
}

pub async fn servers_cpu() -> impl Responder {
    CPU_WANTED.store(chrono::Utc::now().timestamp(), Ordering::Relaxed);
    let servers = CPU_NOW.lock().ok().and_then(|c| c.clone()).unwrap_or_default();
    HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(json!({ "cores": cores(), "servers": servers }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overview_reads_pack_files() {
        let dir = std::env::temp_dir().join(format!("msm-ov-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("backups")).unwrap();
        std::fs::write(
            dir.join("variables.txt"),
            "MODLOADER=Forge\nMINECRAFT_VERSION=\"1.20.1\"\nJAVA_ARGS=\"-Xmx10G -Xms1G\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("server.properties"), "motd=x\nmax-players=10\n").unwrap();
        std::fs::write(dir.join("backups").join("b.zip"), b"x").unwrap();
        let o = overview_of(&dir);
        assert_eq!(o["loader"], "Forge");
        assert_eq!(o["mc_version"], "1.20.1");
        assert_eq!(o["memory_gb"], 10);
        assert_eq!(o["max_players"], 10);
        assert!(o["last_backup"].as_i64().is_some());
        assert!(o["last_online"].is_null());
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(xmx_gb_from("JAVA_ARGS=\"-Xms1G -Xmx2048M\""), Some(2.0));
    }

    #[test]
    fn history_condenses_to_the_point_limit() {
        let s: Vec<Sample> = (0..10u32).map(|i| Sample { t: 100 + i, cpu: i as f32, mem_mb: 10.0, players: (i % 3) as u16 }).collect();
        let c = condense(&s, 5);
        assert_eq!(c.len(), 5);
        assert_eq!(c[0], json!([100, 0.5, 10.0, 1, 1.0]));
        assert_eq!(c[4], json!([108, 8.5, 10.0, 2, 9.0]));
        assert_eq!(condense(&s, 5000).len(), 10); // fewer than max: every reading
        assert_eq!(condense(&[], 10).len(), 0);
    }

    #[test]
    fn proc_table_sees_this_process() {
        let (_, ticks, rss) = proc_table();
        assert!(ticks.contains_key(&(std::process::id() as i32)));
        assert!(rss.get(&(std::process::id() as i32)).copied().unwrap_or(0) > 0);
    }
}
