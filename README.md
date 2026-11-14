# Minecraft Server Manager

A web-based Minecraft server management panel built with Rust (Actix-web).

## Features

- Multi-user with permission levels (admin / user / viewer)
- Create, start, stop, restart, delete servers
- Support for Vanilla, Fabric, Forge, and Paper server types
- Real-time console output (no `screen` dependency)
- File browser with drag-and-drop upload
- Backup and restore
- CurseForge modpack integration
- Auto-update checking
- Crash detection and auto-restart
- System resource monitoring (CPU, RAM, disk)
- Mobile-friendly web UI

## Quick Install (Ubuntu/Debian)

```bash
# Download and run the installer
curl -fsSL https://raw.githubusercontent.com/your-repo/minecraft-manager/main/scripts/install.sh | sudo bash

# Or if you have the zip:
unzip 9.0.zip
cd minecraft-manager
sudo bash scripts/install.sh
```

The installer will:
- Install all system dependencies
- Install Java 8, 11, 17, and 21
- Create a dedicated service user
- Set up the systemd service
- Configure firewall rules
- Enable auto-start on boot

## Manual Build

### Prerequisites

- Rust toolchain (1.70+)
- GCC (C linker)

### Build

```bash
cargo build --release
./target/release/mc-web-manager
```

### Default Credentials

There is no built-in default password. On first start the manager creates `admin` with a
random password, prints it once to the log (`journalctl -u mc-web-manager | grep -A4 'INITIAL ADMIN'`)
and saves it to `./initial_admin_password.txt` (mode 600; delete it after use). To choose your own,
set `MC_ADMIN_PASSWORD` before the first start.

Users are stored in `./users.json` (mode 600, password hashes only) and survive restarts and updates.
**Locked out?** Stop the service, delete `users.json`, start it again - a new `admin` password is
generated and printed (this removes all other users).

## Roles & Permissions

Accounts are created by an administrator — there is no self-registration.

| Capability | admin | user | viewer |
|---|---|---|---|
| View servers, stats, logs, console | yes | yes | yes |
| Start / stop / restart | yes | yes | yes |
| Create servers | yes | yes | no |
| Edit config, files, backups | yes | yes | no |
| Send console commands | yes | yes | no |
| Delete servers | yes | no | no |
| CurseForge API key / server settings | yes | no | no |
| Manage users (add, roles, reset passwords) | yes | no | no |
| Change own password / display name / avatar | yes | yes | yes |

Login issues a bearer token that is stored server-side; every request must send
`Authorization: Bearer <token>`. Changing a password or role, deleting a user, or
logging out invalidates that user's sessions.

Sessions expire after 7 days and are swept hourly. Page shells (`/`, `/dashboard`,
`/server/{id}`) are public — they carry no data; the APIs behind them stay protected,
and a browser navigation without a valid session is redirected to the login page.

## Server Lifecycle

These fields are set per server under **Settings → Configuration** (or the Launch
Parameters tab) and all take effect immediately:

| Field | Effect |
|---|---|
| `auto_start` | Launched automatically when the manager starts. |
| `autostart_delay` | Pause in seconds between servers during a boot auto-start, so they do not all hit disk at once. |
| `shutdown_timeout` | Seconds to wait after sending `stop` before the process is force-killed. |
| `crash_detection` | When on, an unexpected exit is treated as a crash: status becomes **Error** and the server is restarted within ~30 s. |
| `ignored_crash_codes` | Comma-separated exit codes that are *not* treated as crashes (e.g. `0,1`). |
| `remove_old_logs` | Delete archived log files older than this many days (0 = off). `latest.log` and `server.log` are never touched. |

A manager restart clears any server left marked `Running` in `servers/servers.json`,
since no server process survives a restart of the manager itself.

## Settings Tabs

- **Servers** (admin) — manager version, auto-start, auto update check and install, plus the CurseForge API key.
- **Profile** (all) — display name, avatar, and your own password.
- **Users** (admin) — add users, change roles, reset passwords, delete users.

## Updating the Manager Itself

Settings → Servers → **Minecraft Server Manager** shows the installed version and can
download/install a newer release.

**By default it checks GitHub Releases** for `nejc-kete/minecraft-server-manager`: the
newest release's tag is the version (a leading `v` is ignored) and its `.zip` asset is
the download. Nothing to configure for a public repository.

If the repository is **private**, the GitHub API answers `404` without credentials, so
the check reports that plainly. Provide a token with `Contents: Read` access:

```bash
MC_MANAGER_GITHUB_TOKEN=ghp_xxx ./scripts/install.sh   # writes ./manager_github_token, mode 600
```

or set `MC_MANAGER_GITHUB_TOKEN` in the environment / drop a `manager_github_token` file
next to the binary. The token is also sent when downloading the release asset.

**To use your own manifest instead**, set `MC_MANAGER_UPDATE_URL` (or drop a file named
`manager_update_url` containing just the URL next to the binary). An explicit manifest
always wins over GitHub:

```json
{"version": "0.0.81", "url": "https://example.com/0.0.81.zip"}
```

The archive must contain the `mc-web-manager` binary (any path inside the zip).
`.github/workflows/release.yml` builds and publishes both the zip and a `manifest.json`
on every `v*` tag, so the two sources stay in sync.

