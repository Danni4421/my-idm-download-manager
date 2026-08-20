#!/usr/bin/env bash
set -e

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="$HOME/.local/bin"
SYSTEMD_DIR="$HOME/.config/systemd/user"

mkdir -p "$BIN_DIR"
mkdir -p "$SYSTEMD_DIR"

echo "[IDM] Building release binary..."
cargo build --release --manifest-path "$DIR/Cargo.toml"

echo "[IDM] Stopping existing background service if running..."
systemctl --user stop idm.service 2>/dev/null || true

echo "[IDM] Installing executable to $BIN_DIR/idm..."
cp "$DIR/target/release/idm-download-manager" "$BIN_DIR/idm"
chmod +x "$BIN_DIR/idm"

echo "[IDM] Setting up systemd background service..."
cat <<EOF > "$SYSTEMD_DIR/idm.service"
[Unit]
Description=IDM Download Manager Auto-Categorizer
After=network.target

[Service]
ExecStart=$BIN_DIR/idm activate
Restart=always
RestartSec=3

[Install]
WantedBy=default.target
EOF

systemctl --user daemon-reload
systemctl --user enable --now idm.service

echo "[IDM] Installed & systemd service activated!"
echo "[IDM] Files downloaded to ~/Downloads will automatically be categorized."
