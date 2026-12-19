---
title: MyTerm für Mac ist jetzt signiert und von Apple notarisiert; Microsoft Store kommt mit RC1
slug: mac-signed-and-notarized
publish: 2026-12-03
kind: announcement
summary: Mac-Builds sind jetzt mit einer Developer ID signiert und von Apple notarisiert, macOS öffnet sie ohne Warnung. Microsoft Store und Homebrew kommen mit RC1.
source: 52271690d222
---

Bis heute war jeder MyTerm-Download für den Mac unsigniert, und macOS sagte das auch: „nicht verifizierter Entwickler“ oder sogar „beschädigt“. Das ändert sich jetzt. Alles Folgende ist der Stand vom 3. Dezember 2026.

## Was neu ist

### Signiert und notarisiert unter macOS

Mac-Builds aus dem Hauptzweig sind jetzt mit der Apple Developer ID des Projekts signiert, **Developer ID Application: Pavel Stegnii**, und von Apple notarisiert ([#98](https://github.com/smodugno/MyTerm/pull/98)). Den ersten davon, Build 0bbbf8d, haben wir im Build-Log geprüft: `spctl` meldet `source=Notarized Developer ID` für die App und für die .dmg, und das Notarisierungsticket ist an beide angeheftet. Angeheftet heißt, dass der Mac das Ticket prüfen kann, ohne vorher bei Apple nachzufragen.

Für Sie heißt das: Ein Doppelklick öffnet MyTerm. Beim ersten Mal fragt macOS einmal, ob Sie eine aus dem Internet geladene App öffnen möchten, wie bei jeder App außerhalb des App Store. Kein Umweg über **Datenschutz & Sicherheit** (Privacy & Security) und **Dennoch öffnen** (Open Anyway), kein `xattr`-Befehl. Unser Artikel [Ist MyTerm sicher zu installieren?](/articles/is-MyTerm-safe-to-install) zeigt, wie Sie die Signatur selbst im Terminal prüfen.

Auch das neue Symbol **Trail** ist jetzt in der App: Dock und Finder zeigen es ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)). Das Fenster About zeigt noch die alte Kachel; die Korrektur ist im Review.

### Homebrew, mit RC1

Ein Homebrew-Tap ist bereit. Sobald v0.1.0-rc.1 veröffentlicht ist, installiert dieser Befehl Release Candidates:

```
brew install --cask smodugno/tap/MyTerm@rc
```

Er funktioniert noch nicht: Der Tap bekommt sein erstes Cask mit RC1.

### Microsoft Store, mit RC1

Das Entwicklerkonto und der Store-Name sind eingerichtet. Der Job, der jedes Release aus der Release-Pipeline an den Store übermittelt, ist im Review. Die erste Version geht zusammen mit RC1 an Microsoft. Die Prüfung durch Microsoft dauert meist ein bis drei Werktage. Nach der Freigabe wird die Store-Seite unter apps.microsoft.com/detail/9P17PJMVCL8P stehen. Sie ist noch nicht online, und MyTerm ist heute nicht im Store.

Warum der Store wichtig ist: Microsoft signiert, was es ausliefert, daher zeigt eine Installation aus dem Store keine SmartScreen-Warnung. Die .msi- und .zip-Dateien auf GitHub sind vorerst noch unsigniert, Windows kann bei ihnen also warnen.

## Behoben

- Die Meldungen „beschädigt“ und „nicht verifizierter Entwickler“ unter macOS, für Builds ab 0bbbf8d.
- Das leere Dock-Symbol unter dem neuesten macOS ([#88](https://github.com/smodugno/MyTerm/discussions/88)).

## Noch nicht getestet

- Die Signierung wurde im Build-Log geprüft, aber noch nicht, indem wir eine Vorschau auf einen frischen Mac geladen und geöffnet haben.
- Mac-Builds gibt es nur für Apple Silicon. Einen Intel-Build gibt es noch nicht.
- Den Homebrew-Befehl und den Store-Eintrag können wir erst testen, wenn es RC1 gibt.

Zu jedem Download gibt es weiterhin eine Datei `SHA256SUMS`, und MyTerm bleibt kostenlos, ohne Konto und ohne Telemetrie. Fragen, oder sehen Sie noch eine Warnung? Schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
