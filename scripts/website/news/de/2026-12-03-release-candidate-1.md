---
title: MyTerm 0.1.0 Release Candidate 1 ist erschienen
slug: release-candidate-1
publish: 2026-12-03
kind: announcement
summary: Der erste Release Candidate, v0.1.0-rc.1: eine signierte und notarisierte Mac-App, Pakete für Windows und Linux und alles, was seit dem 1. Dezember dazukam.
source: c9dbda3c0002
---

[MyTerm v0.1.0-rc.1](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.1) wurde am 3. Dezember 2026 auf GitHub veröffentlicht. Ein Release Candidate ist ein Build, den wir als 0.1.0 ausliefern würden, wenn die Tests nichts Ernstes finden. Er ist noch ein Pre-Release: Eine stabile Version gibt es noch nicht.

## Downloads

| System | Dateien |
|---|---|
| macOS (Apple Silicon) | `.dmg`, `.zip` oder `brew install --cask smodugno/tap/MyTerm@rc` |
| Windows (x64) | `.msi`, portables `.zip` |
| Linux (x64) | `.deb`, `.rpm`, AppImage, `.tar.gz` |

Die Mac-App ist mit unserer Developer ID signiert und von Apple notarisiert ([News](/news/mac-signed-and-notarized)). Die Dateien für Windows und Linux sind noch nicht codesigniert, daher warnt Windows SmartScreen: **Weitere Informationen** (More info), dann **Trotzdem ausführen** (Run anyway). Prüfen Sie jede Datei gegen `SHA256SUMS`. Das Release enthält außerdem ein Paket für den Microsoft Store (`.msix`), das für die Einreichung im Store gedacht ist; MyTerm ist noch nicht im Store. Gespeicherte Sessions, Einstellungen und Einträge im Schlüsselbund werden aus früheren Vorschau-Builds übernommen.

## Neu seit unseren letzten Beiträgen

- **Workspaces:** Tabs, geteilte Bereiche und Titel unter einem Namen speichern und später als kalte Tabs wieder öffnen, die erst verbinden, wenn Sie es wollen. Optional: beim Start die letzte Session wiederherstellen und einen ganzen Ordner oder eine Auswahl auf einmal öffnen ([#70](https://github.com/smodugno/MyTerm/pull/70)).
- **RDP im Tab:** standardmäßig eingebaut, ein Mac braucht also keine App von Microsoft ([#93](https://github.com/smodugno/MyTerm/pull/93)); Server ohne NLA wie xrdp und die Grafik-Pipeline von GNOME ([#28](https://github.com/smodugno/MyTerm/pull/28)); Kopieren und Einfügen von Text und Dateien ([#74](https://github.com/smodugno/MyTerm/pull/74)).
- **Copy on select** und Einfügen per Maustaste, beides standardmäßig aus ([#95](https://github.com/smodugno/MyTerm/pull/95)).
- **Absturzberichte**, die auf Ihrem Computer bleiben, und ein Hinweis beim nächsten Start. Nichts wird irgendwohin gesendet ([#83](https://github.com/smodugno/MyTerm/pull/83)).
- **Signierte Update-Hinweise:** Die Signaturschlüssel für Updates sind eingebaut, und die Update-Metadaten von RC1 sind signiert, daher kann RC1 vom nächsten Release erfahren ([#94](https://github.com/smodugno/MyTerm/pull/94)).
- Das Symbol **Trail** im Dock, im Finder, im Startmenü und in den Linux-Startern ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)).
- **Hinter den Kulissen:** ein Bedrohungsmodell für die gesamte Anwendung ([#92](https://github.com/smodugno/MyTerm/pull/92)) und Fuzzing der Terminal- und ZMODEM-Parser bei jedem CI-Lauf, das einen Fehler bei Dateinamen gefunden hat ([#85](https://github.com/smodugno/MyTerm/pull/85), [#91](https://github.com/smodugno/MyTerm/pull/91)).

## Behoben

- **SSH-Flusskontrolle.** Die eingebaute Engine schloss einen Kanal, wenn ein schneller Server einem ausgelasteten Tab davonlief. Jetzt wartet stattdessen der Server ([#80](https://github.com/smodugno/MyTerm/pull/80)). Passphrase-Prüfungen halten andere Tabs nicht mehr auf ([#75](https://github.com/smodugno/MyTerm/pull/75)).
- **Gespeicherte Dateien überstehen einen Absturz mitten im Speichern**, und eine beschädigte Einstellungsdatei wird beiseitegelegt, statt verloren zu gehen ([#73](https://github.com/smodugno/MyTerm/pull/73)).
- Das Speichern von Zugangsdaten konnte unter macOS das Fenster einfrieren ([#99](https://github.com/smodugno/MyTerm/pull/99)).
- PROD-Dialoge lassen sich vollständig mit der Tastatur bedienen ([#104](https://github.com/smodugno/MyTerm/pull/104)).
- Die portablen Linux-Pakete stürzten beim Start ab ([#107](https://github.com/smodugno/MyTerm/pull/107)).
- Zwei RDP-Sessions zum selben Host auf verschiedenen Ports öffnen jetzt getrennte Tabs ([#100](https://github.com/smodugno/MyTerm/pull/100)).

## Bekannte Probleme in RC1

Eigene Umgebungslabels, das Ändern oder Vergessenlassen eines gespeicherten Passworts sowie Korrekturen für den PROD-Einfügeschutz, die RDP-Größenänderung, große Dateien über die RDP-Zwischenablage und RDP-Benutzernamen mit Leerzeichen kamen erst nach RC1. Sie sind in den neuesten Vorschau-Builds und kommen mit RC2. Der [nächste Beitrag](/news/since-rc1-labels-and-password-changes) beschreibt sie.

## Noch nicht getestet

- Die RC1-Dateien unter Windows und Linux von Hand: Bisher installiert und startet die CI sie; der Testlauf von Hand lief auf dem Build vor RC1.
- Der Befehl `brew install` auf einem frischen Mac.
- Ein Update-Hinweis von RC1 auf ein neueres Release: Dafür braucht es RC2.

Ein Problem gefunden? Schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
