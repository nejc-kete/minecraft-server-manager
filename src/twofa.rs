//! Two-factor sign-in (TOTP, RFC 6238) and the password rules.
//!
//! Secrets live in `./totp.json` (mode 0600, keyed by lower-case username):
//! `{ "<user>": { "secret": "<base32>", "enabled": true, "last": <counter> } }`.
//! `last` is the newest accepted 30-second step, so a code can't be used twice.

use super::*;
use hmac::{Hmac, Mac};

const TOTP_FILE: &str = "./totp.json";
static TOTP_LOCK: Mutex<()> = Mutex::new(());

/// Wrong codes per account: after MAX_FAILS within the window, codes for that
/// account are refused until the window has passed. nginx already limits each
/// address; this also stops guessing spread over many addresses.
const MAX_FAILS: u32 = 10;
const FAIL_WINDOW_SECS: i64 = 15 * 60;
static FAILS: Mutex<Option<HashMap<String, (u32, i64)>>> = Mutex::new(None);

fn locked_out(user: &str) -> bool {
    let now = chrono::Utc::now().timestamp();
    let mut g = FAILS.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    m.retain(|_, (_, first)| now - *first < FAIL_WINDOW_SECS);
    m.get(user).map(|(n, _)| *n >= MAX_FAILS).unwrap_or(false)
}

fn note_result(user: &str, ok: bool) {
    let now = chrono::Utc::now().timestamp();
    let mut g = FAILS.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    if ok {
        m.remove(user);
    } else {
        let e = m.entry(user.to_string()).or_insert((0, now));
        e.0 += 1;
        if e.0 == MAX_FAILS {
            eprintln!("[2fa] {} wrong codes for '{}': codes refused for 15 minutes", MAX_FAILS, user);
        }
    }
}

const LOCKED_MSG: &str = "Too many wrong codes. Wait 15 minutes and try again.";

/// Minimum length for every new password (create user, reset, own change).
pub const PW_MIN: usize = 10;

pub fn password_too_short(pw: &str) -> Option<HttpResponse> {
    if pw.chars().count() < PW_MIN {
        Some(HttpResponse::BadRequest().json(json!({
            "error": format!("Passwords need at least {} characters.", PW_MIN)
        })))
    } else {
        None
    }
}

type Db = serde_json::Map<String, serde_json::Value>;

fn load() -> Db {
    std::fs::read_to_string(TOTP_FILE)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn save(db: &Db) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let tmp = format!("{}.tmp", TOTP_FILE);
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)?;
    f.write_all(serde_json::to_string(db).unwrap_or_default().as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&tmp, TOTP_FILE)
}

const B32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

