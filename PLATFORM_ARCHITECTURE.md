# TakeoutFixer — Per-Platform Architecture Specification

Each platform gets its own **native, platform-appropriate** app leveraging the OS's real capabilities instead of forcing one lowest-common-denominator wrapper everywhere.

## Shared Pipeline Contract (All Platforms Must Pass)
Every platform implementation must satisfy these identical rules:

1. **Stage 1 — Validate Before Importing**
   - Expand sibling Takeout parts (`takeout-*-001.zip` → `002`, `003`, …) with missing-segment warnings.
   - Verify CRC32 of **every** ZIP entry to EOF before extraction (catch trailing corruption).
   - Reject unsafe paths: `..`, absolute roots, Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1–9`, `LPT1–9`), NTFS Alternate Data Streams (`:`).
2. **Stage 2 — Isolated Workspace**
   - Extract into a separate workspace **outside** both the source and final output directories.
   - Never mutate or delete the user's original ZIP archives or source folders.
   - Clean up temporary extraction folders automatically when finished.
3. **Stage 3–4 — Index & Deduplicate**
   - Classify images, videos, RAW, and JSON sidecars; skip zero-byte/OS junk (`.DS_Store`, `Thumbs.db`, `desktop.ini`).
   - Deduplicate by content hash while preserving album memberships.
4. **Stage 5–6 — Metadata Matching & Parsing**
   - Match **both** classic `.json` and modern **`.supplemental-metadata.json`** (plus truncated `.supp*.json`) variants.
   - Waterfall: exact w/ ext → exact w/o ext → truncated prefix → `-edited` variant → counter reposition `IMG(1).jpg` ↔ `IMG.jpg(1).json` → fuzzy (leave ambiguous ties unassigned!) → Live Photo / RAW+JPEG sibling → JSON `title`.
   - Normalize seconds & milliseconds timestamps; fall back from `photoTakenTime` → `creationTime` → EXIF → filename date → mtime.
   - Fall back from zero/missing `geoData` to `geoDataExif`.
   - Strip HTML tags from `description` and extract `people` names.
5. **Stage 7–8 — Write & Report**
   - Emit strict zero-padded ISO-8601 dates in XMP sidecars (`YYYY-MM-DDTHH:MM:SSZ`).
   - Write native OS timestamps where supported (NTFS `SetFileTime` on Windows, `setattrlist` on macOS, `utimensat` mtime on Linux).
   - Support **Date Line (`YYYY/MM`)**, **Flat**, and **Preserve Albums** output modes.
   - Sanitize platform-forbidden filename characters and trim trailing dots/spaces.
   - Support **Health Check / Preview (Dry Run)** with zero writes to the output folder.
   - Write a plain-text processing report listing processed, duplicate, undated, and orphaned counts.

## Platform Matrix

| Platform | Tech Stack | Native File Picker | Timestamp Strategy | Packaging | Status |
| --- | --- | --- | --- | --- | --- |
| **Windows 10/11 (x64)** | Blood `0.0.28` + Direct3D 12 / DirectWrite (`takeoutfixer-blood/`) | `OpenFileDialog` + COM `IFileOpenDialog` | XMP sidecars (NTFS `SetFileTime` planned) | Portable `WINDOWS_GUI` `.exe` → Inno Setup / MSIX | **Built & verified (`TakeoutFixer_v6.exe`, 24/24 tests + real 249 MB ZIP)** |
| **Linux (x86-64 / arm64)** | Blood `0.0.28` core + GTK4 / `pkg/ui` (Wayland/X11) | XDG Desktop Portal / `zenity` / `kdialog` | XMP sidecars + `utimensat` mtime | Flatpak, AppImage, `.deb`, `.rpm` | Scaffolded (`platforms/linux/`) |
| **macOS (Apple Silicon)** | Blood `0.0.28` + `pkg/ui` (Metal + CoreText) | Native `NSOpenPanel` / `osascript` | XMP sidecars + `setattrlist` birthtime + EXIF | Signed `.app` / `.dmg` | Scaffolded (`platforms/macos/`) |
| **Android (10–15+)** | Kotlin + Jetpack Compose + SAF (`DocumentFile`) | Storage Access Framework (`ACTION_OPEN_DOCUMENT`) | `MediaStore` + EXIF `ExifInterface` | Signed `.aab` / `.apk` | Blueprint (`platforms/android/`) |

## Reference Implementation
- Original Tauri/Rust `v1.0.2` source remains intact at repo root (`src/` + `src-tauri/`).
- Active Blood Windows implementation lives in `takeoutfixer-blood/`.
