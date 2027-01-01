# Contributing to TakeoutFixer

Thanks for helping make TakeoutFixer better!

## Reporting Bugs & Suggesting Features

- Open a [Bug Report](https://github.com/tejasbhor/TakeoutFixer/issues/new?template=bug_report.yml) or [Feature Request](https://github.com/tejasbhor/TakeoutFixer/issues/new?template=feature_request.yml).
- **Privacy reminder:** never upload personal photos, location metadata, or real Google Takeout archives. Use small synthetic sample files instead.

## Local Development (Windows 11)

**Prerequisites:**
- [Blood `0.0.28`](https://github.com/anomalyco/blood/releases/tag/v0.0.28)
- LLVM (`clang` / `lld-link`)
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) (only needed to build the installer)

**Run checks and tests:**

```powershell
cd takeoutfixer-blood
blood check --all-errors
blood test --all-reaching
```

**Build the standalone executable and installer:**

```powershell
.\takeoutfixer-blood\scripts\build-windows.ps1
```

## Pull Request Guidelines

- Keep each PR focused on one clear change.
- Follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `ci:`, `chore:`).
- Add unit tests for new matching, parsing, safety, or CLI behavior.
- Keep user-facing UI copy free of technical jargon.
- Do not commit executables (`*.exe`), `dist/`, or scratch artifacts.
- Mention which OS and test cases you ran (and any you could not test).

## Legacy Codebase

The earlier Tauri/Rust `v1.0.2` implementation is archived on branch [`archive/tauri-v1.0.2`](https://github.com/tejasbhor/TakeoutFixer/tree/archive/tauri-v1.0.2). New feature PRs should target `main`.