pub fn b32encode(data: &[u8]) -> String {
    let mut out = String::new();
    let mut buf: u64 = 0;
    let mut bits = 0;
    for &b in data {
        buf = (buf << 8) | b as u64;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(B32[((buf >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(B32[((buf << (5 - bits)) & 31) as usize] as char);
    }
    out
}

pub fn b32decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf: u64 = 0;
    let mut bits = 0;
    for c in s.trim_end_matches('=').chars() {
        let v = B32.iter().position(|&x| x as char == c.to_ascii_uppercase())? as u64;
        buf = (buf << 5) | v;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

pub fn code_at(secret: &str, counter: u64) -> Option<String> {
    let key = b32decode(secret)?;
    let mut mac = <Hmac<sha1::Sha1> as Mac>::new_from_slice(&key).ok()?;
    mac.update(&counter.to_be_bytes());
    let h = mac.finalize().into_bytes();
    let o = (h[h.len() - 1] & 15) as usize;
    let n = u32::from_be_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]) & 0x7fff_ffff;
    Some(format!("{:06}", n % 1_000_000))
}

/// True if `code` matches now ±30 s and that step wasn't used before.
fn verify(entry: &mut serde_json::Value, code: &str) -> bool {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let Some(secret) = entry.get("secret").and_then(|v| v.as_str()).map(|s| s.to_string()) else {
        return false;
    };
    let last = entry.get("last").and_then(|v| v.as_u64()).unwrap_or(0);
    let now = (chrono::Utc::now().timestamp() / 30) as u64;
    for c in [now, now.saturating_sub(1), now + 1] {
        let Some(expect) = code_at(&secret, c) else { return false };
        // constant-time compare
        let same = expect.bytes().zip(code.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0;
        if same && c > last {
            entry["last"] = json!(c);
            return true;
        }
    }
    false
}

/// Called by the login handler after the password was accepted.
/// `Err(message)` means: refuse the sign-in and ask for (another) code.
pub fn check_login(username: &str, otp: Option<&str>) -> Result<(), String> {
    let _g = TOTP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut db = load();
    let key = username.to_lowercase();
    let Some(entry) = db.get_mut(&key) else { return Ok(()) };
    if !entry.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) {
        return Ok(());
    }
    let code = otp.unwrap_or("").trim();
    if code.is_empty() {
        return Err("Enter the 6-digit code from your authenticator app".into());
    }
    if locked_out(&key) {
        return Err(LOCKED_MSG.into());
    }
    let ok = verify(entry, code);
    note_result(&key, ok);
    if ok {
        let _ = save(&db);
        Ok(())
    } else {
        Err("That code is wrong or expired. Try the newest one.".into())
    }
}

/// Forget a deleted user's 2FA.
pub fn forget(username: &str) {
    let _g = TOTP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut db = load();
    if db.remove(&username.to_lowercase()).is_some() {
        let _ = save(&db);
    }
}

// ---- handlers: /settings/profile/2fa[/setup|/enable|/disable], /settings/users/{name}/2fa/reset

pub async fn get_2fa(req: HttpRequest) -> impl Responder {
    let Some((username, role)) = current_user(&req) else {
        return HttpResponse::Unauthorized().json(json!({"error": "Sign in first"}));
    };
    let _g = TOTP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let db = load();
    let enabled = db
        .get(&username.to_lowercase())
        .and_then(|e| e.get("enabled"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let list = if role == "admin" {
        let mut v: Vec<String> = db
            .iter()
            .filter(|(_, e)| e.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false))
            .map(|(k, _)| k.clone())
            .collect();
        v.sort();
        json!(v)
    } else {
        serde_json::Value::Null
    };
    HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(json!({"enabled": enabled, "username": username, "users_with_2fa": list}))
}

pub async fn setup_2fa(req: HttpRequest) -> impl Responder {
    let Some((username, _)) = current_user(&req) else {
        return HttpResponse::Unauthorized().json(json!({"error": "Sign in first"}));
    };
    let _g = TOTP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut db = load();
    let key = username.to_lowercase();
    if db.get(&key).and_then(|e| e.get("enabled")).and_then(|v| v.as_bool()).unwrap_or(false) {
        return HttpResponse::Conflict().json(json!({"error": "Two-factor login is already on"}));
    }
    let mut raw = [0u8; 20];
    if getrandom::getrandom(&mut raw).is_err() {
        return HttpResponse::InternalServerError().json(json!({"error": "No randomness available"}));
    }
    let secret = b32encode(&raw);
    db.insert(key, json!({"secret": secret, "enabled": false, "last": 0}));
    if let Err(e) = save(&db) {
        return HttpResponse::InternalServerError().json(json!({"error": safe_error(e)}));
    }
    let label = url_encode_segment(&format!("Minepanel:{}", username));
    HttpResponse::Ok().insert_header(("Cache-Control", "no-store")).json(json!({
        "secret": secret,
        "uri": format!("otpauth://totp/{}?secret={}&issuer=Minepanel&algorithm=SHA1&digits=6&period=30", label, secret),
    }))
}

pub async fn enable_2fa(req: HttpRequest, body: web::Json<serde_json::Value>) -> impl Responder {
    let Some((username, _)) = current_user(&req) else {
        return HttpResponse::Unauthorized().json(json!({"error": "Sign in first"}));
    };
    let code = body.get("code").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let _g = TOTP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut db = load();
    let key = username.to_lowercase();
    let Some(entry) = db.get_mut(&key) else {
        return HttpResponse::Conflict().json(json!({"error": "Start the setup first"}));
    };
    if entry.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) || entry.get("secret").is_none() {
        return HttpResponse::Conflict().json(json!({"error": "Start the setup first"}));
    }
    if !verify(entry, &code) {
        return HttpResponse::BadRequest().json(json!({"error": "That code is wrong. Check the time on your phone and try the newest code."}));
    }
    entry["enabled"] = json!(true);
    if let Err(e) = save(&db) {
        return HttpResponse::InternalServerError().json(json!({"error": safe_error(e)}));
    }
    HttpResponse::Ok().json(json!({"enabled": true}))
}

pub async fn disable_2fa(req: HttpRequest, body: web::Json<serde_json::Value>) -> impl Responder {
    let Some((username, _)) = current_user(&req) else {
        return HttpResponse::Unauthorized().json(json!({"error": "Sign in first"}));
    };
    let code = body.get("code").and_then(|v| v.as_str()).unwrap_or("").to_string();
    // the password as well as a code: a stolen session alone can't turn 2FA off
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let stored = req
        .app_data::<web::Data<AppState>>()
        .and_then(|st| st.users.lock().unwrap_or_else(|e| e.into_inner()).get(&username).map(|u| u.password_hash.clone()));
    let Some(stored) = stored else {
        return HttpResponse::NotFound().json(json!({"error": "User not found"}));
    };
    let ok = web::block(move || verify_password(&password, &stored)).await.unwrap_or(false);
    if !ok {
        return HttpResponse::BadRequest().json(json!({"error": "Your password is wrong"}));
    }
    let _g = TOTP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut db = load();
    let key = username.to_lowercase();
    let Some(entry) = db.get_mut(&key) else {
        return HttpResponse::Ok().json(json!({"enabled": false}));
    };
    if !entry.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) {
        return HttpResponse::Ok().json(json!({"enabled": false}));
    }
    if locked_out(&key) {
        return HttpResponse::TooManyRequests().json(json!({"error": LOCKED_MSG}));
    }
    let ok = verify(entry, &code);
    note_result(&key, ok);
    if !ok {
        return HttpResponse::BadRequest().json(json!({"error": "That code is wrong. Enter the current code to turn it off."}));
    }
    db.remove(&key);
    if let Err(e) = save(&db) {
        return HttpResponse::InternalServerError().json(json!({"error": safe_error(e)}));
    }
    HttpResponse::Ok().json(json!({"enabled": false}))
}

pub async fn reset_2fa(req: HttpRequest, path: web::Path<String>) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admins only"}));
    }
    forget(&path.into_inner());
    HttpResponse::Ok().json(json!({"ok": true}))
}

