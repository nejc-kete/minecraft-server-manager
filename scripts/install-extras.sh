#!/bin/bash
#
# Minepanel extras installer
#   HTTPS front end (nginx), browser add-ons, firewall for the panel port,
#   service sandbox, country allow-list and automatic Linux updates.
#   (Scheduled modpack updates, 2FA and the rest are built into the panel.)
#
# Run after the panel itself is installed (scripts/install.sh):
#   sudo bash scripts/install-extras.sh            install or update
#   sudo bash scripts/install-extras.sh --uninstall
#
# Safe to run again: existing certificates and 2FA data are kept; replaced
# config files are backed up first. Moving off the old helper service
# (msm-updater, Minepanel 0.0.94 and older) happens once, automatically.
#
set -euo pipefail

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; BLUE='\033[0;34m'; NC='\033[0m'
log()  { echo -e "${GREEN}[INFO]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
err()  { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

[ "$EUID" -eq 0 ] || err "Please run as root: sudo bash $0"

SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/extras"
APP_USER="mcmanager"
APP_DIR="/opt/mc-web-manager"
WEB_DIR="/var/www/msm-ui"
# the old helper service (Minepanel 0.0.94 and older); only removed now
HELPER_DIR="/opt/msm-updater"
HELPER_DATA="/var/lib/msm-updater"
HELPER_CREDS="/etc/msm-updater/credentials.json"
SSL_DIR="/etc/nginx/ssl"
BACKUP="/root/minepanel-extras-backup-$(date +%Y%m%d-%H%M%S)"
PANEL_PORT="$(systemctl show mc-web-manager -p Environment --value 2>/dev/null | tr ' ' '\n' | sed -n 's/^PORT=//p')"
PANEL_PORT="${PANEL_PORT:-8081}"

backup() {   # backup <file>...
    for f in "$@"; do
        [ -e "$f" ] || continue
        mkdir -p "$BACKUP$(dirname "$f")"
        cp -a "$f" "$BACKUP$f"
    done
}

# ------------------------------------------------------------------ uninstall
if [ "${1:-}" = "--uninstall" ]; then
    log "Removing Minepanel extras (the panel itself stays installed)..."
    systemctl disable --now msm-updater mc-panel-firewall minepanel-geo-update.timer 2>/dev/null || true
    rm -f /etc/systemd/system/msm-updater.service /etc/systemd/system/mc-panel-firewall.service \
          /etc/systemd/system/msm-updater.service.d/memory.conf /etc/systemd/system/mc-web-manager.service.d/memory.conf \
          /etc/systemd/system/msm-updater.service.d/hardening.conf /etc/systemd/system/mc-web-manager.service.d/hardening.conf \
          /etc/nginx/sites-enabled/mc-panel /etc/nginx/sites-available/mc-panel \
          /etc/nginx/conf.d/mc-panel-gzip.conf /etc/nginx/conf.d/mc-panel-login-limit.conf /etc/mc-panel-firewall.nft \
          /etc/nginx/conf.d/mc-panel-geo.conf /etc/nginx/minepanel-geo-allow.conf /etc/nginx/minepanel-geo-allow.conf.prev \
          /usr/local/sbin/minepanel-geo-update /etc/systemd/system/minepanel-geo-update.service \
          /etc/systemd/system/minepanel-geo-update.timer \
          /usr/local/sbin/minepanel-os-updates /etc/systemd/system/minepanel-os@.service \
          /etc/systemd/system/apt-daily-upgrade.service.d/minepanel.conf /etc/apt/apt.conf.d/52minepanel-unattended \
          /etc/apt/apt.conf.d/53minepanel-java-hold /etc/sudoers.d/minepanel-os
    # automatic updates stay as they are (20auto-upgrades); turn them off with: dpkg-reconfigure unattended-upgrades
    rm -rf "$WEB_DIR" "$HELPER_DIR"
    [ -e /etc/nginx/sites-available/default ] && ln -sf /etc/nginx/sites-available/default /etc/nginx/sites-enabled/default
    systemctl daemon-reload
    nginx -t >/dev/null 2>&1 && systemctl reload nginx || true
    log "Done. Kept: $SSL_DIR (certificates). 2FA and schedules stay in $APP_DIR."
    log "The panel is reachable again on http://<server>:$PANEL_PORT once you open that port."
    exit 0
fi

# ------------------------------------------------------------------ checks
[ -d "$SRC/web" ] && [ -d "$SRC/system" ] || err "extras/ folder not found next to scripts/ ($SRC)"
systemctl cat mc-web-manager >/dev/null 2>&1 || err "The panel (mc-web-manager) is not installed. Run scripts/install.sh first."
id "$APP_USER" >/dev/null 2>&1 || err "User $APP_USER not found. Run scripts/install.sh first."
# sign-in with 2FA, schedules and the page extras need panel 0.0.95 or newer
grep -qa "/settings/profile/2fa" "$APP_DIR/mc-web-manager" 2>/dev/null \
    || err "This panel is too old for these extras. Update it first (Settings > Servers > Update, or scripts/install.sh)."
HELPER_MOVE=0
if [ -e /etc/systemd/system/msm-updater.service ] || [ -d "$HELPER_DIR" ] || [ -d "$HELPER_DATA" ]; then
    HELPER_MOVE=1
    # the panel must restart to take over 2FA and the schedules, which stops running servers
    pgrep -u "$APP_USER" -x java >/dev/null \
        && err "Stop your Minecraft servers first: moving off the old helper service restarts the panel."
fi
log "=== Minepanel extras installer ==="
log "Panel port: $PANEL_PORT (will be reachable only through HTTPS)"

# ------------------------------------------------------------------ 1. packages
log "Installing packages (nginx, nftables, openssl, curl)..."
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq nginx nftables openssl curl >/dev/null
apt-get clean 2>/dev/null || true   # drop the downloaded .deb files

# ------------------------------------------------------------------ 2. web folder
# The page scripts are built into the panel (served at /ui/). This folder only
# holds the HTTPS certificate's CA for download; scripts from older installs
# are removed.
mkdir -p "$WEB_DIR"
find "$WEB_DIR" -mindepth 1 ! -name minepanel-ca.crt -exec rm -rf {} + 2>/dev/null || true
chmod a+rX "$WEB_DIR"

# ------------------------------------------------------------------ 3. certificate
SERVER_IP="$(hostname -I 2>/dev/null | awk '{print $1}')"; SERVER_IP="${SERVER_IP:-127.0.0.1}"
HOST="$(hostname -s)"
if [ ! -s "$SSL_DIR/mc-panel.crt" ] || [ ! -s "$SSL_DIR/mc-panel.key" ]; then
    log "Creating a private certificate authority and HTTPS certificate for $SERVER_IP / $HOST..."
    install -d -m 700 "$SSL_DIR/ca"
    cat > "$SSL_DIR/ca/ca.cnf" <<EOF
[req]
distinguished_name = dn
x509_extensions = v3_ca
prompt = no
[dn]
CN = Minepanel Local CA ($HOST)
O = Minepanel
[v3_ca]
basicConstraints = critical, CA:TRUE, pathlen:0
keyUsage = critical, keyCertSign, cRLSign
subjectKeyIdentifier = hash
# This CA can only vouch for the panel's own addresses.
nameConstraints = critical, permitted;IP:$SERVER_IP/255.255.255.255, permitted;IP:127.0.0.1/255.255.255.255, permitted;DNS:$HOST, permitted;DNS:localhost
EOF
    openssl req -x509 -new -newkey rsa:3072 -nodes -keyout "$SSL_DIR/ca/ca.key" -out "$SSL_DIR/ca/ca.crt" \
        -days 3650 -config "$SSL_DIR/ca/ca.cnf" 2>/dev/null
    openssl genrsa -out "$SSL_DIR/mc-panel.key" 3072 2>/dev/null
    cat > "$SSL_DIR/ca/server.ext" <<EOF
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature, keyEncipherment
extendedKeyUsage = serverAuth
subjectAltName = IP:$SERVER_IP, DNS:$HOST, DNS:localhost, IP:127.0.0.1
authorityKeyIdentifier = keyid
EOF
    openssl req -new -key "$SSL_DIR/mc-panel.key" -subj "/CN=$HOST" -out "$SSL_DIR/ca/server.csr" 2>/dev/null
    openssl x509 -req -in "$SSL_DIR/ca/server.csr" -CA "$SSL_DIR/ca/ca.crt" -CAkey "$SSL_DIR/ca/ca.key" \
        -CAcreateserial -out "$SSL_DIR/ca/server.crt" -days 825 -sha256 -extfile "$SSL_DIR/ca/server.ext" 2>/dev/null
    cat "$SSL_DIR/ca/server.crt" "$SSL_DIR/ca/ca.crt" > "$SSL_DIR/mc-panel.crt"
    chmod 600 "$SSL_DIR/mc-panel.key" "$SSL_DIR/ca/ca.key"
else
    log "Keeping the existing HTTPS certificate."
fi
[ -s "$SSL_DIR/ca/ca.crt" ] && install -m 644 "$SSL_DIR/ca/ca.crt" "$WEB_DIR/minepanel-ca.crt"

# ------------------------------------------------------------------ 4. nginx
log "Configuring nginx..."
backup /etc/nginx/sites-available/mc-panel /etc/nginx/nginx.conf /etc/nginx/conf.d/mc-panel-gzip.conf \
       /etc/nginx/conf.d/mc-panel-login-limit.conf /etc/nginx/conf.d/connection-upgrade.conf
# Country allow-list: COUNTRIES in /etc/default/minepanel-geo (empty = everyone; local networks always
# allowed). First install: set it with MSM_ALLOW_COUNTRIES="SI" (or "SI HR AT").
if [ ! -f /etc/default/minepanel-geo ]; then
    printf '# Countries (two-letter codes) allowed to open the web panel, e.g. COUNTRIES="SI" or "SI HR AT".\n# Empty = everyone. Local networks are always allowed. Apply: sudo minepanel-geo-update\nCOUNTRIES="%s"\n' \
        "$(printf '%s' "${MSM_ALLOW_COUNTRIES:-}" | tr -cd 'A-Za-z ,')" > /etc/default/minepanel-geo
fi
[ -f /etc/nginx/minepanel-geo-allow.conf ] || printf '# filled by minepanel-geo-update\n0.0.0.0/0 1;\n::/0 1;\n' > /etc/nginx/minepanel-geo-allow.conf
install -m 755 "$SRC/system/minepanel-geo-update" /usr/local/sbin/minepanel-geo-update
cp "$SRC/system/minepanel-geo-update.service" "$SRC/system/minepanel-geo-update.timer" /etc/systemd/system/
cp "$SRC"/nginx/conf.d/*.conf /etc/nginx/conf.d/
sed "s#127\.0\.0\.1:8081#127.0.0.1:$PANEL_PORT#g" "$SRC/nginx/mc-panel.conf" > /etc/nginx/sites-available/mc-panel
ln -sf /etc/nginx/sites-available/mc-panel /etc/nginx/sites-enabled/mc-panel
rm -f /etc/nginx/sites-enabled/default
# a panel for a handful of people needs one worker
sed -i 's/^\s*worker_processes\s\+auto;/worker_processes 1;/' /etc/nginx/nginx.conf
nginx -t >/dev/null 2>&1 || { nginx -t; err "nginx configuration test failed (old files are in $BACKUP)"; }
systemctl enable -q nginx
systemctl reload nginx 2>/dev/null || systemctl restart nginx
systemctl daemon-reload
/usr/local/sbin/minepanel-geo-update || warn "Country list not updated; the previous one stays in use"
systemctl enable -q --now minepanel-geo-update.timer

# Linux updates (Settings -> Servers -> Linux updates): Debian's unattended-upgrades does the
# installing as root; the panel may only start fixed actions of minepanel-os@.service.
# MSM_AUTO_UPDATES=1 turns automatic updates on now; otherwise they stay off until switched on.
apt-get install -y -qq unattended-upgrades >/dev/null || warn "unattended-upgrades could not be installed"
install -m 755 "$SRC/system/minepanel-os-updates" /usr/local/sbin/minepanel-os-updates
install -m 644 "$SRC/system/minepanel-os@.service" /etc/systemd/system/minepanel-os@.service
install -d /etc/systemd/system/apt-daily-upgrade.service.d
install -m 644 "$SRC/system/minepanel-apt-daily-upgrade.conf" /etc/systemd/system/apt-daily-upgrade.service.d/minepanel.conf
install -m 644 "$SRC/system/52minepanel-unattended" /etc/apt/apt.conf.d/52minepanel-unattended
sed "s/^mcmanager /$APP_USER /" "$SRC/system/minepanel-os.sudoers" > /etc/sudoers.d/minepanel-os.new
chmod 440 /etc/sudoers.d/minepanel-os.new
if visudo -cf /etc/sudoers.d/minepanel-os.new >/dev/null; then mv /etc/sudoers.d/minepanel-os.new /etc/sudoers.d/minepanel-os
else rm -f /etc/sudoers.d/minepanel-os.new; warn "Linux updates sudo rule is invalid; the Settings switch won't work"; fi
systemctl daemon-reload
if [ "${MSM_AUTO_UPDATES:-}" = "1" ]; then /usr/local/sbin/minepanel-os-updates auto-on
elif [ ! -f /etc/apt/apt.conf.d/20auto-upgrades ]; then /usr/local/sbin/minepanel-os-updates auto-off
else /usr/local/sbin/minepanel-os-updates status; fi

# ------------------------------------------------------------------ 5. firewall
log "Restricting the panel's plain-HTTP port $PANEL_PORT to this machine..."
sed "s/dport 8081/dport $PANEL_PORT/; s/port 8081/port $PANEL_PORT/" "$SRC/system/mc-panel-firewall.nft" > /etc/mc-panel-firewall.nft
cp "$SRC/system/mc-panel-firewall.service" /etc/systemd/system/
systemctl daemon-reload
systemctl enable -q mc-panel-firewall
systemctl restart mc-panel-firewall
if command -v ufw >/dev/null 2>&1 && ufw status 2>/dev/null | grep -q "Status: active"; then
    ufw delete allow "$PANEL_PORT/tcp" >/dev/null 2>&1 || true
    ufw allow 80/tcp >/dev/null; ufw allow 443/tcp >/dev/null
    log "UFW: opened 80/443, closed $PANEL_PORT"
elif command -v firewall-cmd >/dev/null 2>&1; then
    firewall-cmd -q --permanent --remove-port="$PANEL_PORT/tcp" || true
    firewall-cmd -q --permanent --add-service=http --add-service=https || true
    firewall-cmd -q --reload || true
fi

# ------------------------------------------------------------------ 6. panel service settings
for unit in mc-web-manager; do
    mkdir -p "/etc/systemd/system/$unit.service.d"
    printf '[Service]\n# Fewer glibc malloc arenas: the same work with less memory held per thread.\nEnvironment=MALLOC_ARENA_MAX=2\n' \
        > "/etc/systemd/system/$unit.service.d/memory.conf"
    # sandbox (keeps sudo working for the panel's own restart/start-on-boot)
    sed "s#/opt/mc-web-manager#$APP_DIR#g" "$SRC/system/$unit-hardening.conf" > "/etc/systemd/system/$unit.service.d/hardening.conf"
done
# leftovers of older versions
systemctl disable --now msm-sh-exec 2>/dev/null || true
rm -f /etc/systemd/system/msm-sh-exec.service /usr/local/bin/msm-sh-exec

# ------------------------------------------------------------------ 7. move off the old helper service
# Minepanel 0.0.94 and older ran schedules, 2FA and the page extras in a
# separate Python service. The panel does all of it now: hand over its saved
# schedules, backup labels and 2FA secrets, then remove it and its account.
if [ "$HELPER_MOVE" = 1 ]; then
    log "Moving schedules, 2FA and backup labels from the old helper service into the panel..."
    systemctl disable --now msm-updater 2>/dev/null || true
    backup "$HELPER_DATA/state.json" "$HELPER_DATA/totp.json" "$HELPER_CREDS"
    if [ -s "$HELPER_DATA/state.json" ] && [ ! -e "$APP_DIR/modpack_schedule.json" ]; then
        install -o "$APP_USER" -g "$APP_USER" -m 600 "$HELPER_DATA/state.json" "$APP_DIR/msm-updater-state.json"
    fi
    if [ -s "$HELPER_DATA/totp.json" ] && [ ! -e "$APP_DIR/totp.json" ]; then
        install -o "$APP_USER" -g "$APP_USER" -m 600 "$HELPER_DATA/totp.json" "$APP_DIR/totp.json"
    fi
    OLD_USER="$(sed -n 's/.*"username": *"\([^"]*\)".*/\1/p' "$HELPER_CREDS" 2>/dev/null | head -1)"
    if [ -n "$OLD_USER" ]; then   # the panel removes this account at its next start
        printf '%s\n' "$OLD_USER" | install -o "$APP_USER" -g "$APP_USER" -m 600 /dev/stdin "$APP_DIR/legacy_system_user"
    fi
    rm -rf "$HELPER_DIR" "$HELPER_DATA" /etc/msm-updater \
           /etc/systemd/system/msm-updater.service /etc/systemd/system/msm-updater.service.d
fi
systemctl daemon-reload

# ------------------------------------------------------------------ 8. restart the panel
if pgrep -u "$APP_USER" -x java >/dev/null; then
    warn "Minecraft servers are running, so the panel was not restarted. Its new service settings apply at its next restart."
else
    systemctl restart mc-web-manager
fi

# ------------------------------------------------------------------ done
sleep 2
for s in nginx mc-web-manager mc-panel-firewall; do
    systemctl is-active --quiet "$s" || warn "$s is not running: journalctl -u $s -n 30"
done
echo ""
echo -e "${BLUE}============================================${NC}"
echo -e "${GREEN}  Minepanel extras installed${NC}"
echo -e "${BLUE}============================================${NC}"
echo ""
echo -e "  Panel:        https://${SERVER_IP}/"
echo -e "  Trust it:     download https://${SERVER_IP}/__msm/minepanel-ca.crt and install it"
echo -e "                as a Trusted Root Certification Authority on your PC"
echo -e "  2FA:          Settings > Profile > Two-factor login"
if [ -s "$APP_DIR/initial_admin_password.txt" ]; then
echo -e "  First login:  admin / password in: sudo cat $APP_DIR/initial_admin_password.txt"
fi
echo -e "  Port $PANEL_PORT:    now only reachable from this machine"
[ -d "$BACKUP" ] && echo -e "  Old configs:  $BACKUP"
echo ""
