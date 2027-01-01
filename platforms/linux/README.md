# TakeoutFixer — Linux Target

## Strategy
- **Core engine:** Reuse `takeoutfixer-blood` (`types`, `classify`, `matcher`, `parser`, `output`, `archive`, `pipeline`) directly on Linux x86-64 / arm64.
- **Native UI options:**
  - Blood `pkg/ui` (Wayland / X11 + Vulkan via `wgpu-native` v29, FreeType, HarfBuzz, Fontconfig, Clang 19+)
  - Native file pickers via `zenity` / `kdialog` or XDG Desktop Portal (`org.freedesktop.portal.FileChooser`)
- **Packaging order (widest reach):**
  1. **Flatpak** (sandboxed, runs on almost every distro)
  2. **AppImage** (single portable binary)
  3. **`.deb`** (Ubuntu/Debian) & **`.rpm`** (Fedora/RHEL)

## Quick Build & Test (WSL2 Ubuntu or Native Linux)
```bash
bash platforms/linux/build-linux.sh
```