/// One-time cleanup after moving off the old helper service: the helper's own
/// panel account (named in `./legacy_system_user`) is no longer needed.
pub fn remove_legacy_user(state: &AppState) {
    let path = "./legacy_system_user";
    let Ok(name) = std::fs::read_to_string(path) else { return };
    let name = name.trim().to_string();
    if !name.is_empty() {
        let mut users = state.users.lock().unwrap_or_else(|e| e.into_inner());
        let admins = users.values().filter(|u| u.permission_level == "admin").count();
        let is_admin = users.get(&name).map(|u| u.permission_level == "admin").unwrap_or(false);
        if users.contains_key(&name) && !(is_admin && admins <= 1) {
            users.remove(&name);
            persist_users(&users);
            println!("[accounts] removed the old helper account '{}'", name);
        }
        drop(users);
        forget(&name);
    }
    let _ = std::fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc6238_vector() {
        // RFC 6238 SHA-1 test key "12345678901234567890", T=59 s -> counter 1 -> 94287082 (8 digits)
        let secret = b32encode(b"12345678901234567890");
        assert_eq!(code_at(&secret, 1).unwrap(), "287082");
        assert_eq!(code_at(&secret, 37037036).unwrap(), "081804");
    }

    #[test]
    fn base32_round_trip() {
        let raw = [1u8, 2, 3, 200, 255, 0, 17, 99, 42, 7];
        assert_eq!(b32decode(&b32encode(&raw)).unwrap(), raw.to_vec());
        assert_eq!(b32encode(b"foobar"), "MZXW6YTBOI");
    }

    #[test]
    fn account_lockout_after_ten_wrong_codes() {
        let u = "lockout-test-user";
        for _ in 0..9 {
            note_result(u, false);
        }
        assert!(!locked_out(u));
        note_result(u, false);
        assert!(locked_out(u));
        note_result(u, true);
        assert!(!locked_out(u));
    }

    #[test]
    fn verify_blocks_replay() {
        let secret = b32encode(b"abcdefghijabcdefghij");
        let now = (chrono::Utc::now().timestamp() / 30) as u64;
        let code = code_at(&secret, now).unwrap();
        let mut e = json!({"secret": secret, "enabled": true, "last": 0});
        assert!(verify(&mut e, &code));
        assert!(!verify(&mut e, &code));
        assert!(!verify(&mut e, "12345"));
    }
}
