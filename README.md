# TakeoutFixer

Restore original capture dates, clean duplicates, and organize photos & videos exported from Google Photos (Google Takeout) — **100% locally and privately**.

[![CI](https://github.com/tejasbhor/TakeoutFixer/actions/workflows/ci.yml/badge.svg)](https://github.com/tejasbhor/TakeoutFixer/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/tejasbhor/TakeoutFixer)](https://github.com/tejasbhor/TakeoutFixer/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Looking for the legacy Tauri/Rust `v1.0.2` app?**  
> It is permanently preserved on the [`archive/tauri-v1.0.2`](https://github.com/tejasbhor/TakeoutFixer/tree/archive/tauri-v1.0.2) branch and tags [`v1.0.0`](https://github.com/tejasbhor/TakeoutFixer/releases/tag/v1.0.0), [`v1.0.1`](https://github.com/tejasbhor/TakeoutFixer/releases/tag/v1.0.1), and `v1.0.2`.

---

## Features (Windows 11 — Native Blood `v1.1.0`)

- **100% Private & Local** — zero uploads, zero telemetry, zero accounts. Originals are never modified.
- **ZIP-First Safety** — checks archive integrity (full CRC32 pass), combines multi-part exports automatically, blocks zip-slip / unsafe paths, and checks free disk space before unpacking.
- **Accurate Date Matching** — handles `.supplemental-metadata.json` and truncated Google Takeout sidecar filenames, restores real Windows `Created` & `Modified` timestamps, and optionally writes `.xmp` sidecars.
- **Clean Organization** — choose **By Year / Month**, **Keep Albums**, or **One Single Folder**, with live example paths and **Preview First** mode.
- **Live Progress & Cancel** — real-time 5-stage progress bar with per-file counter and safe cancellation.
- **Persistent History & Settings** — past runs, KPI totals, filters (`All` / `Restored` / `Previews`), and preferences saved locally in `%LOCALAPPDATA%\TakeoutFixer\`.
- **Update Channel** — check GitHub Releases manually (**About → Check for Updates**) on either **Stable** or **Beta**. Stays offline until you click.
- **Headless CLI for Agents & Scripts** — machine-readable `--json` output, `--dry-run`, and clean exit codes for Claude Code, Codex, Antigravity, and PowerShell automation.

---

## Quick Start (Desktop App)

1. Download **`TakeoutFixer_Setup_v1.1.0.exe`** from [Releases](https://github.com/tejasbhor/TakeoutFixer/releases/latest) (verify with `SHA256SUMS.txt` if desired).
2. Run the installer and open **TakeoutFixer**.
3. Click **Choose ZIP File(s)...** (or **Use Unzipped Folder**), pick your layout, and click **Preview First** or **Restore Photos**.

---

## Headless CLI & Local AI Agents (Claude Code, Codex, Antigravity)

The same `TakeoutFixer.exe` binary runs headless whenever arguments are passed:

```powershell
# Show help or version
TakeoutFixer.exe --help
TakeoutFixer.exe --version

# 1. Always preview first (no files copied) with machine-readable JSON
TakeoutFixer.exe "E:\Takeout\takeout-001.zip" "E:\Restored" --by-month --dry-run --json

# 2. Restore photos + restore NTFS Created/Modified timestamps
TakeoutFixer.exe "E:\Takeout\takeout-001.zip" "E:\Restored" --by-month --json

# Options: --by-month (default) | --albums | --flat | --dry-run | --write-xmp | --json
```

**JSON output contract (`--json`):**

```json
{"ok":true,"version":"1.1.0","mode":"by-month","dry_run":false,"input":"E:\\Takeout\\takeout-001.zip","output":"E:\\Restored","total_input_files":154,"processed_ok":151,"duplicates_removed":3,"undated_files":0,"unmatched_sidecars":4,"errors":0,"report_path":"E:\\Restored\\takeoutfixer_report.txt"}
```

**Exit codes:** `0` = success · `1` = runtime / I/O / archive error · `2` = invalid arguments.

A ready-to-use agent skill is included at [`.agents/skills/takeoutfixer/SKILL.md`](.agents/skills/takeoutfixer/SKILL.md).

---

## Exporting Your Google Photos Library

1. Go to [takeout.google.com](https://takeout.google.com) → **Deselect all** → check **Google Photos**.
2. Click **Next step** → **Export once** → **`.zip`** → **`2 GB`** archive size → **Create export**.
3. Download all `.zip` parts (do **not** extract them manually) and open them in TakeoutFixer.

---

## Building from Source (Windows 11)

**Prerequisites:** [Blood `0.0.28`](https://github.com/anomalyco/blood/releases/tag/v0.0.28), LLVM (`clang` / `lld-link`), and [Inno Setup 6](https://jrsoftware.org/isinfo.php).

```powershell
# Single command: check, test, build GUI+CLI EXE, embed icon, compile installer, generate SHA256 + update manifest
.\takeoutfixer-blood\scripts\build-windows.ps1
```

Outputs are written to `takeoutfixer-blood\dist\` (gitignored):
- `TakeoutFixer.exe` (standalone GUI + headless CLI)
- `TakeoutFixer_Setup_v<version>.exe` (Inno Setup installer)
- `SHA256SUMS.txt`
- `update-windows-x64.json`

---

## Release Process (CI/CD)

1. Bump version in `takeoutfixer-blood/package.blood`, `takeoutfixer-blood/ui_app.blood`, and `takeoutfixer-blood/TakeoutFixer.iss`.
2. Update `CHANGELOG.md` and commit using Conventional Commits.
3. Tag and push:
   ```powershell
   git tag -a v1.1.0 -m "Release v1.1.0"
   git push origin main v1.1.0
   ```
4. GitHub Actions ([`.github/workflows/release.yml`](.github/workflows/release.yml)) automatically runs checks, tests, builds, packages the installer, generates `SHA256SUMS.txt` + `update-windows-x64.json`, and publishes the GitHub Release — making it immediately discoverable via **About → Check for Updates**.

---

## Repository Structure

```text
takeoutfixer-blood/          Active Windows 11 native Blood application
  main.blood                 Entry point (GUI + agent-friendly headless CLI)
  ui_app.blood               Restore, History, Settings, About & Update checker
  archive.blood / safety.blood  ZIP CRC32 validation & path-traversal defenses
  matcher.blood / parser.blood  Google Takeout JSON matching & date resolution
  pipeline.blood / output.blood Processing pipeline, XMP & plain-English reports
  scripts/build-windows.ps1  Reproducible check/test/build/package script
platforms/                   Future Linux, macOS, and Android scaffolds
.agents/skills/takeoutfixer/ Local AI agent skill for headless CLI usage
.github/workflows/           CI (ci.yml) and automated Releases (release.yml)
```

---

## License

MIT © 2026 [Tejas Bhor](https://github.com/tejasbhor). See [LICENSE](LICENSE).
