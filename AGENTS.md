# TakeoutFixer — Agent & Developer Guide

## Overview
TakeoutFixer is a native Windows 11 **Blood `0.0.28`** app in `takeoutfixer-blood/` that restores original capture dates from Google Photos Takeout exports. The previous Tauri/Rust `v1.0.2` app is archived on branch `archive/tauri-v1.0.2`.

## Commands
Run from `takeoutfixer-blood/`:
- `blood check --all-errors` — static type, effect, and safety checks
- `blood test --all-reaching` — full unit & integration test suite
- `.\scripts\build-windows.ps1` — check, test, build `dist\TakeoutFixer.exe`, flip PE subsystem to `WINDOWS_GUI`, embed 6-size icon, compile Inno Setup installer, and emit `SHA256SUMS.txt` + `update-windows-x64.json`

## Headless CLI (For Local Agents)
Always preview first before copying files:
```powershell
TakeoutFixer.exe "<source.zip or folder>" "<output folder>" --by-month --dry-run --json
TakeoutFixer.exe "<source.zip or folder>" "<output folder>" --by-month --json
```
Flags: `--by-month` (default), `--albums`, `--flat`, `--dry-run`, `--write-xmp`, `--json`, `--version`, `--help`.
Exit codes: `0` success, `1` runtime/archive error, `2` usage error.

## Safety & Conventions
- Never modify or delete a user's original Google Takeout `.zip` or source folder.
- Never commit executables (`*.exe`), `dist/`, `bleed/`, or scratch outputs.
- Keep `version` in sync across `takeoutfixer-blood/package.blood`, `takeoutfixer-blood/ui_app.blood` (`app_version()`), and `takeoutfixer-blood/TakeoutFixer.iss`.
- Use Conventional Commits (`feat:`, `fix:`, `docs:`, `ci:`, `chore:`).
- Keep user-facing UI copy free of developer jargon (see `.agents/skills/takeoutfixer/SKILL.md`).
