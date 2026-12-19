---
title: First run on a clean Windows Server, and the two bugs it found
slug: first-run-on-clean-windows
publish: 2027-03-22
summary: The first MyTerm build on a fresh Windows Server 2022 didn't start. Why CI couldn't see it, how it was fixed, and what has been checked on Windows since.
---

MyTerm is built for Windows on every CI run. Building is not the same as running on a machine nobody has set up for development, though. On 28 November 2026 an unsigned CI preview was copied to a clean Windows Server 2022 virtual machine in the lab. It found two bugs straight away.

## Bug 1: "VCRUNTIME140.dll was not found"

The app didn't start at all. The executable was linked against Microsoft's C runtime as a separate DLL, and a clean Windows Server doesn't have that redistributable installed.

Why didn't CI catch it? CI already ran a launch check, `MyTerm --version`, on Windows. But the GitHub Windows runners come with the Visual C++ redistributable preinstalled, so the check passed on a machine that was never going to show the problem.

## Bug 2: a console window

The second bug was cosmetic but annoying. A black console window opened beside the app, because the executable was built as a console program.

## The fix

Both were fixed the same day in [ae3070e](https://github.com/smodugno/MyTerm/commit/ae3070e):

- The C runtime is now linked statically on Windows, set in `.cargo/config.toml`. The CI and release jobs pass the same flag explicitly, because setting `RUSTFLAGS` in a job replaces the config file's flags.
- Release-style builds use the Windows GUI subsystem, so no console opens.
- The desktop CI job now **fails if `MyTerm.exe` still imports `VCRUNTIME140.dll`**. That is a check that doesn't depend on what the runner happens to have installed.

The broken preview is still on GitHub Releases, labelled as broken on a clean Windows. The fixed one is [preview-ae3070e](https://github.com/smodugno/MyTerm/releases/tag/preview-ae3070e), which says plainly that it is an unsigned test build and not a release.

## What was checked afterwards

The fixed preview was run on the same VM ([f8e6b01](https://github.com/smodugno/MyTerm/commit/f8e6b01) records the result). Windows SmartScreen warned about an unknown publisher, which is expected for an unsigned build. MyTerm started on the Hosts first-run page. A local PowerShell tab worked over ConPTY, with a prompt and working input.

That is all that was verified on that machine. As of 28 November 2026, SSH and RDP from the Windows build, the MSI installer and a clean Linux machine have **not** been checked by hand. They are listed as open under APP-102 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).

## Windows conventions already in place

Some Windows work landed earlier, on 27 November ([c850b28](https://github.com/smodugno/MyTerm/commit/c850b28)). App shortcuts use Ctrl+Shift so plain Ctrl+letter stays with the shell, Alt+1 to 9 switches tabs, and Shift+Insert and Ctrl+Insert paste and copy. The local shell is PowerShell, and the system OpenSSH comes from System32. A test parses every shortcut, after a bad binding once crashed the app at startup. The Local shell picker also lists PowerShell 7 and 5, cmd, Git Bash, MSYS2, Cygwin and WSL distributions ([5c7f4b9](https://github.com/smodugno/MyTerm/commit/5c7f4b9)). On Windows, new SSH sessions default to the built-in engine, because the bundled OpenSSH can't share one connection between panes.

The lesson is simple: a CI launch check proves the binary runs on a CI runner, and nothing more. The real check is a clean machine.
