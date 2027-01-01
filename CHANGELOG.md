# Changelog

All notable changes to TakeoutFixer are documented here. Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [1.1.0] - 2027-01-01

### Added
- Native Windows 11 desktop app written in **Blood `0.0.28`** (`takeoutfixer-blood/`), replacing the legacy Tauri/Rust app (archived on branch `archive/tauri-v1.0.2`).
- Agent-friendly headless CLI with `--json`, `--write-xmp`, `--version`, `--help`, clean exit codes (`0`/`1`/`2`), and automatic NTFS `Created` & `Modified` timestamp restoration.
- Redesigned **History** screen with 3 equal KPI summary tiles, `All` / `Restored` / `Previews` filter pills, clean 3-line cards, expandable details, timestamps, durations, and inline **Clear History** confirmation.
- New **About** screen with version info, GitHub/Guide/Issues/Releases/Author links, readable in-app **Privacy Policy**, **MIT License**, **Terms & Safety**, and **Third-Party Notices**.
- GitHub Releases update checker with **Stable** / **Beta** channel selector (off by default for strict zero-network privacy until clicked).
- Automatic local persistence for Settings and History in `%LOCALAPPDATA%\TakeoutFixer\`.
- Safe **Cancel** button during active restores and disk-space pre-check before unpacking ZIPs.
- Reproducible Windows build & packaging script (`takeoutfixer-blood/scripts/build-windows.ps1`), CI workflow (`.github/workflows/ci.yml`), and automated release workflow (`.github/workflows/release.yml`) generating `SHA256SUMS.txt` and `update-windows-x64.json`.
- Local AI agent skill at `.agents/skills/takeoutfixer/SKILL.md` and `AGENTS.md`.

### Changed
- Rewrote all UI and report copy in plain English, removing technical jargon.
- Embedded a 6-size (`16`–`256` px) 4-color icon directly into `TakeoutFixer.exe` PE resources so the title bar and taskbar match the installer.
- Unified app version to `1.1.0` across `package.blood`, `ui_app.blood`, and `TakeoutFixer.iss` (now bundling `LICENSE`, publisher metadata, and `CloseApplications=yes`).

### Fixed
- Retrying a failed **Preview** now stays in Preview mode instead of starting a file copy.
- Opening a moved/deleted output folder or report now shows a clear message instead of failing silently.
- Fixed environment inheritance for Windows timestamp restoration, clipboard copy, and workspace cleanup helpers.

## [1.0.2] - 2026-12-20 *(archived on `archive/tauri-v1.0.2`)*
- Full ZIP entry CRC32 verification before import and separate-output validation in legacy Tauri/Rust app.

## [1.0.1] - 2026-05-20 *(archived)*
- Published Tauri/Rust desktop installers.

## [1.0.0] - 2026-03-17 *(archived)*
- Initial Tauri/Rust release.
