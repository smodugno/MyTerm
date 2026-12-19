---
title: MyTerm for Mac is now signed and notarized by Apple; Microsoft Store comes with RC1
slug: mac-signed-and-notarized
publish: 2026-12-03
kind: announcement
summary: Mac builds are now signed with a Developer ID and notarized by Apple, so macOS opens them without warnings. The Microsoft Store and Homebrew come with RC1.
---

Until today, every MyTerm download for Mac was unsigned, and macOS said so: "unidentified developer", or even "damaged". That changes now. Everything below is the state on 3 December 2026.

## What's new

### Signed and notarized on macOS

Mac builds from the main branch are now signed with the project's Apple Developer ID, **Developer ID Application: Pavel Stegnii**, and notarized by Apple ([#98](https://github.com/smodugno/MyTerm/pull/98)). We checked the first one, build 0bbbf8d, in the build log: `spctl` reports `source=Notarized Developer ID` for both the app and the .dmg, and the notarization ticket is stapled to both. Stapled means the Mac can check the ticket without asking Apple first.

For you, it means a double-click opens MyTerm. The first time, macOS asks once whether to open an app downloaded from the internet, as it does for any app from outside the App Store. No trip to **Privacy & Security** for **Open Anyway**, no `xattr` command. Our article [Is MyTerm safe to install?](/articles/is-MyTerm-safe-to-install) shows how to check the signature yourself in Terminal.

The new **Trail** icon is in the app as well: Dock and Finder now show it ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)). The About window still shows the old tile; that fix is in review.

### Homebrew, with RC1

A Homebrew tap is ready. Once v0.1.0-rc.1 is published, this command will install release candidates:

```
brew install --cask smodugno/tap/MyTerm@rc
```

It does not work yet: the tap gets its first cask with RC1.

### Microsoft Store, with RC1

The developer account and the Store name are set up. The job that submits each release to the Store from the release pipeline is in review. The first version goes to Microsoft together with RC1. Microsoft's review usually takes one to three business days. After approval, the Store page will be apps.microsoft.com/detail/9P17PJMVCL8P. It is not live yet, and MyTerm is not in the Store today.

Why the Store matters: Microsoft signs what it delivers, so a Store install shows no SmartScreen warning. The .msi and .zip files on GitHub are still unsigned for now, so Windows may warn about those.

## Fixed

- The "damaged" and "unidentified developer" messages on macOS, for builds from 0bbbf8d on.
- The blank Dock icon on the newest macOS ([#88](https://github.com/smodugno/MyTerm/discussions/88)).

## Not tested yet

- Signing was checked in the build log, not yet by downloading a preview on a fresh Mac and opening it.
- Mac builds are for Apple silicon only. There is no Intel build yet.
- The Homebrew command and the Store listing can only be tested once RC1 exists.

Every download still comes with a `SHA256SUMS` file, and MyTerm stays free, with no account and no telemetry. Questions or a warning you still see? Tell us in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
