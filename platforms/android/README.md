# TakeoutFixer — Android Target (Native Kotlin + Jetpack Compose)

## Why Separate From Tauri/Desktop
Tauri's mobile bridge broke on Android **Scoped Storage** (Android 10–15+). Building Android natively with **Kotlin + Jetpack Compose + Storage Access Framework (SAF)** avoids permission hacks completely and works directly with Google Play policy.

## Architecture Blueprint
- **UI:** Jetpack Compose (Material 3) mirroring the same calm wizard flow:
  1. Import (`ACTION_OPEN_DOCUMENT` for `.zip` or `ACTION_OPEN_DOCUMENT_TREE` for folder)
  2. Review (`Health Check` or `Repair Library` + 3 organization modes)
  3. Progress (`WorkManager` foreground service so large imports survive screen lock / backgrounding)
  4. Summary (stats + open folder via `DocumentsContract`)
- **ZIP streaming:** `java.util.zip.ZipInputStream` directly over `ContentResolver.openInputStream(uri)` (zero full-file RAM load).
- **Metadata:** `androidx.exifinterface.media.ExifInterface` for JPEG/PNG/HEIF + `MediaStore.Images.Media.DATE_TAKEN` for Gallery sorting.
- **Matching rules:** Follow the shared 8-strategy waterfall in [`docs/architecture.md`](../../docs/architecture.md) (including `.supplemental-metadata.json` and ambiguous-fuzzy safety).
- **Output:** Write directly into user-chosen SAF destination tree or `Pictures/TakeoutFixer/` via `MediaStore`.
