use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::collections::HashMap;


pub struct CpuSample {
    pub last_utime_stime: u64,
    pub last_timestamp: u64,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub username: String,
    pub permission_level: String,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct ExportJob {
    pub status: String, // "pending" | "running" | "done" | "error"
    pub file_path: String,
    pub filename: String,
    pub error: Option<String>,
    pub count: usize,
    pub total_files: usize,
    pub total_bytes: u64,
    pub progress_files: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub progress_bytes: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

pub struct AppState {
    pub servers: std::sync::RwLock<HashMap<String, ServerConfig>>,
    pub users: std::sync::Mutex<HashMap<String, User>>,
    pub cf_api_key: std::sync::Mutex<String>,
    pub cpu_cache: std::sync::Mutex<HashMap<String, CpuSample>>,
    pub creation_progress: crate::ProgressMap,
    pub server_output: tokio::sync::RwLock<HashMap<String, std::collections::VecDeque<String>>>,
    pub export_jobs: std::sync::Mutex<HashMap<String, ExportJob>>,
    pub sessions: std::sync::Mutex<HashMap<String, Session>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub permission_level: String,
    #[serde(default)]
    pub display_name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    /// 6-digit authenticator code, needed when the account has 2FA on
    #[serde(default)]
    pub otp: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateServerRequest {
    pub name: String,
    pub permission: String,
    #[serde(default)]
    pub modpack_id: i32,
    pub server_type: Option<String>,
    pub mc_version: Option<String>,
    pub loader_version: Option<String>,
    pub memory: Option<String>,
    pub startup_file: Option<String>,
    pub auto_update: Option<bool>,
    pub accept_eula: Option<bool>,
    pub cf_file_id: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ServerConfig {
    pub id: String,
    pub name: String,
    pub directory: PathBuf,
    pub version: String,
    pub status: ServerStatus,
    pub created_at: String,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub started_timestamp: Option<i64>,
    pub curseforge_id: Option<i32>,
    pub installed_file_id: Option<i32>,
    #[serde(default)]
    pub server_type: String,
    pub auto_update: bool,
    pub pid: Option<i32>,
    #[serde(skip)]
    pub child: Option<tokio::process::Child>,
    pub startup_file: String,
    // Launch Parameters
    pub log_location: String,
    pub java_override: String,
    pub execution_command: String,
    pub stop_command: String,
    pub autostart_delay: i32,
    pub server_ip: String,
    pub server_port: String,
    pub shutdown_timeout: i32,
    pub ignored_crash_codes: String,
    pub remove_old_logs: i32,
    pub auto_start: bool,
    pub crash_detection: bool,
    pub memory: String,
    pub last_backup: Option<String>,
    pub discord_webhook_url: Option<String>,
    pub backup_interval_minutes: Option<u64>,
    pub update_check_interval_minutes: Option<u64>,
    pub backup_retention_count: Option<u32>,
    pub max_logs: Option<u32>,
    /// The jar or run.sh that the generated start.sh launches. Recorded at
    /// creation so a later memory / java_override change can regenerate the
    /// script exactly. `None` means "start.sh was written by hand or by a
    /// modpack - do not touch it".
    #[serde(default)]
    pub launch_target: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum ServerStatus {
    Stopped,
    Starting,
    Running,
    Stopping,
    Error,
}
