---
name: takeoutfixer
description: Run TakeoutFixer headlessly on Windows to safely preview and restore original photo/video dates from Google Photos Takeout ZIP archives or folders. Always previews with --dry-run --json before copying files.
---

# TakeoutFixer Headless Skill

Use this skill when the user asks you to fix, organize, deduplicate, or restore dates for a Google Photos Takeout export using TakeoutFixer.

## Safety Rules
1. **Never modify or delete** the user's original Google Takeout `.zip` file(s) or extracted source folder.
2. **Always preview first** with `--dry-run --json` and report the counts (`processed_ok`, `duplicates_removed`, `undated_files`, `unmatched_sidecars`) to the user before running the real restore (unless they explicitly asked to run immediately).
3. Always choose a **separate destination folder** outside the source folder.

## Commands
Locate `TakeoutFixer.exe` (installed in `%LOCALAPPDATA%\Programs\TakeoutFixer\TakeoutFixer.exe` or `takeoutfixer-blood\dist\TakeoutFixer.exe`).

```powershell
# Step 1: Preview (no files copied)
& $exe "<source>" "<destination>" --by-month --dry-run --json

# Step 2: Restore (copies files + restores NTFS Created & Modified timestamps)
& $exe "<source>" "<destination>" --by-month --json
```

### Layout Modes
- `--by-month` — `YYYY\MM - MonthName\` (default)
- `--albums` — keeps Google album folders
- `--flat` — all photos together in one single folder

### Optional Flags
- `--write-xmp` — also write companion `.xmp` sidecar files (off by default)
- `--version` — check installed version
- `--help` — list all options

### Interpreting Output (`--json`)
- Check `ok == true` and exit code `0`.
- Report `processed_ok`, `duplicates_removed`, `undated_files`, `unmatched_sidecars`, and `report_path`.
- Exit code `1` = runtime, disk, or corrupted ZIP error; exit code `2` = invalid arguments or overlapping source/output path.
