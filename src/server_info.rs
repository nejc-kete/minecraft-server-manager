//! Server page and server list information that used to come from the Python
//! helper (step 2 of moving it into the panel):
//!
//! * GET /servers-overview - per server: memory limit, last online, loader and
//!   Minecraft version, max players, last backup.
//! * GET /servers-cpu      - per server CPU use in percent of the whole machine,
//!   sampled every 3 s while someone is looking (stops 90 s after the last request).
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

/// (children by parent pid, utime+stime ticks by pid) for every visible process
fn proc_table() -> (HashMap<i32, Vec<i32>>, HashMap<i32, u64>) {
    let mut kids: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut ticks: HashMap<i32, u64> = HashMap::new();
    let Ok(rd) = std::fs::read_dir("/proc") else { return (kids, ticks) };
    for e in rd.flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<i32>().ok()) else { continue };
        let Ok(s) = std::fs::read_to_string(format!("/proc/{}/stat", pid)) else { continue };
        // fields after "(comm)": state ppid pgrp ... utime(14) stime(15)
        let Some(close) = s.rfind(')') else { continue };
        let rest: Vec<&str> = s[close + 2..].split_whitespace().collect();
        if rest.len() < 13 {
            continue;
        }
        let ppid: i32 = rest[1].parse().unwrap_or(0);
        let ut: u64 = rest[11].parse().unwrap_or(0);
        let st: u64 = rest[12].parse().unwrap_or(0);
        kids.entry(ppid).or_default().push(pid);
        ticks.insert(pid, ut + st);
    }
    (kids, ticks)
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
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            if chrono::Utc::now().timestamp() - CPU_WANTED.load(Ordering::Relaxed) > 90 {
                prev.clear();
                prev_t = None;
                if let Ok(mut c) = CPU_NOW.lock() {
                    *c = None;
                }
                continue;
            }
            let roots: Vec<(String, i32)> = {
                let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
                servers.values().filter_map(|s| root_pid(s).map(|p| (s.id.clone(), p))).collect()
            };
            let (kids, ticks) = match tokio::task::spawn_blocking(proc_table).await {
                Ok(t) => t,
                Err(_) => continue,
            };
            let now = std::time::Instant::now();
            let mut cur: HashMap<String, (i32, u64)> = HashMap::new();
            for (id, root) in roots {
                if !ticks.contains_key(&root) {
                    continue;
                }
                let (mut tot, mut todo) = (0u64, vec![root]);
                while let Some(q) = todo.pop() {
                    tot += ticks.get(&q).copied().unwrap_or(0);
                    if let Some(k) = kids.get(&q) {
                        todo.extend(k);
                    }
                }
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
            if let Ok(mut c) = CPU_NOW.lock() {
                *c = Some(out);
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
    fn proc_table_sees_this_process() {
        let (_, ticks) = proc_table();
        assert!(ticks.contains_key(&(std::process::id() as i32)));
    }
}
