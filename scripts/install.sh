#!/bin/bash
#
# Minecraft Server Manager - Installer
# Supports: Ubuntu Server (minimal), Debian (minimal)
# Installs: all dependencies, Java 8/11/17/21, systemd service, firewall rules
#
set -euo pipefail

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log()  { echo -e "${GREEN}[INFO]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
err()  { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

# Must run as root
if [ "$EUID" -ne 0 ]; then
    err "Please run as root: sudo bash install.sh"
fi

# Detect OS
if [ -f /etc/os-release ]; then
    . /etc/os-release
    OS=$ID
    VERSION=$VERSION_ID
else
    err "Cannot detect OS. /etc/os-release not found."
fi

case "$OS" in
    ubuntu|debian)
        log "Detected $OS $VERSION"
        ;;
    *)
        err "Unsupported OS: $OS. Only Ubuntu and Debian are supported."
        ;;
esac

# Configuration
APP_NAME="mc-web-manager"
APP_USER="mcmanager"
APP_DIR="/opt/mc-web-manager"
SERVICE_PORT="${SERVICE_PORT:-8081}"
DATA_DIR="${APP_DIR}/servers"
LOG_DIR="${APP_DIR}/logs"

log "=== Minecraft Server Manager Installer ==="
log "Install directory: $APP_DIR"
log "Service port: $SERVICE_PORT"
log "Data directory: $DATA_DIR"

# ============================================================
# 1. Update system packages
# ============================================================
log "Updating package lists..."
apt-get update -qq

# ============================================================
# 2. Install base dependencies
# ============================================================
# Required: the manager and this installer's own later steps need these.
# NOTE: apt-transport-https and software-properties-common are deliberately
# absent - both are obsolete (https is built into apt since 1.1, and the
# Adoptium repo is written by hand below). On Debian 13 they have no
# installation candidate, and because apt aborts the whole transaction when
# one package is missing, a single obsolete name here used to leave EVERY
# dependency uninstalled.
log "Installing base dependencies..."
apt-get install -y -qq \
    ca-certificates \
    gnupg \
    curl \
    wget \
    unzip \
    zip \
    lsb-release \
    git \
    build-essential \
    pkg-config \
    libssl-dev \
    logrotate \
    cron \
    net-tools \
    procps \
    || err "Failed to install base dependencies"

# Optional comfort tools - never fatal.
log "Installing optional tools (htop, tmux, screen)..."
apt-get install -y -qq htop tmux screen 2>/dev/null \
    || warn "Optional tools not installed (htop/tmux/screen) - not required"

command -v gpg >/dev/null || err "gpg is required to add the Adoptium repository"

# ============================================================
# 3. Install Java versions (8, 11, 17, 21)
# ============================================================
log "Installing Java versions..."

# Adoptium (Eclipse Temurin) covers the full version range, but it is OPTIONAL:
# if the repository cannot be added we fall back to the distribution's OpenJDK
# rather than aborting the install.
ADOPTIUM_OK=0
if [ ! -f /etc/apt/sources.list.d/adoptium.list ]; then
    log "Adding Adoptium repository..."
    if wget -qO - https://packages.adoptium.net/artifactory/api/gpg/key/public 2>/dev/null \
        | gpg --dearmor -o /usr/share/keyrings/adoptium.gpg 2>/dev/null \
        && echo "deb [signed-by=/usr/share/keyrings/adoptium.gpg] https://packages.adoptium.net/artifactory/deb $(lsb_release -cs) main" > /etc/apt/sources.list.d/adoptium.list \
        && apt-get update -qq; then
        ADOPTIUM_OK=1
        log "Adoptium repository added."
    else
        warn "Adoptium unavailable - falling back to distribution OpenJDK packages."
        rm -f /etc/apt/sources.list.d/adoptium.list
        apt-get update -qq || true
    fi
else
    ADOPTIUM_OK=1
fi

# Java is needed to RUN Minecraft servers, not to run the manager, so a version
# that cannot be installed is reported but never aborts the install.
JAVA_MISSING=""
for JAVA_VER in 8 11 17 21 25; do
    if ls /usr/lib/jvm/ 2>/dev/null | grep -qi "java-${JAVA_VER}\|temurin-${JAVA_VER}"; then
        log "Java $JAVA_VER already present."
        continue
    fi
    log "Installing Java $JAVA_VER..."
    if [ "$ADOPTIUM_OK" = "1" ] && apt-cache search "temurin-${JAVA_VER}-jdk" 2>/dev/null | grep -q temurin; then
        apt-get install -y -qq "temurin-${JAVA_VER}-jdk" 2>/dev/null || JAVA_MISSING="$JAVA_MISSING $JAVA_VER"
    elif apt-cache search "openjdk-${JAVA_VER}-jdk" 2>/dev/null | grep -q openjdk; then
        apt-get install -y -qq "openjdk-${JAVA_VER}-jdk" 2>/dev/null || JAVA_MISSING="$JAVA_MISSING $JAVA_VER"
    else
        JAVA_MISSING="$JAVA_MISSING $JAVA_VER"
    fi
