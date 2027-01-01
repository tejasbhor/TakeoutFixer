# TakeoutFixer — macOS Target (Apple Silicon)

## Strategy
- **Best-supported Blood `pkg/ui` target:** macOS 15+ arm64 uses native **Metal + CoreText + AppKit** via Xcode Command Line Tools.
- **File pickers:** Native `NSOpenPanel` (or `osascript` helper for initial prototypes) with Security-Scoped Bookmarks for sandboxed distribution.
- **Timestamps:** Set both `mtime` and macOS creation date (`birthtime` via `setattrlist` `ATTR_CMN_CRTIME`).
- **Packaging:** `.app` bundle → Developer ID code sign → Apple Notarization → `.dmg`.

## Build & Test (on macOS or GitHub Actions `macos-latest`)
```bash
bash platforms/macos/build-macos.sh
```
