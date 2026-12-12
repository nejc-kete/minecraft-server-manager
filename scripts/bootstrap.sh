#!/bin/bash
#
# Minepanel one-line installer (Debian / Ubuntu):
#
#   curl -fsSL https://raw.githubusercontent.com/nejc-kete/minecraft-server-manager/main/scripts/bootstrap.sh | sudo bash
#
# Downloads the newest release's installer zip, checks it against the SHA-256
# published with it, unpacks it and runs scripts/install.sh.
#
# Options (environment variables, e.g. `| sudo MSM_ALLOW_COUNTRIES="SI" bash`):
#   MC_INSTALL_URL     install from this zip instead of the newest release
#   MC_INSTALL_SHA256  its expected SHA-256 (checked when given)
#   MC_RELEASE_BASE    where the newest release lives (default: GitHub)
#   plus every option of scripts/install.sh, such as MSM_SKIP_EXTRAS,
#   MSM_ALLOW_COUNTRIES and MSM_AUTO_UPDATES.
#
# Everything runs inside main(), so bash has read the whole script before
# anything starts: safe to pipe into bash.

main() {
    set -euo pipefail
    local RED='\033[0;31m' GREEN='\033[0;32m' NC='\033[0m'
    log() { echo -e "${GREEN}[INFO]${NC} $1"; }
    err() { echo -e "${RED}[ERROR]${NC} $1" >&2; exit 1; }

    [ "$EUID" -eq 0 ] || err "Please run as root: curl -fsSL <url>/bootstrap.sh | sudo bash"

    local base="${MC_RELEASE_BASE:-https://github.com/nejc-kete/minecraft-server-manager/releases/latest/download}"
    local url="${MC_INSTALL_URL:-}" want="${MC_INSTALL_SHA256:-}"
    # the default source is GitHub over HTTPS only
    local secure=()
    [ -z "${MC_RELEASE_BASE:-}" ] && secure=(--proto '=https' --tlsv1.2)

    # a minimal system may lack these
    local need=""
    for tool in curl unzip sha256sum; do
        command -v "$tool" >/dev/null 2>&1 || need="$need $tool"
    done
    if [ -n "$need" ]; then
        log "Installing:$need"
        export DEBIAN_FRONTEND=noninteractive
        apt-get update -qq </dev/null
        apt-get install -y -qq curl unzip ca-certificates coreutils </dev/null >/dev/null
    fi

    # not local: the EXIT trap runs after main() has returned
    MINEPANEL_TMP="$(mktemp -d /tmp/minepanel-install.XXXXXX)"
    trap 'rm -rf "$MINEPANEL_TMP"' EXIT
    local tmp="$MINEPANEL_TMP"

    if [ -z "$url" ]; then
        url="$base/minepanel-installer.zip"
        log "Downloading the newest Minepanel installer..."
        curl -fsSL "${secure[@]}" --retry 3 -o "$tmp/minepanel.zip" "$url" \
            || err "Download failed: $url"
        curl -fsSL "${secure[@]}" --retry 3 -o "$tmp/minepanel.zip.sha256" "$url.sha256" \
            || err "Couldn't get the installer's checksum ($url.sha256), so it can't be checked. Nothing was installed."
        want="$(awk '{print $1; exit}' "$tmp/minepanel.zip.sha256")"
        [ -n "$want" ] || err "The installer's checksum file is empty. Nothing was installed."
    else
        log "Downloading $url..."
        curl -fsSL --retry 3 -o "$tmp/minepanel.zip" "$url" || err "Download failed: $url"
    fi
    [ -s "$tmp/minepanel.zip" ] || err "The download is empty."

    if [ -n "$want" ]; then
        local got
        got="$(sha256sum "$tmp/minepanel.zip" | awk '{print $1}')"
        [ "${got,,}" = "${want,,}" ] || err "Checksum mismatch: expected $want, got $got. Nothing was installed."
        log "Checksum OK"
    fi

    log "Unpacking..."
    unzip -qo "$tmp/minepanel.zip" -d "$tmp/pkg" || err "The download isn't a valid zip."
    [ -f "$tmp/pkg/scripts/install.sh" ] || err "scripts/install.sh not found in the installer."

    log "Running the installer..."
    # stdin from /dev/null: with `curl | bash` it is the script itself
    bash "$tmp/pkg/scripts/install.sh" </dev/null
}

main "$@"
