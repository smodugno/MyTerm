---
title: SSH-Proxys, ein Befehl auf vielen Hosts und SCP für Netzwerkgeräte
slug: ssh-proxies-run-on-many-hosts-and-scp
publish: 2026-11-29
kind: announcement
summary: SSH über SOCKS5, HTTP und Proxy-Befehle, ein Befehl auf vielen Hosts mit Canary zuerst und SCP für Geräte ohne SFTP. Alles erste Vorschauen.
source: c0b711fb87a6
---

Alles hier ist in den Hauptzweig gemergt und kommt in den nächsten Vorschau-Build, sofern nicht anders vermerkt. Neue Funktionen sind erste Ausschnitte, als teilweise markiert.

## Neu

### SSH über einen Proxy

Eine gespeicherte SSH-Session kann über einen SOCKS5-Proxy, einen HTTP-CONNECT-Proxy oder einen Proxy-Befehl laufen, etwa einen Session-Manager eines Cloud-Anbieters (`aws ssm start-session --target %h`). Eingestellt wird das im Session-Editor unter **Network → Proxy** ([#38](https://github.com/smodugno/MyTerm/pull/38)).

- Das funktioniert auch vor Jump-Hosts.
- Ein Proxy-Befehl ist eine Liste von Argumenten, nie eine Shell-Zeile.
- Ein Proxy-Passwort kommt nur aus benannten Passwort-Zugangsdaten, deren Host-Liste den Proxy enthält, und braucht die eingebaute SSH-Engine.
- Eine Session mit ungültigen Proxy-Einstellungen öffnet sich nicht; sie weicht nie auf eine direkte Verbindung aus.
- Mit der System-OpenSSH-Engine werden Proxy-Befehle unter Windows vorerst abgelehnt.

### Einen Befehl auf vielen Hosts ausführen

**Tools → Run command on hosts…** übernimmt die in der Seitenleiste ausgewählten Hosts ([#40](https://github.com/smodugno/MyTerm/pull/40)).

- **Preview** listet jeden Host mit Umgebung, Adresse, Jump-Kette und der Art, wie er sich anmeldet.
- Ein Canary-Host läuft zuerst; Sie lesen sein Ergebnis und drücken dann Continue.
- PROD-Hosts und Hosts ohne Umgebung brauchen jeweils ein Häkchen und bekommen ihren eigenen Canary.
- Bevor etwas gesendet wird, entsteht ein Audit-Eintrag.
- Ergebnisse werden nach gleicher Ausgabe gruppiert und lassen sich als TSV oder JSON exportieren.

Nur mit der eingebauten Engine; mehrzeilige Befehle noch nicht.

### SCP, wenn ein Gerät kein SFTP hat

Router, Switches und Appliances lehnen SFTP oft ab. Das Files-Panel wechselt jetzt in den **SCP mode**: Pfad eingeben, dann **Download** oder **Upload files…**, über die eigene Verbindung des Terminals ([#41](https://github.com/smodugno/MyTerm/pull/41)).

- Mit eingeschalteten Prüfsummen werden beide Richtungen per SHA-256 geprüft.
- Eine vorhandene Datei zu ersetzen fragt vorher nach: SCP kann nicht unter einem temporären Namen schreiben.
- Nur einzelne Dateien; noch keine Ordner.

### Kleinere Neuerungen

- tmux, vim und neovim können in Ihre Zwischenablage kopieren (OSC 52), nur direkt nachdem Sie in diesem Bereich getippt haben und bis 1 MB. ⌘-Klick (Strg-Klick unter Windows und Linux) öffnet Webadressen ([#34](https://github.com/smodugno/MyTerm/pull/34)).
- Die eingebaute SSH-Engine bietet den Post-Quanten-Schlüsselaustausch ML-KEM zuerst an ([#37](https://github.com/smodugno/MyTerm/pull/37)).
- Die Website hat eine Seite [Roadmap](/roadmap) ([#42](https://github.com/smodugno/MyTerm/pull/42)).

## Behoben

- Das Connect-Feld nimmt `rdp://`- und `vnc://`-Adressen an; beim Schließen eines Tabs mit laufendem RDP wird die Session genannt statt „0 live sessions" ([#32](https://github.com/smodugno/MyTerm/pull/32)).
- Die Korrektur für unsichtbaren weißen Text im High-contrast-Design ist gemergt ([#30](https://github.com/smodugno/MyTerm/pull/30)).
- Ein Bibliotheks-Update wegen einer Sicherheitsmeldung zu curve25519-dalek; unsere Builds nutzten den betroffenen Code nicht ([#36](https://github.com/smodugno/MyTerm/pull/36)).
- Die Seite [Datenschutz](/privacy) nennt jetzt Cloudflare Web Analytics, das keine Cookies setzt ([#35](https://github.com/smodugno/MyTerm/pull/35), [#39](https://github.com/smodugno/MyTerm/pull/39)).
- **Vorschau für Kopieren und Einfügen in RDP (noch in Prüfung, noch nicht gemergt):** Wer in der entfernten Sitzung mehrere Dateien kopierte, bekam nur die erste in die Mac-Zwischenablage, und der Finder fügte eine Datei ein. Jetzt kommt jede Datei in die Zwischenablage, und ein unvollständiges Schreiben wird als Fehler gemeldet. Gefunden in einem Live-Test gegen Windows Server 2022 ([a0cfb84](https://github.com/smodugno/MyTerm/commit/a0cfb84)).

## Noch nicht geprüft

Die Testläufe für macOS und Windows auf GitHub werden derzeit übersprungen; diese Änderungen haben nur den Linux-Lauf bestanden. Proxys, SCP und Run on hosts wurden unter Windows und Linux nicht von Hand ausprobiert, und ihre neuen Ansichten wurden in der laufenden App nicht angesehen. SCP hat noch kein echtes Netzwerkgerät gesehen, und SCP über die System-OpenSSH-Engine ist nicht durchgehend getestet.

Ausprobiert? Sagen Sie uns in einem [Issue](https://github.com/smodugno/MyTerm/issues), was funktioniert hat.
