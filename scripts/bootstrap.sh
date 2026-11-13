#!/bin/bash
#
# One-line installer for Minecraft Server Manager
# Usage: curl -fsSL <URL>/bootstrap.sh | sudo bash
#        or: wget -qO- <URL>/bootstrap.sh | sudo bash
#
set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log()  { echo -e "${GREEN}[INFO]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
err()  { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

if [ "$EUID" -ne 0 ]; then
    err "Please run as root: curl -fsSL <URL>/bootstrap.sh | sudo bash"
fi

# Download URL (override with env var)
DOWNLOAD_URL="${MC_INSTALL_URL:-}"
TMP_DIR="/tmp/mc-installer-$$"
mkdir -p "$TMP_DIR"

# If no URL provided, check local files
if [ -z "$DOWNLOAD_URL" ]; then
    # Check if zip exists in current directory
    ZIP_FILE=$(ls ./*.zip 2>/dev/null | head -1 || true)
    if [ -n "$ZIP_FILE" ]; then
        log "Found local zip: $ZIP_FILE"
        cp "$ZIP_FILE" "$TMP_DIR/mc.zip"
    else
        err "No download URL or local zip found.\nUsage: MC_INSTALL_URL=https://your-url/9.0.zip curl -fsSL <bootstrap-url> | sudo bash\nOr run from a directory containing the zip file."
    fi
else
    log "Downloading from $DOWNLOAD_URL..."
    if command -v curl &>/dev/null; then
        curl -fsSL "$DOWNLOAD_URL" -o "$TMP_DIR/mc.zip"
    elif command -v wget &>/dev/null; then
        wget -q "$DOWNLOAD_URL" -O "$TMP_DIR/mc.zip"
    else
        err "Neither curl nor wget found."
    fi
fi

# Verify download
if [ ! -f "$TMP_DIR/mc.zip" ] || [ ! -s "$TMP_DIR/mc.zip" ]; then
    err "Download failed or file is empty."
fi

log "Extracting..."
cd "$TMP_DIR"
unzip -qo mc.zip -d extract 2>/dev/null || { mkdir -p extract; unzip -qo mc.zip -d extract; }

# Find install.sh
INSTALL_SCRIPT=$(find extract -name "install.sh" -type f | head -1)
if [ -z "$INSTALL_SCRIPT" ]; then
    err "install.sh not found in archive."
fi

log "Running installer..."
chmod +x "$INSTALL_SCRIPT"
bash "$INSTALL_SCRIPT"

# Cleanup
rm -rf "$TMP_DIR"
log "Installation complete!"
