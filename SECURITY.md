# Security Policy

## Local-Only Design

TakeoutFixer processes every photo, video, and JSON metadata file **100% locally** on your computer. It never uploads media, sends analytics, or phones home in the background. The only outbound network request happens when you explicitly click **About → Check for Updates** (querying GitHub Releases over HTTPS/TLS 1.2+).

## Built-In Archive Defenses

- Full CRC32 verification on every ZIP entry before extraction.
- Path traversal (`..`), absolute path, control/bidi Unicode spoofing, NTFS ADS (`:`), and Windows reserved device name blocking.
- Explicit destination isolation so original archives and source folders are never modified.
- Safe single-quoted escaping for all OS helper invocations (zero shell string injection).

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities (such as zip-slip bypasses, command injection, or path validation flaws).

Instead, report privately via **GitHub Security Advisories**:  
https://github.com/tejasbhor/TakeoutFixer/security/advisories/new

Include a minimal reproduction (synthetic files only — never personal photos) and the affected version. We aim to acknowledge reports within 72 hours.
