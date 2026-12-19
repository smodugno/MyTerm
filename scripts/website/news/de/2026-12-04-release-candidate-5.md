---
title: MyTerm 0.1.0-rc.5: Shift-Tastenkürzel unter Windows und Linux, ganze Befehle in Session-Logs und eine Update-Prüfung, die den nächsten RC findet
slug: release-candidate-5
publish: 2026-12-04
kind: announcement
summary: RC5 behebt Shift-Tastenkürzel unter Windows und Linux, lange Befehle in Text-Logs und die Update-Prüfung. RC1 bis RC4 erfahren nichts von RC5: einmal laden.
source: 45a379546f85
---

[MyTerm v0.1.0-rc.5](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5) wurde am 4. Dezember 2026 auf GitHub veröffentlicht. Es behebt, was Tests von [RC4](/news/release-candidate-4) unter Linux gefunden haben: Tastenkürzel, Session-Logs im Textformat und die Update-Prüfung. Es ist weiterhin ein Pre-Release; eine stabile Version gibt es noch nicht.

## Mit RC1 bis RC4? RC5 einmal von Hand holen

Mit den Standardeinstellungen erfahren RC1 bis RC4 nicht, dass es RC5 gibt: Jede MyTerm-Version ist bisher ein Pre-Release, und diese Versionen suchen nach Pre-Releases nur, wenn **Include preview builds** eingeschaltet ist, und das war es standardmäßig nicht. Laden Sie RC5 entweder einmal von der [Download-Seite](/download), oder öffnen Sie **Help › Updates…**, schalten Sie **Include preview builds** ein und klicken Sie auf **Check now**. Ab RC5 finden Release Candidates neuere Release Candidates von selbst.

## Herunterladen und prüfen

Auf der [Release-Seite](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5): `.dmg` und `.zip` für Macs mit Apple Silicon, `.msi` und portables `.zip` für Windows x64, `.deb`, `.rpm`, AppImage und `.tar.gz` für Linux x64. Die Mac-App ist signiert und von Apple notarisiert; die Dateien für Windows und Linux sind noch nicht codesigniert, deshalb warnt Windows SmartScreen. Prüfen Sie jede Datei gegen `SHA256SUMS` ([so geht's](/articles/is-MyTerm-safe-to-install)). Auf dem Mac installiert `brew install --cask smodugno/tap/MyTerm@rc` ebenfalls RC5.

## Behoben

### Shift-Tastenkürzel unter Windows und Linux

**Ctrl+Shift+,** tippte `<` in die Shell, statt die Einstellungen zu öffnen, und **Alt+Shift+=** und **Alt+Shift+-** teilten den Bereich nicht. Windows und Linux melden Shift mit einer Satzzeichentaste als das umgeschaltete Zeichen ohne Shift, deshalb passten diese Kürzel nie. Jetzt passen sie auch zu dieser Form, und die Shell bekommt das Zeichen nicht mehr. macOS ist unverändert ([#133](https://github.com/smodugno/MyTerm/pull/133)).

### Lange Befehle in Session-Logs im Textformat

Ein Befehl, der breiter als der Bereich war, wurde verstümmelt gespeichert, sein Ende über den Prompt geschrieben: Das Log kannte die Breite des Bereichs nicht. Jetzt folgt das Log der Breite bei jeder Größenänderung und spielt die Zeilenbearbeitung so nach, wie der Bildschirm sie zeigt: Ein umbrochener Befehl ist eine Zeile im Log. Getestet mit aufgezeichneten bash- und zsh-Sitzungen ([#135](https://github.com/smodugno/MyTerm/pull/135)).

### Die Update-Prüfung

- Ein Release Candidate sucht jetzt standardmäßig nach neueren Release Candidates. Stabile Versionen bekommen weiterhin nur stabile Releases; Ihre eigene Wahl und eine Richtlinie des Administrators haben weiterhin Vorrang.
- Unter den signierten Releases wird die höchste Version gewählt, nicht die erste, die GitHub auflistet.
- Unter Linux gilt eine `.tar.gz`-Kopie auf einem Rechner, auf dem auch das `.deb` installiert ist, nicht mehr als die `.deb`-Installation ([#136](https://github.com/smodugno/MyTerm/pull/136)).

## Verbessert

- Text-Logs im Modus **New file** bekommen jetzt die Kopf- und Fußzeilen, die Session, Host und Zeit nennen. **Settings › Logging › Header and footer lines** ist standardmäßig eingeschaltet, auch in bestehenden Einstellungen. Raw-Logs sind unverändert ([#135](https://github.com/smodugno/MyTerm/pull/135)).

## Bekannte Probleme

- Wo Alt+Shift das Tastaturlayout umschaltet, lassen sich Kürzel mit Alt und Shift nicht eingeben: Das System fängt sie vorher ab. Nutzen Sie das Tab-Menü, das Menü **Pane** oder die Befehlspalette (BUG-048, offen).
- Die neuen Formen verwenden die Zeichen des US-Layouts; auf einem deutschen Layout zum Beispiel öffnet Ctrl+Shift+, die Einstellungen weiterhin nicht.

## Noch nicht getestet

- Windows 11 von Hand: Die Lab-Maschine wird noch eingerichtet. Unter Windows sind diese Korrekturen nur per CI geprüft; die Update-Korrektur wurde unter Linux live geprüft.
- Das Installieren eines Updates aus der App heraus.
- Andere Tastaturlayouts als US, und Wayland: Die Linux-Kürzel wurden unter X11 mit simulierten Tasten geprüft.
- Session-Logs aus einer echten SSH-Session und ein erneuter Test dieser Korrekturen von Hand unter macOS.

Etwas gefunden? Schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
