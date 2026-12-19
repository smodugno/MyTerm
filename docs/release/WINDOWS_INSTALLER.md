# Windows installer (.msi)

The Microsoft Store package (.msix) is a separate route with the same `MyTerm.exe`: `MICROSOFT_STORE.md`, ADR-0012.

Source: `packaging/windows/MyTerm.wxs` (WiX Toolset 3.14, preinstalled on GitHub's `windows-latest`). Built and
tested by `.github/workflows/release-build.yml`. Feature: APP-102. UNSIGNED until there is an Authenticode certificate
(owner gate, `docs/release/SIGNING.md`).

## What it does

- **Per-machine** install (owner decision) into `C:\Program Files\MyTerm`: `MyTerm.exe`, `LICENSE.txt`,
  `NOTICE.txt`, `THIRD_PARTY_LICENSES.md`, and `MyTerm-rdp-engine.exe` once the build produces it (see below).
  Windows asks for administrator approval.
- **Start menu** shortcut for all users (`%ProgramData%\Microsoft\Windows\Start Menu\Programs\MyTerm.lnk`), not
  advertised, so it shows the exe's icon and "Open file location" works. No desktop shortcut (no UI wizard; a
  per-machine desktop shortcut would need ICE suppressions). Pin MyTerm from Start instead.
- **Installed apps** entry: publisher Pavel Stegnii, icon, "About" link https://MyTerm.org, support link
  https://github.com/smodugno/MyTerm/issues, update link to the Windows download page, no "Modify" button.
- **Never** installs the portable marker (`MyTerm.portable`), so the installed app always uses the per-user folders.
- The exe carries the same icon and a version resource (Properties › Details: MyTerm, Pavel Stegnii, the version),
  from `apps/desktop/build.rs`.

## Version mapping

Windows Installer compares only `major.minor.build`, each at most 255.255.65535, and ignores anything else.

| Build | Binary version (`--version`, About) | MSI ProductVersion |
|---|---|---|
| tag `vX.Y.Z` | `X.Y.Z` | `X.Y.Z` |
| tag `vX.Y.Z-rc.1` (pre-release) | `X.Y.Z-rc.1` | `X.Y.Z`, the same as its release |
| any other run (branch, manual) | `0.0.0-dev+<commit>` | `0.0.<workflow run number>` |

- A tag whose numbers don't fit (major or minor above 255, patch above 65535) fails the build.
- `AllowSameVersionUpgrades` is on, so the final `X.Y.Z` replaces an installed `X.Y.Z-rc.1` in place (ICE61 warns about
  this and is the one ICE suppressed). The flip side: an `-rc` MSI also "upgrades" over the final release of the same
  numbers. Don't install a pre-release over its own release.
- Development MSIs use the run number, so a later CI build always upgrades an earlier one, and any real release
  (≥ 0.1.0) upgrades every development build.

## Upgrades and downgrades

`MajorUpgrade` with a fixed `UpgradeCode` (`70EE062F-82F1-440E-A881-C6160ED1F069`, **never change it**: a new one makes
Windows install side by side). Installing a newer MSI removes the older one first, so there is always one entry in
Installed apps. Installing an older MSI over a newer one is refused with: "A newer version of MyTerm is already
installed. To install this older version, first uninstall MyTerm in Settings > Apps (your sessions and settings are
kept)." (`msiexec` exits 1603.)

## Uninstall keeps your data

Uninstalling removes the program files and the Start menu shortcut only. The installer never wrote anything of yours,
so these stay:

- settings, saved sessions, tunnels, the credential list and session logs: `%APPDATA%\MyTerm`
- temporary files: `%LOCALAPPDATA%\MyTerm`
- known SSH hosts: `%USERPROFILE%\.ssh\known_hosts` (shared with OpenSSH)
- saved passwords: Windows Credential Manager (generic credentials named `org.MyTerm.MyTerm/…`)

**To remove your settings too** (optional, after uninstalling): delete `%APPDATA%\MyTerm` and `%LOCALAPPDATA%\MyTerm`,
and remove the `org.MyTerm.MyTerm/…` entries in Control Panel › Credential Manager › Windows Credentials. There is deliberately no
checkbox for this in the installer.

## Silent install, for administrators

```powershell
msiexec /i .\MyTerm-windows-x86_64-<tag>.msi /qn /l*v install.log    # install or upgrade
msiexec /fa .\MyTerm-windows-x86_64-<tag>.msi /qn                    # repair
msiexec /x .\MyTerm-windows-x86_64-<tag>.msi /qn                     # uninstall
```

## What CI checks (windows-latest, every release build)

`light` runs the ICE validation suites with warnings as errors (`-wx`, ICE61 suppressed), and `smoke` runs them again on
the finished MSI. Then, with a user-data fixture in `%APPDATA%\MyTerm` and a test entry in Credential Manager:
install an older build (`0.0.0`, same files) → upgrade to the new MSI (one Installed-apps entry, version, publisher,
links, icon, files, shortcut target, `--version`, `--paths` says installed, exe version resource, no portable marker) →
a downgrade is refused with the message and changes nothing → repair restores a deleted file → silent uninstall removes
the program folder, the shortcut and the entry, while the fixture file (same hash) and the credential remain. The
`msiexec` verbose logs are uploaded when a step fails.

Not verified by hand yet: installing on a Windows 10/11 desktop, the Installed apps page as a user sees it,
SmartScreen with the MSI.

## RDP helper slot

`MyTerm-rdp-engine.exe` (PROTO-003, not merged yet) is in the component list behind `<?if $(var.RdpEngine) = "yes" ?>`.
The workflow passes `-dRdpEngine=yes` when `target\release\MyTerm-rdp-engine.exe` exists after the build, and also
copies it into the portable `.zip`. Nothing else needs to change when it lands, as long as the release build produces
that file next to `MyTerm.exe`.
