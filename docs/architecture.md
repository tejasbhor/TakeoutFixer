# Architecture

TakeoutFixer uses a **native-per-platform** strategy: each operating system gets an app built for its real file pickers, timestamp APIs, and packaging ecosystem rather than a heavy cross-platform web wrapper.

## Core Pipeline (Shared Contract)

Every platform implementation follows the same five-stage safety pipeline:

1. **Validate Before Importing**
   - Automatically combines multi-part Takeout exports (`takeout-*-001.zip`, `002`, `003`, …).
   - Verifies CRC32 checksums on **every** ZIP entry through EOF before extraction to catch trailing corruption.
   - Blocks zip-slip traversal (`..`), absolute paths, control/bidi characters, NTFS Alternate Data Streams (`:`), and Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM0–9`, `LPT0–9`).
   - Checks free disk space before unpacking multi-GB archives.
2. **Isolated Workspace**
   - Unpacks into a separate temporary workspace outside both source and destination folders.
   - Never mutates or deletes the user's original `.zip` archives or source folder.
   - Cleans up temporary files automatically on completion (configurable in Settings).
3. **Index & Deduplicate**
   - Classifies photos, videos, RAW files, and Google JSON sidecars while skipping OS junk (`.DS_Store`, `Thumbs.db`, `desktop.ini`).
   - Deduplicates by content hash while preserving album memberships.
4. **Match & Parse Dates**
   - Matches classic `.json`, modern `.supplemental-metadata.json`, and truncated `.supp*.json` sidecars.
   - Uses an 8-strategy waterfall (exact with ext, exact without ext, truncated prefix, `-edited` variants, counter repositioning like `IMG(1).jpg` ↔ `IMG.jpg(1).json`, fuzzy match with ambiguous ties left unassigned, Live Photo / RAW+JPEG siblings, and JSON `title`).
   - Normalizes seconds/milliseconds timestamps, strips HTML from descriptions, reads `geoDataExif` fallbacks, and extracts `people` tags.
5. **Save & Report**
   - Writes clean copies in **By Year / Month**, **Keep Albums**, or **One Single Folder** mode.
   - Restores native OS timestamps (`Created` & `Modified` on Windows; `birthtime`/`mtime` planned on macOS & Linux) and optionally emits strict ISO-8601 `.xmp` sidecars.
   - Generates a plain-English summary report (`takeoutfixer_report.txt`).
   - Supports **Preview First** (`--dry-run`) with zero writes to the destination folder.

## Platform Roadmap

| Platform | Stack | Timestamp Strategy | Packaging | Status |
| --- | --- | --- | --- | --- |
| **Windows 10/11 (x64)** | Blood `0.0.28` + Direct3D 12 / DirectWrite (`takeoutfixer-blood/`) | NTFS `CreationTime` & `LastWriteTime` + optional `.xmp` | Standalone `.exe` + Inno Setup installer | **Available (`v1.1.0`)** |
| **macOS (Apple Silicon)** | Blood `pkg/ui` (Metal + CoreText + AppKit) (`platforms/macos/`) | `setattrlist` birthtime + `mtime` + optional `.xmp` | Signed `.app` / `.dmg` | Planned |
| **Linux (x86-64 / arm64)** | Blood core + `pkg/ui` / GTK (`platforms/linux/`) | `utimensat` `mtime` + optional `.xmp` | Flatpak, AppImage, `.deb`, `.rpm` | Planned |
| **Android (10–15+)** | Kotlin + Jetpack Compose + SAF (`platforms/android/`) | `ExifInterface` + `MediaStore.DATE_TAKEN` | `.apk` / `.aab` | Planned |

## Design Principles

- **Privacy by default:** zero uploads, zero telemetry, zero accounts. Network requests happen only when the user clicks **Check for Updates**.
- **Plain-English UX:** clear, everyday language throughout the app and reports.
- **Automation-friendly:** one binary serves both the desktop GUI and the headless `--json` CLI for scripts and local AI agents.