Three behaviour toggles are stored in `./manager_settings.json` (Settings → Servers →
Minecraft Server Manager → Save):

| Setting | Effect |
|---|---|
| **Auto Start** | `systemctl enable/disable mc-web-manager` — launch the manager on boot |
| **Auto check for updates** | Background loop (60 s tick) re-reads the manifest at your interval and records the latest version |
| **Update check interval** | Minutes between automatic checks; `0` = off |
| **Auto install updates** | When a newer version is found, download and install it without prompting (restarts the service) |

### How Auto Start actually works

The service runs as the unprivileged `mcmanager` user, and `systemctl enable` needs
root. The installer therefore writes a deliberately narrow sudoers rule:

```
mcmanager ALL=(root) NOPASSWD: /usr/bin/systemctl enable mc-web-manager,
    /usr/bin/systemctl disable mc-web-manager,
    /usr/bin/systemctl restart mc-web-manager,
    /usr/bin/systemctl is-enabled mc-web-manager
```

The app calls `sudo -n systemctl …` (falling back to a direct call). Settings →
Servers also shows the **real** systemd state next to the toggle, so the checkbox
no longer claims success when the unit did not actually change. If it reads
`disabled - the manager will NOT start on boot`, run `sudo bash scripts/install.sh`
to install the sudoers rule.

```bash
# systemd install
MC_MANAGER_UPDATE_URL=https://example.com/manager.json ./mc-web-manager
```

Updating downloads to `./updates/`, verifies the archive contains a plausible binary
(> 1 MB), backs up the running executable to `./updates/backup-<timestamp>-<version>`,
atomically swaps it in with `rename()`, then runs `systemctl restart mc-web-manager`.
Because a running executable cannot be overwritten (`ETXTBSY`), the swap is done by
staging `<binary>.new` and renaming it over the target — the running process keeps the
old inode and the new binary takes effect on restart.

Roll back if a release is bad:

```bash
sudo cp /opt/mc-web-manager/backup-<timestamp>-<version> /opt/mc-web-manager/mc-web-manager
sudo systemctl restart mc-web-manager
```

## Configuration

| Environment Variable | Default | Description |
|---|---|---|
| `PORT` | `8081` | Web UI port |
| `MC_MANAGER_UPDATE_URL` | (empty) | JSON manifest for manager self-update: `{"version":"0.0.81","url":"https://host/0.0.81.zip"}`. Takes priority over GitHub Releases |
| `MC_MANAGER_GITHUB_TOKEN` | (empty) | GitHub token for the self-update check when the repository is private. Also read from `./manager_github_token` |
| `CURSEFORGE_API_KEY` | (empty) | CurseForge API key for modpack features |
| `MC_ADMIN_PASSWORD` | (random) | Initial `admin` password, used only when `users.json` does not exist yet |
| `MC_COOKIE_SECURE` | (off) | Set to `1` once the panel is served over HTTPS so the session cookie gets the `Secure` flag |
| `RUST_LOG` | `info` | Log level |

## Java Version Switching

Minecraft versions require different Java versions:

| Minecraft Version | Java Version |
|---|---|
| 1.12 and below | Java 8 |
| 1.13 - 1.16 | Java 11 |
| 1.17 - 1.20.4 | Java 17 |
| 1.20.5+ | Java 21 |

Switch Java version:
```bash
/opt/mc-web-manager/switch-java.sh 17
```

## API Endpoints

| Method | Path | Description |
|---|---|---|
| POST | `/login` | Authenticate (returns a bearer token) |
| POST | `/logout` | Invalidate the current session |
| GET | `/servers` | List servers |
| POST | `/servers` | Create server |
| POST | `/servers/{id}/start` | Start server |
| POST | `/servers/{id}/stop` | Stop server |
| POST | `/servers/{id}/restart` | Restart server |
| DELETE | `/servers/{id}` | Delete server (admin only) |
| GET | `/servers/{id}/files` | List files |
| GET | `/servers/{id}/file` | Read file |
| POST | `/servers/{id}/file` | Write file |
| POST | `/servers/{id}/upload` | Upload file |
| POST | `/servers/{id}/cmd` | Send console command |
| GET | `/servers/{id}/console` | Get console output |
| GET | `/system/stats` | System health metrics |
| GET | `/settings/profile` | Current user's profile |
| POST | `/settings/profile` | Update display name |
| POST | `/settings/profile/password` | Change own password |
| POST | `/settings/profile/avatar` | Upload avatar (multipart) |
| GET | `/avatars/{username}` | Serve an avatar |
| GET | `/settings/users` | List users (admin) |
| POST | `/settings/users` | Create user (admin) |
| POST | `/settings/users/{u}/role` | Change a user's role (admin) |
| POST | `/settings/users/{u}/password` | Reset a user's password (admin) |
| DELETE | `/settings/users/{u}` | Delete a user (admin) |

## Architecture

```
mc-web-manager (single binary)
├── Actix-web HTTP server (port 8081)
├── Embedded frontend (HTML/CSS/JS)
├── JSON file storage (servers.json)
├── Direct process management (no screen/tmux)
└── Async I/O (tokio)
```

## License

PolyForm Noncommercial License 1.0.0 — see [LICENSE](LICENSE).

Free for personal, educational, charitable and internal use. Commercial use
requires a paid licence from the copyright holder. This is not an OSI-approved
open-source licence.
