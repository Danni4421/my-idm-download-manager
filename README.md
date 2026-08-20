# My IDM GWEH

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform: Linux](https://img.shields.io/badge/Platform-Linux-lightgrey.svg)](https://www.kernel.org/)

A lightweight, daemonized Internet Download Manager built with Rust for Linux environments. It automatically organizes files into categorized subfolders (`Documents/`, `Videos/`, `Music/`, `Archives/`, `Images/`, `Programs/`, `Others/`) as soon as downloads finish from any browser or HTTP client, and features multi-threaded HTTP range downloading.

---

## 🚀 Quick Start

### One-line Installation

Install directly via `curl`:

```bash
curl -fsSL https://raw.githubusercontent.com/user/idm-download-manager/main/install.sh | bash
```

Or clone manually:

```bash
git clone https://github.com/user/idm-download-manager.git
cd idm-download-manager
./install.sh
```

`install.sh` builds the binary, installs `idm` into `~/.local/bin`, and registers a background user `systemd` service (`idm.service`).

---

## 📖 Usage

### CLI Commands

```bash
# Display help and usage
idm

# Configure download directory and default chunk threads
idm config --dir ~/Downloads --chunks 4

# Manually trigger a 1-shot folder reorganization sweep
idm organize

# Download file via multi-threaded chunk downloader & auto-categorize
idm download "https://example.com/file.zip"

# Manually activate watcher daemon in foreground
idm activate
```

### Background Daemon (Systemd)

The background daemon auto-starts on login and categorizes downloads silently:

```bash
# Check daemon status
systemctl --user status idm.service

# Stop / Start daemon
systemctl --user stop idm.service
systemctl --user start idm.service
```

---

## 📁 Directory Structure & Categories

| Category | File Extensions | Target Folder |
| :--- | :--- | :--- |
| **Documents** | `.pdf`, `.doc`, `.docx`, `.txt`, `.epub`, `.pptx`, `.xlsx`, `.csv` | `~/Downloads/Documents/` |
| **Videos** | `.mp4`, `.mkv`, `.avi`, `.mov`, `.webm`, `.flv` | `~/Downloads/Videos/` |
| **Music** | `.mp3`, `.wav`, `.flac`, `.aac`, `.ogg`, `.m4a` | `~/Downloads/Music/` |
| **Archives** | `.zip`, `.tar`, `.gz`, `.7z`, `.rar`, `.bz2`, `.xz` | `~/Downloads/Archives/` |
| **Images** | `.jpg`, `.jpeg`, `.png`, `.gif`, `.svg`, `.webp` | `~/Downloads/Images/` |
| **Programs** | `.deb`, `.rpm`, `.AppImage`, `.sh`, `.bin`, `.exe` | `~/Downloads/Programs/` |
| **Others** | Any uncategorized extensions | `~/Downloads/Others/` |

---

## 🧪 Testing

Run unit tests with Cargo:

```bash
cargo test
```

---

## 📄 License

Distributed under the MIT License.
