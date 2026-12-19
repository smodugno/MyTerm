---
title: Install MyTerm on Windows with Scoop
slug: windows-scoop-install
publish: 2026-12-04
kind: announcement
summary: MyTerm has its own Scoop bucket: two commands install the release candidate on Windows, the download is checked, and your data survives updates.
---

Since 4 December 2026 MyTerm has its own [Scoop](https://scoop.sh/) bucket, [smodugno/scoop-bucket](https://github.com/smodugno/scoop-bucket). If you already use Scoop on Windows, two commands in PowerShell install the current release candidate:

```
scoop bucket add MyTerm https://github.com/smodugno/scoop-bucket
scoop install MyTerm/MyTerm-rc
```

## Added

- **The package `MyTerm-rc`.** It is the portable `.zip` from [GitHub Releases](https://github.com/smodugno/MyTerm/releases), unpacked by Scoop, with a Start menu shortcut. No administrator rights are needed. Release candidates are not code-signed yet.
- **A checked download.** Scoop compares the file with the SHA-256 published with the release and refuses it if they differ.
- **Data that survives updates.** Settings, sessions, logs and trusted SSH hosts are in Scoop's persist folder, `~\scoop\persist\MyTerm-rc\data`, so they stay through updates and reinstalls. `scoop uninstall --purge MyTerm-rc` removes them too. Saved passwords are in Windows Credential Manager, as always.
- **New releases by themselves.** The bucket checks GitHub Releases every four hours and picks up a new release candidate without anyone touching it.
- **MyTerm knows it came from Scoop.** Starting with the next release candidate, a copy installed this way no longer replaces its own files when its update check finds a new version. The Updates page shows the command instead: `scoop update MyTerm-rc`. That keeps the version Scoop has on record right. Until then, in 0.1.0-rc.5, update with that command and not from inside the app.

The details are on the [Windows download page](/download-windows) and in [Where MyTerm keeps your data](https://github.com/smodugno/MyTerm/blob/main/docs/user/DATA_LOCATIONS.md).

## Fixed

Nothing in this post.

## Not tested

- The install passes on a GitHub Actions `windows-latest` runner, in the bucket's own [checks](https://github.com/smodugno/scoop-bucket/actions). Nobody has tried it by hand on a Windows 10 or 11 desktop yet.
- How MyTerm recognises a Scoop install is covered by automated tests of the folder layout, not yet by a run inside a real Scoop install.

If you try it, tell us how it went in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
