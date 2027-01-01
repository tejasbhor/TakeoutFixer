# Windows 11 Packaging & Readiness Checklist (`takeoutfixer_blood`)

Grounded in Blood `0.0.28` (`docs/windows-bootstrap.md`) and Microsoft's Windows development agent tooling (`microsoft/win-dev-skills` & `microsoft/winappCli`).

## 1. Runtime & Manifest (Built into Blood)
Blood automatically embeds a Windows application manifest when linking with `lld-link.exe`:
- **UTF-8 active code page** (`<activeCodePage>UTF-8</activeCodePage>`)
- **Long path awareness** (`<longPathAware>true</longPathAware>`)
- **Per-monitor v2 DPI scaling** for `pkg/ui` desktop windows (Direct3D 12 + DirectWrite + UI Automation accessibility)

## 2. Core Functional Safety Checks
- [x] Full ZIP entry CRC32 verification before import (`archive.blood` → `verify_zip_bytes` & trailing-entry corruption regression test)
- [x] Path traversal blocking on ZIP extraction (`archive.blood` → `is_safe_entry_path`)
- [x] Multi-part Takeout segment expansion (`archive.blood` → `expand_segments` wiring `classify.find_segment_pattern`)
- [x] Preview / dry-run isolation (zero writes to output directory when `dry_run = true`)
- [x] Output-inside-source protection (`pipeline.blood` → `paths_overlap`)
- [x] Windows-forbidden character sanitization (`output.blood` → `sanitize_segment`)
- [x] Ambiguous fuzzy sidecar matches left unassigned (`matcher.blood`)
- [ ] Native NTFS creation/modified timestamp writing (Win32 `SetFileTime` with retry loop for antivirus file locks)
- [ ] In-place JPEG/PNG/TIFF EXIF writing (or optional `exiftool` integration for video/HEIC)
- [ ] Disk space pre-check (`GetDiskFreeSpaceExW`) before extracting multi-GB Takeout archives

## 3. Windows 11 Distribution & Signing (`winappCli`)
When ready to ship a signed installer or MSIX package:
1. Install WinApp CLI:
   ```powershell
   winget install Microsoft.WinAppCli --source winget
   ```
2. Optional: install Microsoft's official Antigravity plugins for Windows packaging/WinDbg:
   ```powershell
   agy plugin install https://github.com/microsoft/winappCli/tree/main/plugins/winapp
   agy plugin install https://github.com/microsoft/winappCli/tree/main/plugins/winui/agent-plugin
   agy plugin install https://github.com/microsoft/win-dev-skills/tree/main/plugins/windbg
   ```
3. Release checklist:
   - Custom `.ico` app icon & version metadata
   - Code-signing certificate (reduces Windows SmartScreen warnings)
   - MSIX (`AppxManifest.xml`) or Inno Setup / WiX installer
   - Clean-machine smoke test (Windows 11 x64 without dev tools installed)
   - Small sample Google Takeout export trial (verify file count, restored dates, and XMP sidecars)
