# TakeoutFixer

Google Photos can export the original capture date in a separate JSON file. TakeoutFixer matches these files to your photos and videos so you can organize the library by the date each item was taken.

[Download a release](https://github.com/tejasbhor/TakeoutFixer/releases) · [Export guide](#exporting-your-google-photos-library) · [Contribute](CONTRIBUTING.md)

**Before you start** · Keep your original export. Test a copy of a small album in a separate output folder and check the dates and file count before processing the full library.

## Why check the last photo before importing the first?

A ZIP can open normally even when a photo near the end is damaged. TakeoutFixer 1.0.2 [reads each entry to the end](src-tauri/src/pipeline/stage1_validator.rs#L180) so the ZIP reader can check its checksum. It discards the decoded bytes during this pass. Extraction reads them again, which adds time but catches damage before the import starts.

The [regression test](src-tauri/tests/archive_inputs.rs) builds a ZIP with 21 entries, verifies the original, then changes one byte in the last entry. Validation must reject the damaged copy. Passing this check still leaves a separate question of whether each photo matches the right date file.

## Import checks in 1.0.2

In 1.0.2, **Settings → View releases** opens the official downloads page. Install updates manually.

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

## What happens to your files?

1. Select all ZIP parts from the same export, or choose one extracted folder. Check the part count against your download list. Missing parts can leave gaps in your library.
2. Run **Scan & Preview**. Look at the duplicate, undated and unmatched metadata counts before exporting.
3. Choose a new, empty destination. Keep everything together, group by year and month, or preserve albums.
4. Check the exported files in your gallery. Metadata support varies by file type. Some formats use a separate XMP file. Keep that file with the media.

## Desktop downloads

Choose the asset matching the computer you use. [View published installers](https://github.com/tejasbhor/TakeoutFixer/releases/latest).

| System | Package |
| --- | --- |
| Windows x64 | Setup EXE or MSI |
| macOS on Apple silicon | arm64 DMG |
| Linux x86-64 | AppImage, DEB or RPM |

The release workflow targets desktop computers. There is no Android installer or universal Mac package in the current downloads.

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

## Tests and releases

Use Node.js 24 and the Rust toolchain with the Tauri prerequisites installed. From the repository root, run the checks with synthetic fixtures.

```sh
npm ci
node --test tests/validation.test.mjs
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib --tests
```

For a new release, update the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, then refresh both lockfiles. Pushing a new version tag starting with `v` runs the tests and creates draft packages. Check the assets and test installation on each target system before publishing.

## License

Distributed under the MIT License. See `LICENSE` for more information.
