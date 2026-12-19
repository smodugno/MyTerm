# Project identity (single source of truth)

These values feed the About screen, `Cargo.toml` workspace metadata (`authors`, `homepage`, `repository`, `license`),
installers (macOS `Info.plist`, Windows version resource/MSI, Linux `.desktop` + AppStream metainfo), README, SECURITY.md and release notes.
They are generated into code at build time from this file (or a `project.toml` mirror of it), never hand-copied.

| Field | Value | Notes |
|---|---|---|
| Product name | MyTerm | Name check done: `docs/research/NAME_CHECK.md` (low–moderate confusion risk with the MobaXterm trademark; mitigations adopted; legal check before public launch) |
| Developer / author | **Pavel Stegnii** | Owner-requested credit in About |
| Contact email | **p.s.smodugno@gmail.com** | Owner-provided for public display in About and docs. Becomes public when the repo is published. |
| Website | **https://MyTerm.org** | Registered by the owner 2026-11-27 (IONOS SE, expires 2027-11-27: keep auto-renew on). DNS on Cloudflare since 2026-11-28; the site (`website/`) is served by Cloudflare Pages (project `MyTerm`, `www` too). |
| Repository | https://github.com/smodugno/MyTerm | Public since 2026-11-28 (owner request); `main` branch-protected |
| License | **Apache-2.0**, confirmed by the owner 2026-11-27 (LICENSE + NOTICE added in T0.2); contributions under DCO | |
| Copyright line | © 2026 Pavel Stegnii and MyTerm contributors | |
| In-app statement | **"Free and open source forever. No accounts. No telemetry."**: owner decision 2026-11-27 ("we will be free forever"), overriding the review's softer wording | DES-002 §9 |
| Security contact | GitHub private security advisories (+ email above until a dedicated address exists) | SECURITY.md |
| Update sources | 1. GitHub Releases `latest.json` · 2. `https://MyTerm.org/latest.json` (once the site exists) | See `docs/architecture/UPDATE_SYSTEM.md` |
