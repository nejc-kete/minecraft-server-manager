#!/bin/bash
#
# Minepanel extras installer
#   HTTPS front end (nginx), browser add-ons, helper service (scheduled
#   modpack updates, 2FA, password rules, cleanup), firewall for the panel port.
#
# Run after the panel itself is installed (scripts/install.sh):
#   sudo bash scripts/install-extras.sh            install or update
#   sudo bash scripts/install-extras.sh --uninstall
#
# Safe to run again: existing certificates, the helper's login and 2FA data
# are kept; replaced config files are backed up first.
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
    log "Done. Kept: $SSL_DIR (certificates), $HELPER_DATA (2FA, schedules), $HELPER_CREDS."
    log "The panel is reachable again on http://<server>:$PANEL_PORT once you open that port."
    exit 0
fi

# ------------------------------------------------------------------ checks
[ -d "$SRC/web" ] && [ -f "$SRC/msm-updater/updater.py" ] || err "extras/ folder not found next to scripts/ ($SRC)"
systemctl cat mc-web-manager >/dev/null 2>&1 || err "The panel (mc-web-manager) is not installed. Run scripts/install.sh first."
id "$APP_USER" >/dev/null 2>&1 || err "User $APP_USER not found. Run scripts/install.sh first."
log "=== Minepanel extras installer ==="
log "Panel port: $PANEL_PORT (will be reachable only through HTTPS)"

# ------------------------------------------------------------------ 1. packages
log "Installing packages (nginx, python3, nftables, openssl)..."
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq nginx python3 nftables openssl curl >/dev/null
apt-get clean 2>/dev/null || true   # drop the downloaded .deb files

