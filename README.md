<div align="center">

<img src="takeoutfixer-blood/assets/logo_gphotos_256.png" alt="TakeoutFixer logo" width="84" height="84">

# TakeoutFixer

**Restore original dates, locations, captions, and people tags for Google Photos Takeout exports.**<br>
Clean, private, offline — zero uploads, zero accounts, zero subscriptions.

[Download](https://github.com/tejasbhor/TakeoutFixer/releases/latest) &nbsp;·&nbsp; [Takeout Guide](#exporting-from-google-photos) &nbsp;·&nbsp; [CLI & Agents](#headless-cli--ai-agents) &nbsp;·&nbsp; [Architecture](docs/architecture.md) &nbsp;·&nbsp; [Support](#support-the-project)

<p>
  <a href="https://github.com/tejasbhor/TakeoutFixer/actions/workflows/ci.yml"><img src="https://github.com/tejasbhor/TakeoutFixer/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/tejasbhor/TakeoutFixer/releases/latest"><img src="https://img.shields.io/github/v/release/tejasbhor/TakeoutFixer?label=release" alt="Latest release"></a>
  <a href="https://github.com/tejasbhor/TakeoutFixer/releases/latest"><img src="https://img.shields.io/badge/platform-Windows%2011-0078D4?logo=windows11&logoColor=white" alt="Windows 11"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License"></a>
  <a href="https://github.com/sponsors/tejasbhor"><img src="https://img.shields.io/badge/sponsor-GitHub%20Sponsors-ea4aaa?logo=githubsponsors&logoColor=white" alt="Sponsor on GitHub"></a>
</p>

</div>

<a name="demo"><img src="docs/demo.webp" alt="TakeoutFixer restoring original photo dates from Google Takeout"></a>

<p align="center">
  <a href="https://tejasbhor.github.io/TakeoutFixer/"><img src="docs/watch.svg" width="284" alt="Watch demo with sound · 29 seconds"></a>
</p>

When you export your library with **Google Takeout**, Google strips original capture dates into separate `.json` and `.supplemental-metadata.json` files — leaving every photo stamped with today's download date.

**TakeoutFixer** reads your `.zip` archives directly, matches every photo and video to its original metadata, removes duplicate copies, writes dates, locations, captions, and people tags back inside your JPEGs (with `.xmp` sidecars for other formats), and organizes a clean copy into folders you choose. Your original archives are never modified.

---

## Platforms

Each platform gets its own **native** app — built for that operating system's real file pickers, timestamps, and packaging instead of a bloated web wrapper.

| Platform | Implementation | Status |
| --- | --- | --- |
| **Windows 10/11 (x64)** | Native [Blood](https://github.com/anomalyco/blood) app (Direct3D 12 + DirectWrite) | **Available** — [Download `v1.2.0`](https://github.com/tejasbhor/TakeoutFixer/releases/latest) |
| **macOS (Apple Silicon)** | Native Blood app (Metal + CoreText) | Planned — [`platforms/macos`](platforms/macos/) |
| **Linux (x86-64 / arm64)** | Native Blood app (Flatpak, AppImage, `.deb`, `.rpm`) | Planned — [`platforms/linux`](platforms/linux/) |
| **Android (10–15+)** | Kotlin + Jetpack Compose + Storage Access Framework | Planned — [`platforms/android`](platforms/android/) |

> Looking for the legacy Tauri/Rust `v1.0.2` app? It is preserved on [`archive/tauri-v1.0.2`](https://github.com/tejasbhor/TakeoutFixer/tree/archive/tauri-v1.0.2) and tags `v1.0.0`–`v1.0.2`.

---

## Why TakeoutFixer

- **100% local & private.** No cloud uploads, no analytics, no accounts. TakeoutFixer only reaches the internet if you click **About → Check for Updates**.
- **ZIP-first integrity checks.** Combines multi-part Takeout exports automatically, verifies every entry's CRC32 checksum before unpacking, checks free disk space, and blocks unsafe archive paths.
- **Handles modern Google Takeout formats.** Matches classic `.json`, `.supplemental-metadata.json`, truncated `.supp*.json`, `-edited` variants, counter-repositioned names (`IMG(1).jpg` ↔ `IMG.jpg(1).json`), and Live Photo / RAW+JPEG pairs.
- **Metadata back inside your photos.** Capture date (only when the camera has none), GPS location & altitude, captions (`ImageDescription` + Unicode `XPComment`), people tags (`XPKeywords`), and favorites (5-star rating) from the Takeout JSON are written into each JPEG without re-encoding it; other formats (HEIC, PNG, TIFF, videos) get them — including `Archived` tags — in an `.xmp` sidecar.
- **Real Windows timestamps.** Restores both **Date Created** and **Date Modified** on every exported file, with optional `.xmp` sidecar export for Lightroom or digiKam.
- **Three folder layouts.** Organize **By Year / Month**, **Keep Albums**, or place everything in **One Single Folder**, with a live preview before copying anything.
- **Safe workflow.** Includes **Preview First** (dry run), live 5-stage progress with safe cancellation, persistent **History** with totals and filters, and a **Stable / Beta** update channel.
- **Headless CLI for scripts & AI agents.** One executable powers both the desktop app and a machine-readable `--json` CLI.

---

## Download & Quick Start

1. Download **`TakeoutFixer_Setup_v1.2.0.exe`** (or standalone `TakeoutFixer.exe`) from [Releases](https://github.com/tejasbhor/TakeoutFixer/releases/latest).
2. Verify integrity against `SHA256SUMS.txt` if desired.
3. Launch **TakeoutFixer**, click **Choose ZIP File(s)...** (or **Use Unzipped Folder**), pick a folder layout, and run **Preview First** or **Restore Photos**.
4. Check your restored folder and `takeoutfixer_report.txt` before deleting your original Takeout archives.

---

## Exporting from Google Photos

1. Open [takeout.google.com](https://takeout.google.com) and sign in.
2. Click **Deselect all**, then check **Google Photos**.
3. Scroll down and click **Next step**.
4. Choose **Send download link via email**, **Export once**, **`.zip`**, and **`2 GB`** archive size.
5. Click **Create export** and download **all** `.zip` parts Google emails you.
6. Do **not** unzip them manually — open them directly in TakeoutFixer.

---

## Headless CLI & AI Agents

Passing arguments runs the same `TakeoutFixer.exe` binary headlessly — ideal for automation, PowerShell scripts, and local coding agents (Claude Code, Codex, Antigravity):

```powershell
# Always preview first (no files copied) with structured JSON output
TakeoutFixer.exe "E:\Takeout\takeout-001.zip" "E:\Restored" --by-month --dry-run --json

# Restore copies and original Created/Modified timestamps
TakeoutFixer.exe "E:\Takeout\takeout-001.zip" "E:\Restored" --by-month --json

# Flags: --by-month (default) | --albums | --flat | --dry-run | --write-xmp | --json | --version | --help
```

```json
{
  "ok": true,
  "version": "1.2.0",
  "mode": "by-month",
  "dry_run": false,
  "input": "E:\\Takeout\\takeout-001.zip",
  "output": "E:\\Restored",
  "total_input_files": 154,
  "processed_ok": 151,
  "duplicates_removed": 3,
  "undated_files": 0,
  "unmatched_sidecars": 4,
  "errors": 0,
  "report_path": "E:\\Restored\\takeoutfixer_report.txt"
}
```
*(Emitted as single-line JSON on `stdout` for easy parsing.)*

**Exit codes:** `0` success · `1` runtime, I/O, or archive error · `2` invalid arguments.

A ready-to-use local agent skill is included in [`.agents/skills/takeoutfixer/SKILL.md`](.agents/skills/takeoutfixer/SKILL.md).

---

## Building from Source (Windows 11)

**Prerequisites:** [Blood `0.0.28`](https://github.com/anomalyco/blood/releases/tag/v0.0.28), LLVM (`clang` / `lld-link`), and [Inno Setup 6](https://jrsoftware.org/isinfo.php).

```powershell
# Check, test, build GUI+CLI EXE, embed icon, compile installer, generate SHA256 + update manifest
.\takeoutfixer-blood\scripts\build-windows.ps1
```

Outputs are written to `takeoutfixer-blood\dist\` (`TakeoutFixer.exe`, `TakeoutFixer_Setup_v<version>.exe`, `SHA256SUMS.txt`, and `update-windows-x64.json`). Every push to `main` is verified by [CI](.github/workflows/ci.yml), and every `v*` tag automatically builds and publishes a [GitHub Release](.github/workflows/release.yml).

---

## Repository Layout

```text
takeoutfixer-blood/       Windows 11 native Blood app (GUI + headless CLI)
platforms/                Future macOS, Linux, and Android targets
docs/architecture.md      Shared 5-stage pipeline & platform roadmap
.agents/skills/           Ready-to-use local AI agent skill
.github/                  CI/CD workflows, issue templates, and funding config
```

---

## Support the Project

TakeoutFixer is free, open source, and built independently with no ads, telemetry, or paid tiers.

If it saved your photo library:
- **Star the repository** so other people struggling with Google Takeout can find it.
- **Sponsor development** via [GitHub Sponsors](https://github.com/sponsors/tejasbhor) (supports cross-platform builds for macOS, Linux, and Android, plus Windows code signing).
- **Share feedback or report bugs** on [GitHub Issues](https://github.com/tejasbhor/TakeoutFixer/issues).

---

## Contributing & Security

- Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md).
- For security vulnerabilities, please report privately following [SECURITY.md](SECURITY.md).
- Track changes in [CHANGELOG.md](CHANGELOG.md).

## License

MIT © 2026 [Tejas Bhor](https://github.com/tejasbhor). See [LICENSE](LICENSE).
