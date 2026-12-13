//! The page scripts (web/*.js), built into the panel and served at /ui/<name>.
//! Every page loads them in this order; each script checks for itself whether
//! it belongs on the page it is on. Because they ship inside the panel, an
//! update always brings the matching pages (nothing to copy, no nginx patches).

use actix_web::{web, HttpResponse, Responder};

macro_rules! scripts {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../extras/web/", $name)))),*]
    };
}

/// (file name, contents), in load order. msm-common.js (shared helpers) comes
/// first, then perf.js, which has to run before the page starts its timers.
pub const SCRIPTS: &[(&str, &str)] = scripts![
    "msm-common.js",
    "perf.js",
    "confirm.js",
    "create-dialog.js",
    "servers-list.js",
    "install-progress.js",
    "console-colors.js",
    "update-scheduler.js",
    "version-install.js",
    "cpu-fix.js",
    "config-page.js",
    "logs-page.js",
    "backup-page.js",
    "files-page.js",
    "players-page.js",
    "settings-page.js",
    "profile-page.js",
    "users-page.js",
    "login-2fa.js",
    "server-page.js",
];

/// Loaded by a page only when needed (not on every page).
const ON_DEMAND: &[(&str, &str)] = &[("qrcode.js", include_str!("../extras/web/vendor/qrcode.js"))];

/// The script tags, with the panel version in the URL so a browser fetches
/// the new scripts after an update.
fn script_tags() -> &'static str {
    static TAGS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TAGS.get_or_init(|| {
        SCRIPTS
            .iter()
            .map(|(n, _)| format!("<script src=\"/ui/{}?v={}\"></script>", n, env!("CARGO_PKG_VERSION")))
            .collect()
    })
}

/// Fill in a page: shared CSS/JS, version, and the script tags before </body>.
/// The closing tag is written as `</body >` (valid HTML) so that an older
/// nginx config, which still injects its own copies at `</body>`, finds
/// nothing to patch and the scripts don't load twice.
pub fn page(html: &str) -> String {
    html.replace("__COMMON_JS__", crate::frontend::COMMON_JS)
        .replace("__COMMON_CSS__", crate::frontend::COMMON_CSS)
        .replace("__VERSION__", crate::MANAGER_VERSION)
        .replacen("</body>", &format!("{}</body >", script_tags()), 1)
}

/// GET /ui/{name}
pub async fn serve(name: web::Path<String>) -> impl Responder {
    match SCRIPTS.iter().chain(ON_DEMAND).find(|(n, _)| *n == name.as_str()) {
        Some((_, body)) => HttpResponse::Ok()
            .content_type("application/javascript; charset=utf-8")
            .insert_header(("Cache-Control", "no-cache"))
            .body(*body),
        None => HttpResponse::NotFound().finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_gets_each_script_once() {
        let html = "<html><body>x</body>\n</html>";
        let out = page(html);
        for (n, body) in SCRIPTS {
            assert_eq!(out.matches(&format!("/ui/{}?", n)).count(), 1, "{}", n);
            assert!(!body.is_empty(), "{} is empty", n);
        }
        assert!(out.contains("</body >") && !out.contains("</body>"));
        // perf.js first
        assert!(out.find("/ui/msm-common.js").unwrap() < out.find("/ui/perf.js").unwrap());
        assert!(out.find("/ui/perf.js").unwrap() < out.find("/ui/confirm.js").unwrap());
    }

    #[test]
    fn all_web_files_are_built_in() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("extras/web");
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".js") {
                assert!(SCRIPTS.iter().any(|(s, _)| *s == n), "{} is not in webui::SCRIPTS", n);
            }
        }
    }
}
