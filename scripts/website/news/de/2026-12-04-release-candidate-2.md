---
title: MyTerm 0.1.0-rc.2: eigene Umgebungslabels und Passwortwechsel
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: RC2: eigene Umgebungslabels, Change und Forget für gespeicherte Passwörter, strengerer PROD-Einfügeschutz, RDP-Korrekturen. Mac-App signiert und notarisiert.
source: 83979e32926c
---

[MyTerm v0.1.0-rc.2](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) wurde am 4. Dezember 2026 auf GitHub veröffentlicht, wenige Sekunden vor RC3. Es ist RC1 ([News](/news/release-candidate-1)) plus alles, was am 3. Dezember gemergt wurde; unser Beitrag [Seit RC1](/news/since-rc1-labels-and-password-changes) beschreibt das im Detail. Es ist noch ein Pre-Release: Eine stabile Version gibt es noch nicht. Wenn Sie heute installieren, nehmen Sie [RC3](/news/release-candidate-3), das die bekannten Probleme unten behebt.

## Herunterladen und prüfen

Die [Release-Seite](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) bietet `.dmg` und `.zip` für Macs mit Apple Silicon, ein `.msi` und ein portables `.zip` für Windows x64 sowie `.deb`, `.rpm`, AppImage und `.tar.gz` für Linux x64. Die Mac-App ist mit unserer Developer ID signiert und von Apple notarisiert. Die Dateien für Windows und Linux sind noch nicht codesigniert, daher warnt Windows SmartScreen vor dem ersten Start. Prüfen Sie jede Datei gegen `SHA256SUMS`, zum Beispiel mit `shasum -a 256 -c SHA256SUMS --ignore-missing`; [so prüfen Sie einen Download](/articles/is-MyTerm-safe-to-install).

## Neu

### Eigene Umgebungslabels

Teams benennen ihre Umgebungen unterschiedlich: DEV, QA, UAT, der Name eines Kunden. **Settings → Hosts → Environment labels** nimmt jetzt Ihre eigenen auf, jedes mit einer Farbe und einem Schalter **production-like**. Ein Label „wie Produktion“ bekommt jede PROD-Schutzmaßnahme: den Einfügeschutz, kein automatisches Wiederverbinden und den PROD-Streifen. So ist das Live-Netz eines Kunden genauso geschützt wie Ihre eigene Produktion ([#105](https://github.com/smodugno/MyTerm/pull/105)). Wie die PROD-Kennzeichnung funktioniert, steht im [Sicherheitsmodell](/docs/security).

### Change und Forget für ein gespeichertes Passwort

Passwörter werden regelmäßig gewechselt. **Change password…** und **Forget password** im Session-Editor ändern oder entfernen das Passwort im Schlüsselbund des Betriebssystems, ohne die Session zu löschen ([#101](https://github.com/smodugno/MyTerm/pull/101)).

### Option as Meta und Alt as Meta

Für Emacs und wortweises Springen in der Shell: die linke, die rechte oder beide Option-Tasten unter macOS, Alt unter Windows und Linux; standardmäßig aus ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Behoben

- **PROD-Einfügeschutz:** Ein einzelner Befehl mit Zeilenumbruch am Ende lief bei PROD sofort. Jetzt fragt jedes Einfügen mit Zeilenumbruch zuerst nach ([#102](https://github.com/smodugno/MyTerm/pull/102)).
- **Remember this password** funktioniert auch nach einem Tippfehler ([#101](https://github.com/smodugno/MyTerm/pull/101)).
- **RDP:** kein schwarzer Desktop mehr nach einer Größenänderung ([#97](https://github.com/smodugno/MyTerm/pull/97)), große Dateien aus der Zwischenablage kommen mit Fortschrittsanzeige an ([#103](https://github.com/smodugno/MyTerm/pull/103)), und Benutzernamen mit Leerzeichen funktionieren ([#117](https://github.com/smodugno/MyTerm/pull/117)).
- **Shift+F10** erreicht das Programm im Terminal ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Verbessert

- Ein **Cmd-Klick** auf eine einfache Webadresse fragt vor dem Öffnen nach; **Enter** öffnet den einzigen Host, der in einem Filter übrig bleibt, außer er ist PROD; **Move Tab Left** und **Right** im macOS-Menü Window ([#106](https://github.com/smodugno/MyTerm/pull/106)).
- Das Fenster About zeigt das neue Symbol ([#110](https://github.com/smodugno/MyTerm/pull/110)).

## Bekannte Probleme, behoben in RC3

- Das Schließen eines Tabs mit lokaler Shell konnte in manchen Shells die Rückfrage überspringen, während ein Programm lief ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- Bei PROD genügte nach einem Verbindungsabbruch ein einziger Druck auf Reconnect, um wieder zu verbinden ([#124](https://github.com/smodugno/MyTerm/pull/124)).
- In einer neuen Session übersprang Tab die Felder für Benutzername und Port ([#128](https://github.com/smodugno/MyTerm/pull/128)).

## Noch nicht getestet

- RC1 und RC2 wurden unter macOS von Hand getestet; diese Testläufe haben die Probleme oben gefunden. Unter Windows installiert und startet die CI die Dateien; von Hand hat dort noch niemand RC2 getestet.
- Die Linux-Pakete von RC2, von Hand auf einem Desktop.
- Große Dateien über die RDP-Zwischenablage gegen einen Windows-Server.
- Ein Update-Hinweis von RC1 auf RC2.

Fragen oder Probleme? Schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
