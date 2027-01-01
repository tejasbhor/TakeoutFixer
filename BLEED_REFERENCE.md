# Bleed Reference & Adoption Plan for TakeoutFixer

Cloned **[anomalyco/bleed](https://github.com/anomalyco/bleed)** into [d:\Takeoutfixer\bleed](file:///d:/Takeoutfixer/bleed) (~88% Blood, ~285k lines — built by Anomaly, the creators of Blood).

## What Bleed Is
- A cross-platform design, photo-editing, shader, and code editor written in **Blood**.
- Ships **WebAssembly** (browser) and **native alpha desktop builds** for macOS (arm64), Windows (x64), and Linux (x64).
- Keeps files 100% local (no accounts, no telemetry), includes a CLI (`bleed`), and exports **Blood UI code** directly from designs (`Code` mode).

## High-Value Modules We Can Borrow for TakeoutFixer

| Bleed Path | What It Does | How TakeoutFixer Benefits |
| --- | --- | --- |
| `bleed/pkg/tiff_ifd/` | Pure Blood TIFF/EXIF IFD parser | Foundation for reading & writing **real embedded JPEG/TIFF EXIF dates** in Blood (no external `exiftool`!) |
| `bleed/pkg/path_safe/` | Battle-tested safe path handling | Replace/strengthen our custom `is_safe_entry_path` & `sanitize_segment` guards |
| `bleed/pkg/fs_guard/` | Safe filesystem access boundaries | Enforce strict isolation so TakeoutFixer can never accidentally touch files outside chosen folders |
| `bleed/pkg/limits/` | Explicit safety bounds / caps | Prevent memory exhaustion / ZIP-bomb DoS on huge archives |
| `bleed/pkg/uikit/` (`bars.blood`, `controls.blood`, `kit.blood`, `overlays.blood`) | Anomaly's own production Blood UI kit | Reference implementation for full-width nav items, uniform controls, real floating overlays, and crisp layout symmetry |
| `bleed/skills/bleed-design/SKILL.md` | Bleed's design system rules | Design tokens, spacing rhythm, and automated layout critique patterns |
| `bleed/scripts/package-desktop.ps1` | Official Blood Windows x64 packaging | Reference for bundling VC++ redistributable CRT DLLs & verifying clean-machine launches |

## Key Windows Packaging Lesson from Bleed
Bleed's `scripts/package-desktop.ps1` explicitly checks & bundles **x64 `Microsoft.VC*.CRT` redistributables** alongside `dxcompiler.dll` / `dxil.dll` when distributing to clean Windows machines that don't have Visual Studio Build Tools installed.

## Recommended Next Steps
1. **Inspect `bleed/pkg/uikit/controls.blood` & `bars.blood`** to adopt Anomaly's exact Blood idioms for full-width buttons, sliders, toggles, and overlays in `takeoutfixer-blood/ui_app.blood`.
2. **Use `bleed/pkg/tiff_ifd`** to add real in-place JPEG/TIFF EXIF `DateTimeOriginal` embedding alongside our verified Windows NTFS `SetCreationTimeUtc` / `SetLastWriteTimeUtc` fix.
3. **Adopt `bleed/pkg/path_safe` & `fs_guard`** inside `archive.blood` and `pipeline.blood`.
4. **Optionally design TakeoutFixer's next UI mockup inside Bleed** and export its layout directly to **Blood UI code**.
