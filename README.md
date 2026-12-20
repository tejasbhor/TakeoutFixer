# TakeoutFixer

Google Photos can export the original capture date in a separate JSON file. TakeoutFixer matches these files to your photos and videos so you can organize the library by the date each item was taken.

[Download a release](https://github.com/tejasbhor/TakeoutFixer/releases) · [Export guide](#exporting-your-google-photos-library) · [Contribute](CONTRIBUTING.md)

**Before you start** · Keep your original export. Test a copy of a small album in a separate output folder and check the dates and file count before processing the full library. Use Settings → View releases to check for new installers. Updates are installed manually.

## Import checks in 1.0.2

The source now reads every ZIP entry before processing. That adds time on large exports. Folder imports also need temporary space for a working copy. Choose a separate, empty destination outside the source library.

Preview checks the files without exporting media or a report. Keep the original export until you have checked the restored dates, file count and any unmatched metadata. These changes are newer than the v1.0.1 installers.

## Exporting Your Google Photos Library

Before using TakeoutFixer, you need to export your library from Google Photos via Google Takeout. Follow the steps below.

**Step 1 — Start an export**

1. Navigate to [takeout.google.com](https://takeout.google.com) and sign in with your Google account.
2. Click **Deselect all** to clear the default selection.
3. Scroll down to **Google Photos** and check the box next to it.

**Step 2 — Configure what to include**

4. Click **All photo albums included** to review album selection. Leave all albums checked to export your full library, or deselect specific albums if you only need a subset.
5. Click **Multiple formats** and verify that all media formats are selected.

**Step 3 — Configure export settings**

6. Scroll to the bottom of the page and click **Next step**.
7. Set the delivery method to **Send download link via email**.
8. Set the frequency to **Export once** (unless you want recurring backups).
9. Set the file type to **.zip** and the archive size to **2 GB** (recommended). Larger sizes may cause browser download failures on big libraries.
10. Click **Create export**.

**Step 4 — Download the archive**

11. Google will email you a download link once the export is ready. Processing time varies from a few minutes to several hours depending on library size.
    > The download link expires after 7 days.
12. Download all `.zip` files from the email link. Large libraries will be split across multiple archives — this is expected.
13. Do **not** extract the archives. TakeoutFixer can process the `.zip` files directly.

You are now ready to open TakeoutFixer and begin processing your export.

---

## Features

- **8-Stage High-Performance Pipeline**: Built in Rust for maximum speed and memory safety.
- **Metadata Matching**: Automatically reconnects Google's detached JSON metadata with original images and videos.
- **EXIF Restoration**: Injects original timestamps, GPS coordinates, and descriptions directly into file headers.
- **Configurable Reorganization**: Supports Flat, Date-based (YYYY/MM), or Album-based folder structures.
- **Scan & Preview Mode**: Analyze library health and metadata integrity without modifying files on disk.
- **Integrity Validation**: Detects corrupt segments and missing archive parts prior to processing.
- **Native UI**: Modern design featuring dark mode and OS-native backdrop effects (Mica/Vibrancy).

---

## Supported Platforms

TakeoutFixer is natively compiled for:

- **Windows**: Full support for Mica effects and Windows Long Paths.
- **macOS**: Native architecture support for Intel and Apple Silicon (Universal) with native vibrancy.
- **Linux**: Distributed via AppImage and Debian packages.
- **Android**: Adaptive mobile interface with high-performance Rust processing core.

---

## Installation & Setup

### For Users

1. Download the latest release for your operating system from the [Releases](https://github.com/tejasbhor/TakeoutFixer/releases) page.
2. **Windows**: Execute the `.exe` installer.
3. **macOS**: Move the application to the `/Applications` directory.
4. **Linux**: Grant execution permissions to the `.AppImage` or install the `.deb` package.

### For Developers

**Prerequisites:**
- [Node.js](https://nodejs.org/) (LTS)
- [Rust](https://rustup.rs/) (Stable)
- [Tauri Dependencies](https://v2.tauri.app/start/prerequisites/)

**Steps:**

1. Clone the repository:
```bash
   git clone https://github.com/tejasbhor/TakeoutFixer.git
   cd TakeoutFixer
```
2. Install dependencies:
```bash
   npm ci
```
3. Run in development mode:
```bash
   npm run tauri dev
```
4. Build for production:
```bash
   npm run tauri build
```

---

## Deployment & CI/CD

This repository utilizes **GitHub Actions** for automated multi-platform builds.

To initiate a release:

1. Update package.json, Cargo.toml, tauri.conf.json and both lockfiles.
2. Push a new semantic version tag:
```bash
   git tag -a v1.0.0 -m "Release v1.0.0"
   git push origin v1.0.0
```
3. The automated pipeline will compile the binaries and generate a draft release.

---

## Design System

The application utilizes a custom design system built with:

- **React 19**
- **Tailwind CSS**
- **Framer Motion** for interface transitions
- **Lucide React** for iconography
- **Mica/Acrylic** backdrop filters

---

## License

Distributed under the MIT License. See `LICENSE` for more information.
