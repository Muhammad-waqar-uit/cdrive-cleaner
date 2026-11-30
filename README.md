# C Drive Cleaner

A Rust-based utility for cleaning the Windows C: drive safely and efficiently.

## Overview

**C Drive Cleaner** is a console and tray-icon application that helps you free up space on your Windows C: drive by removing caches, temporary files, and other safe-to-delete artifacts. It includes:

- **Diagnose** – Scan C: and list top-level folders and AppData subfolders by size
- **Safe Cleanup** – Clear npm, pnpm, pip caches, TEMP, and Gradle caches
- **Aggressive Cleanup** – Disable hibernation (removes `hiberfil.sys`), clean the Windows component store, run Disk Cleanup
- **Windows Reset** – Reset Update components, clear restore points, run `sfc /scannow`, go back to previous Windows version
- **Dry-run mode** – Preview every command before it executes (toggle from the menu or CLI)
- **Tray icon** (optional) – System-tray edition with the same features, runs in the background

## Build Requirements

- Rust 1.100.1 or newer (stable channel)
- `rustc` and `cargo` (the console build uses `rustc` directly; the tray build also uses `rustc` only — no `cargo` needed)

## Quick Start

### Console edition

```bash
# Build
rustc --edition 2021 -o cdrive_cleaner.exe src/main.rs

# Run
cdrive_cleaner.exe
```

### Tray-icon edition

```bash
# Build
rustc --edition 2021 -O -o cdrive_cleaner_tray.exe src/tray.rs

# Run
cdrive_cleaner_tray.exe
#   • Right-click the tray icon for the menu
#   • Or left-click to focus (default Windows behavior)
```

### Run from PowerShell (recommended)

Both editions accept PowerShell-style command-line overrides:

```powershell
# Toggle dry-run from the command line (the menu item also toggles it)
# The tray edition reads an env var; the console reads from its internal flag.
# DRY_RUN=1 cdrive_cleaner_tray.exe
```

## Features

| Feature | Console | Tray |
|---|---|---|
| Diagnose C: drive folder sizes | ✅ | ✅ |
| Safe cleanup (npm, pnpm, pip, TEMP, Gradle) | ✅ | ✅ |
| Aggressive cleanup (hiberfil, component store, Disk Cleanup) | ✅ | ✅ |
| Dry-run mode (show commands, don't execute) | ✅ | ✅ (menu-toggle) |
| Windows Reset (Update components, restore points, sfc) | ✅ | ✅ |
| Exit / about dialogs | ✅ | ✅ |

## How It Works

All cleanup commands invoke **PowerShell** from Rust via `std::process::Command`, using the `SilentlyContinue` error‑handling pattern from the original cleanup playbook:

```
$ErrorActionPreference='SilentlyContinue'
```

The app prints each PowerShell command to the console before executing it, so you can see exactly what will be deleted (the "dry-run" transparency). When dry-run is ON, the commands are listed but not run.

## License

MIT — feel free to use, modify, and redistribute.

## Related

- Original cleanup playbook: `c-drive-cleanup-playbook.md`
- PowerShell diagnostics script: `diagnose.ps1`
- Safe‑cleanup script: `safe_cleanup.ps1`