done

# List installed Java versions
log "Installed Java versions:"
ls /usr/lib/jvm/ 2>/dev/null || echo "  (none found)"
if [ -n "$JAVA_MISSING" ]; then
    warn "Java not available for:$JAVA_MISSING - servers needing those versions will not start."
fi
echo ""

# Set default Java to 17 (most common for modern Minecraft)
if ls /usr/lib/jvm/ 2>/dev/null | grep -qi "17"; then
    JAVA17_PATH=$(ls -d /usr/lib/jvm/*17* 2>/dev/null | head -1)
    if [ -n "$JAVA17_PATH" ]; then
        update-alternatives --set java "$JAVA17_PATH/bin/java" 2>/dev/null || true
        log "Default Java set to 17: $JAVA17_PATH"
    fi
fi

# ============================================================
# 4. Rust toolchain (only when a source build is needed)
# ============================================================
# Installing Rust unconditionally costs ~500 MB and several minutes on every
# install, so it is deferred to section 7's build-from-source fallback.
install_rust() {
    if command -v cargo &>/dev/null; then
        return 0
    fi
    log "Installing Rust toolchain (needed to build from source)..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable 2>/dev/null || return 1
    RUST_INSTALLED_HERE=1
    if [ -f "$HOME/.cargo/env" ]; then
        # shellcheck disable=SC1091
        source "$HOME/.cargo/env"
    fi
    command -v cargo >/dev/null
}

# ============================================================
# 5. Create application user
# ============================================================
if ! id "$APP_USER" &>/dev/null; then
    log "Creating user: $APP_USER"
    useradd -r -m -s /usr/sbin/nologin "$APP_USER"
fi
# Service account: no interactive login (also on upgrades)
usermod -s /usr/sbin/nologin "$APP_USER" 2>/dev/null || true

# ============================================================
# 6. Create directories
# ============================================================
log "Creating directories..."
mkdir -p "$APP_DIR"
mkdir -p "$DATA_DIR"
mkdir -p "$LOG_DIR"
mkdir -p "$APP_DIR/backups"

# ============================================================
# 7. Install application binary
# ============================================================
# Overwriting a running executable fails with ETXTBSY ("Text file busy"), so
# stop the service first; section 12 starts it again.
if systemctl is-active --quiet mc-web-manager 2>/dev/null; then
    log "Stopping mc-web-manager before replacing the binary..."
    systemctl stop mc-web-manager
fi

# Download URL (set via env var or auto-detect from GitHub)
BINARY_URL="${MC_BINARY_URL:-}"

# Check if binary exists in current directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PARENT_DIR="$(dirname "$SCRIPT_DIR")"

if [ -f "$PARENT_DIR/target/release/mc-web-manager" ]; then
    log "Found pre-built binary, installing..."
    cp "$PARENT_DIR/target/release/mc-web-manager" "$APP_DIR/$APP_NAME"
    chmod +x "$APP_DIR/$APP_NAME"
elif [ -f "./mc-web-manager" ]; then
    log "Found binary in current directory, installing..."
    cp "./mc-web-manager" "$APP_DIR/$APP_NAME"
    chmod +x "$APP_DIR/$APP_NAME"
elif [ -f "./9.0.zip" ] || [ -f "./8.0.zip" ]; then
    log "Found zip archive, extracting..."
    ZIP_FILE=$(ls ./*.zip 2>/dev/null | head -1)
    if [ -n "$ZIP_FILE" ]; then
        cd /tmp
        unzip -qo "$ZIP_FILE" -d /tmp/mc-extract 2>/dev/null || { mkdir -p /tmp/mc-extract; unzip -qo "$ZIP_FILE" -d /tmp/mc-extract; }
        if [ -f "/tmp/mc-extract/minecraft-manager/target/release/mc-web-manager" ]; then
            cp "/tmp/mc-extract/minecraft-manager/target/release/mc-web-manager" "$APP_DIR/$APP_NAME"
        elif [ -f "/tmp/mc-extract/mc-web-manager" ]; then
            cp "/tmp/mc-extract/mc-web-manager" "$APP_DIR/$APP_NAME"
        fi
        chmod +x "$APP_DIR/$APP_NAME"
        rm -rf /tmp/mc-extract
    fi
elif [ -n "$BINARY_URL" ]; then
    log "Downloading binary from $BINARY_URL..."
    if command -v curl &>/dev/null; then
        curl -fsSL "$BINARY_URL" -o "$APP_DIR/$APP_NAME"
    elif command -v wget &>/dev/null; then
        wget -q "$BINARY_URL" -O "$APP_DIR/$APP_NAME"
    else
        err "Neither curl nor wget found."
    fi
    chmod +x "$APP_DIR/$APP_NAME"
else
    warn "No pre-built binary found. Building from source..."
    install_rust || err "No binary and Rust could not be installed. Provide mc-web-manager or a Rust toolchain."
    if [ -f "$PARENT_DIR/Cargo.toml" ]; then
        cd "$PARENT_DIR"
        cargo build --release
        cp "target/release/mc-web-manager" "$APP_DIR/$APP_NAME"
        chmod +x "$APP_DIR/$APP_NAME"
        # the build output (~300 MB) and a toolchain installed just for this (~1.5 GB)
        # are not needed to run the panel
        log "Removing build files..."
        cargo clean 2>/dev/null || rm -rf target
        if [ "${RUST_INSTALLED_HERE:-0}" = 1 ] && [ "${MSM_KEEP_RUST:-0}" != 1 ]; then
            log "Removing the Rust toolchain installed for the build (set MSM_KEEP_RUST=1 to keep it)..."
            rustup self uninstall -y >/dev/null 2>&1 || true
        fi
    else
        err "No binary and no source found. Please provide mc-web-manager binary or source code."
    fi
fi

if [ ! -f "$APP_DIR/$APP_NAME" ]; then
    err "Application binary not found after installation. Please check."
fi

log "Binary installed: $APP_DIR/$APP_NAME"

# Optional GitHub token: only needed when the update repository is private.
# Written to a root-of-APP_DIR file the service can read; never put in the unit,
# where `systemctl show` would expose it.
if [ -n "${MC_MANAGER_GITHUB_TOKEN:-}" ]; then
    printf '%s' "$MC_MANAGER_GITHUB_TOKEN" > "$APP_DIR/manager_github_token"
    chown "$APP_USER:$APP_USER" "$APP_DIR/manager_github_token"
    chmod 600 "$APP_DIR/manager_github_token"
    log "GitHub token written to $APP_DIR/manager_github_token (mode 600)"
else
    rm -f "$APP_DIR/manager_github_token"
    log "No MC_MANAGER_GITHUB_TOKEN set - updates use the public GitHub releases API"
fi

# ============================================================
# 8. Create systemd service
# ============================================================
log "Creating systemd service..."

cat > /etc/systemd/system/mc-web-manager.service << EOF
[Unit]
Description=Minecraft Server Manager (Rust/Actix-web)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=$APP_USER
Group=$APP_USER
WorkingDirectory=$APP_DIR
ExecStart=$APP_DIR/$APP_NAME
Restart=always
RestartSec=5
StandardOutput=journal
StandardError=journal
SyslogIdentifier=mc-web-manager

# Environment
Environment="RUST_LOG=info"
Environment="PORT=$SERVICE_PORT"

# Security
# NoNewPrivileges is deliberately NOT enabled: the in-app Auto Start toggle and
# the self-update restart invoke systemctl through sudo, and NoNewPrivileges
# blocks setuid escalation entirely, which makes both silently fail with
# "The no new privileges flag is set, which prevents sudo from running as root".
# (No backticks in this comment - the unit heredoc below is unquoted.)
ProtectSystem=strict
ReadWritePaths=$APP_DIR $DATA_DIR $LOG_DIR /tmp
PrivateTmp=true

# Resource limits
LimitNOFILE=65536
LimitNPROC=4096

[Install]
WantedBy=multi-user.target
EOF

# Set ownership
chown -R "$APP_USER:$APP_USER" "$APP_DIR"
# worlds, backups and server.properties are only for the panel account
chmod 750 "$APP_DIR"

# ============================================================
# 9. Configure firewall
# ============================================================
log "Configuring firewall..."

if command -v ufw &>/dev/null; then
    ufw allow "$SERVICE_PORT/tcp" 2>/dev/null || true
    log "UFW: allowed port $SERVICE_PORT"
elif command -v firewall-cmd &>/dev/null; then
    firewall-cmd --permanent --add-port="$SERVICE_PORT/tcp" 2>/dev/null || true
    firewall-cmd --reload 2>/dev/null || true
    log "firewalld: allowed port $SERVICE_PORT"
else
    warn "No firewall detected. Please manually open port $SERVICE_PORT if needed."
fi

# ============================================================
# 10. Configure logrotate
# ============================================================
cat > /etc/logrotate.d/mc-web-manager << EOF
$LOG_DIR/*.log {
    daily
    rotate 14
    compress
    delaycompress
    missingok
    notifempty
    create 0644 $APP_USER $APP_USER
}
EOF

# ============================================================
# 11. Setup Java alternatives helper script
# ============================================================
cat > "$APP_DIR/switch-java.sh" << 'JEOF'
#!/bin/bash
# Switch Java version for Minecraft servers
# Usage: ./switch-java.sh 8|11|17|21

VER=$1
if [ -z "$VER" ]; then
    echo "Usage: $0 <8|11|17|21>"
    echo "Installed Java versions:"
    ls /usr/lib/jvm/ 2>/dev/null
    exit 1
fi

JAVA_PATH=$(ls -d /usr/lib/jvm/*${VER}* 2>/dev/null | head -1)
if [ -z "$JAVA_PATH" ]; then
    echo "Java $VER not found. Installed:"
    ls /usr/lib/jvm/ 2>/dev/null
    exit 1
fi

echo "Switching to Java $VER: $JAVA_PATH"
update-alternatives --set java "$JAVA_PATH/bin/java" 2>/dev/null
java -version 2>&1
JEOF
chmod +x "$APP_DIR/switch-java.sh"

# ============================================================
# 12. Enable and start service
# ============================================================
log "Enabling and starting service..."

# Narrow sudoers rule so the unprivileged service user can manage its own unit.
# Without this the in-app "Auto Start" toggle and self-update restart cannot
# work: systemctl enable/disable/restart require root.
SYSTEMCTL_PATH="$(command -v systemctl)"
cat > /etc/sudoers.d/mc-web-manager << EOF
# Managed by the mc-web-manager installer - do not edit by hand.
$APP_USER ALL=(root) NOPASSWD: $SYSTEMCTL_PATH enable mc-web-manager, $SYSTEMCTL_PATH disable mc-web-manager, $SYSTEMCTL_PATH restart mc-web-manager, $SYSTEMCTL_PATH is-enabled mc-web-manager
EOF
chmod 440 /etc/sudoers.d/mc-web-manager
visudo -cf /etc/sudoers.d/mc-web-manager || err "Generated sudoers rule is invalid"

systemctl daemon-reload
systemctl enable mc-web-manager
systemctl start mc-web-manager

# Wait for startup
sleep 3

# Check status
if systemctl is-active --quiet mc-web-manager; then
    log "Service started successfully!"
else
    warn "Service may not have started. Check: journalctl -u mc-web-manager -f"
fi

# ============================================================
# 12b. Extras: HTTPS, add-ons, helper service (skip with MSM_SKIP_EXTRAS=1)
# ============================================================
EXTRAS_SCRIPT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/install-extras.sh"
if [ -f "$EXTRAS_SCRIPT" ] && [ -z "${MSM_SKIP_EXTRAS:-}" ]; then
    log "Installing extras (HTTPS, add-ons, firewall, sandbox)..."
    bash "$EXTRAS_SCRIPT" || warn "Extras failed; the panel itself is installed. Retry: sudo bash $EXTRAS_SCRIPT"
    exit 0
fi

# ============================================================
# 13. Print summary
# ============================================================
SERVER_IP=$(hostname -I 2>/dev/null | awk '{print $1}' || echo "localhost")

# downloaded .deb packages are not needed once installed (saves disk space and page cache)
apt-get clean 2>/dev/null || true

echo ""
echo -e "${BLUE}============================================${NC}"
echo -e "${GREEN}  Minecraft Server Manager - Installed!${NC}"
echo -e "${BLUE}============================================${NC}"
echo ""
echo -e "  Web UI:     http://${SERVER_IP}:${SERVICE_PORT}"
echo -e "  Install:    $APP_DIR"
echo -e "  Data:       $DATA_DIR"
echo -e "  Logs:       $LOG_DIR"
echo -e "  User:       $APP_USER"
echo ""
echo -e "  Admin login:   admin / (random password generated on first start)"
echo -e "                 sudo journalctl -u mc-web-manager | grep -A4 'INITIAL ADMIN'"
echo -e "                 or: sudo cat $APP_DIR/initial_admin_password.txt"
echo ""
echo -e "${YELLOW}  Installed Java versions:${NC}"
ls /usr/lib/jvm/ 2>/dev/null | sed 's/^/    /' || echo "    (none)"
echo ""
echo -e "${YELLOW}  Useful commands:${NC}"
echo "    systemctl status mc-web-manager"
echo "    journalctl -u mc-web-manager -f"
echo "    $APP_DIR/switch-java.sh 17"
echo ""
echo -e "${BLUE}============================================${NC}"