# ------------------------------------------------------------------ 2. browser add-ons
log "Installing browser add-ons to $WEB_DIR..."
mkdir -p "$WEB_DIR/vendor"
cp "$SRC"/web/*.js "$WEB_DIR/"
cp "$SRC"/web/vendor/*.js "$WEB_DIR/vendor/"
chmod -R a+rX "$WEB_DIR"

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

# ------------------------------------------------------------------ 6. helper service
log "Installing the helper service..."
install -d -m 755 "$HELPER_DIR"
sed "s#http://127\.0\.0\.1:8081#http://127.0.0.1:$PANEL_PORT#" "$SRC/msm-updater/updater.py" > "$HELPER_DIR/updater.py"
chmod 755 "$HELPER_DIR/updater.py"
install -d -m 700 -o "$APP_USER" -g "$APP_USER" "$HELPER_DATA"
install -d -m 755 /etc/msm-updater
cp "$SRC/msm-updater/msm-updater.service" /etc/systemd/system/
for unit in msm-updater mc-web-manager; do
    mkdir -p "/etc/systemd/system/$unit.service.d"
    printf '[Service]\n# Fewer glibc malloc arenas: the same work with less memory held per thread.\nEnvironment=MALLOC_ARENA_MAX=2\n' \
        > "/etc/systemd/system/$unit.service.d/memory.conf"
    # sandbox (the panel's version keeps sudo working for its own restart/start-on-boot)
    sed "s#/opt/mc-web-manager#$APP_DIR#g" "$SRC/system/$unit-hardening.conf" > "/etc/systemd/system/$unit.service.d/hardening.conf"
done
# the old separate .sh fixer is now part of the helper
systemctl disable --now msm-sh-exec 2>/dev/null || true
rm -f /etc/systemd/system/msm-sh-exec.service /usr/local/bin/msm-sh-exec
systemctl daemon-reload

# The helper signs in to the panel with its own admin account ("auto-updater").
panel_login_ok() {   # credentials file works?
    [ -s "$HELPER_CREDS" ] || return 1
    python3 -I - "$HELPER_CREDS" "$PANEL_PORT" <<'PY' >/dev/null 2>&1
import json, sys, urllib.request
c = json.load(open(sys.argv[1]))
r = urllib.request.Request('http://127.0.0.1:%s/login' % sys.argv[2], data=json.dumps({'username': c['username'], 'password': c['password']}).encode(), headers={'Content-Type': 'application/json'})
sys.exit(0 if json.load(urllib.request.urlopen(r, timeout=10)).get('token') else 1)
PY
}
if panel_login_ok; then
    log "Keeping the helper's existing panel account."
else
    ADMIN_USER="${MSM_ADMIN_USER:-admin}"
    ADMIN_PASS="${MSM_ADMIN_PASS:-}"
    if [ -z "$ADMIN_PASS" ] && [ -s "$APP_DIR/initial_admin_password.txt" ]; then
        ADMIN_PASS="$(tr -d '\r\n' < "$APP_DIR/initial_admin_password.txt")"
    fi
    if [ -z "$ADMIN_PASS" ] && [ -r /dev/tty ]; then
        echo -n "Panel admin username [$ADMIN_USER]: " > /dev/tty; read -r u < /dev/tty || true; ADMIN_USER="${u:-$ADMIN_USER}"
        echo -n "Password for $ADMIN_USER (not shown): " > /dev/tty; read -rs ADMIN_PASS < /dev/tty || true; echo > /dev/tty
    fi
    [ -n "$ADMIN_PASS" ] || err "Need a panel admin login to create the helper account. Run again with MSM_ADMIN_USER=... MSM_ADMIN_PASS=..."
    log "Creating the helper's panel account (auto-updater)..."
    MSM_ADMIN_USER="$ADMIN_USER" MSM_ADMIN_PASS="$ADMIN_PASS" python3 -I - "$HELPER_CREDS" "$PANEL_PORT" <<'PY'
import json, os, secrets, sys, urllib.request, urllib.error
creds, port = sys.argv[1], sys.argv[2]
base = 'http://127.0.0.1:%s' % port
def call(method, path, body=None, token=None):
    h = {'Content-Type': 'application/json'}
    if token: h['Authorization'] = 'Bearer ' + token
    r = urllib.request.Request(base + path, data=json.dumps(body).encode() if body is not None else None, headers=h, method=method)
    with urllib.request.urlopen(r, timeout=15) as x:
        return json.load(x)
try:
    tok = call('POST', '/login', {'username': os.environ['MSM_ADMIN_USER'], 'password': os.environ['MSM_ADMIN_PASS']})['token']
except urllib.error.HTTPError:
    sys.exit('Panel login failed: wrong admin username or password')
pw = secrets.token_urlsafe(24)
users = [u['username'] for u in call('GET', '/settings/users', token=tok).get('users', [])]
if 'auto-updater' in users:
    call('POST', '/settings/users/auto-updater/password', {'password': pw}, tok)
    call('POST', '/settings/users/auto-updater/role', {'permission_level': 'admin'}, tok)
else:
    call('POST', '/settings/users', {'username': 'auto-updater', 'password': pw, 'permission_level': 'admin'}, tok)
fd = os.open(creds, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
with os.fdopen(fd, 'w') as f:
    json.dump({'username': 'auto-updater', 'password': pw}, f)
PY
    unset ADMIN_PASS MSM_ADMIN_PASS
fi
chown "$APP_USER:$APP_USER" "$HELPER_CREDS"; chmod 600 "$HELPER_CREDS"
systemctl enable -q msm-updater
systemctl restart msm-updater

# ------------------------------------------------------------------ 7. panel memory setting
if pgrep -u "$APP_USER" -x java >/dev/null; then
    warn "Minecraft servers are running, so the panel was not restarted. Its lower-memory setting applies at its next restart."
else
    systemctl restart mc-web-manager
fi

# ------------------------------------------------------------------ 8. 1 GB modpack fix for the v0.0.84 binary
BIN="$APP_DIR/mc-web-manager"
if [ -f "$BIN" ] && [ "$(sha256sum "$BIN" | cut -d' ' -f1)" = "3b0557b812a728d03ea1a653c03f4996c2f5596a8727bc28ef17c80ee980178c" ]; then
    if ! pgrep -u "$APP_USER" -x java >/dev/null; then
        log "Applying the 1 GB modpack fix to the v0.0.84 panel binary..."
        cp -a "$BIN" "$BIN.orig-0.0.84"
        python3 -I - "$BIN" <<'PY'
import sys
p = sys.argv[1]; off = 4115816
d = bytearray(open(p, 'rb').read())
assert d[off:off + 7] == bytes.fromhex('4981fe00000040'), 'unexpected bytes, not patching'
d[off:off + 7] = bytes.fromhex('4981feffffffff')
open(p + '.new', 'wb').write(d)
PY
        chmod --reference="$BIN" "$BIN.new"; chown --reference="$BIN" "$BIN.new"; mv "$BIN.new" "$BIN"
        systemctl restart mc-web-manager
    else
        warn "Skipped the 1 GB modpack fix while Minecraft servers run. Run this installer again later."
    fi
fi

# ------------------------------------------------------------------ done
sleep 2
for s in nginx mc-web-manager msm-updater mc-panel-firewall; do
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
