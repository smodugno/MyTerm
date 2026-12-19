---
title: MyTerm unter Windows mit Scoop installieren
slug: windows-scoop-install
publish: 2026-12-04
kind: announcement
summary: MyTerm hat einen eigenen Scoop-Bucket: Zwei Befehle installieren den Release Candidate unter Windows, der Download wird geprüft, Ihre Daten bleiben erhalten.
source: e53cd93dee50
---

Seit dem 4. Dezember 2026 hat MyTerm einen eigenen [Scoop](https://scoop.sh/)-Bucket, [smodugno/scoop-bucket](https://github.com/smodugno/scoop-bucket). Wenn Sie Scoop unter Windows schon nutzen, installieren zwei Befehle in PowerShell den aktuellen Release Candidate:

```
scoop bucket add MyTerm https://github.com/smodugno/scoop-bucket
scoop install MyTerm/MyTerm-rc
```

## Neu

- **Das Paket `MyTerm-rc`.** Es ist das portable `.zip` von [GitHub Releases](https://github.com/smodugno/MyTerm/releases), von Scoop entpackt, mit einer Verknüpfung im Startmenü. Administratorrechte sind nicht nötig. Release Candidates sind noch nicht codesigniert.
- **Ein geprüfter Download.** Scoop vergleicht die Datei mit dem SHA-256-Wert, der mit dem Release veröffentlicht wird, und lehnt sie ab, wenn beide nicht übereinstimmen.
- **Daten, die Updates überstehen.** Einstellungen, Sessions, Logs und vertrauenswürdige SSH-Hosts liegen in Scoops persist-Ordner, `~\scoop\persist\MyTerm-rc\data`, und bleiben deshalb bei Updates und Neuinstallationen erhalten. `scoop uninstall --purge MyTerm-rc` entfernt auch sie. Gespeicherte Passwörter liegen wie immer in der Windows-Anmeldeinformationsverwaltung.
- **Neue Releases von selbst.** Der Bucket fragt GitHub Releases alle vier Stunden ab und übernimmt einen neuen Release Candidate, ohne dass jemand eingreifen muss.
- **MyTerm weiß, dass es von Scoop kommt.** Ab dem nächsten Release Candidate ersetzt eine so installierte Kopie ihre eigenen Dateien nicht mehr, wenn ihre Updateprüfung eine neue Version findet. Die Seite Updates zeigt stattdessen den Befehl: `scoop update MyTerm-rc`. So stimmt die Version, die Scoop sich gemerkt hat. Bis dahin, in 0.1.0-rc.5, aktualisieren Sie bitte mit diesem Befehl und nicht aus der App heraus.

Die Einzelheiten stehen auf der [Download-Seite für Windows](/download-windows) und in [Wo MyTerm Ihre Daten ablegt](https://github.com/smodugno/MyTerm/blob/main/docs/user/DATA_LOCATIONS.md) (auf Englisch).

## Behoben

In diesem Beitrag nichts.

## Nicht getestet

- Die Installation läuft auf einem `windows-latest`-Runner von GitHub Actions durch, in den [Prüfungen](https://github.com/smodugno/scoop-bucket/actions) des Buckets. Von Hand hat sie noch niemand auf einem Desktop mit Windows 10 oder 11 ausprobiert.
- Wie MyTerm eine Scoop-Installation erkennt, decken automatische Tests der Ordnerstruktur ab, aber noch kein Lauf in einer echten Scoop-Installation.

Wenn Sie es ausprobieren, schreiben Sie uns in den [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions), wie es gelaufen ist.
