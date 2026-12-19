---
title: X11-Weiterleitung, ein Tab für SSH-Schlüssel und Downloads, die auf einem frischen System starten
slug: x11-forwarding-and-ssh-keys
publish: 2026-11-30
kind: announcement
summary: X11 in beiden SSH-Engines, ein Tab für SSH-Schlüssel mit Erzeugen und Verteilen, ein Build nach jedem Merge und Korrekturen für Windows- und macOS-Downloads.
source: a97b0713b782
---

Alles hier ist am 30. November 2026 im Hauptzweig gelandet. Neue Funktionen sind erste Ausbaustufen und als teilweise markiert. X11-Weiterleitung, der Tab für SSH-Schlüssel und die SFTP-Korrekturen kommen in den nächsten Vorschau-Build; die übrigen Korrekturen stecken schon im [Vorschau-Build](/download) vom 30. November.

## Neu

### X11-Weiterleitung

Die erweiterten Einstellungen (Advanced) einer Session haben **X11 forwarding** und darunter **Trusted X11** ([#50](https://github.com/smodugno/MyTerm/pull/50)).

- Standard ist nicht vertrauenswürdig: Entfernte X-Programme sind durch die X-SECURITY-Erweiterung beschränkt und werden nie stillschweigend vertrauenswürdig.
- Beide SSH-Engines unterstützen es. Die eingebaute Engine prüft bei jeder X-Verbindung ein zufälliges Cookie, bevor irgendetwas Ihren X-Server erreicht.
- MyTerm findet Ihren X-Server (XQuartz, Xorg, XWayland, WSLg, VcXsrv, X410). Ohne einen verbindet sich die Session trotzdem, und der Bereich sagt, warum.
- Eine PROD-Session vertrauenswürdig zu machen, verlangt ein zweites Save.

Von Hand geprüft von macOS mit XQuartz zu einem Ubuntu-Server, und in CI mit beiden Engines gegen einen echten OpenSSH-Server und Xvfb. [Details](https://github.com/smodugno/MyTerm/blob/main/docs/user/X11_FORWARDING.md).

### SSH-Schlüssel und bekannte Hosts

**Tools → SSH keys and known hosts** ([#51](https://github.com/smodugno/MyTerm/pull/51)):

- **Keys**: die Schlüssel in `~/.ssh` mit Typ, Fingerprints, Passphrase ja oder nein, Ablauf von Zertifikaten und Problemen, etwa eine `.pub`, die nicht zu ihrem privaten Schlüssel passt. Der private Schlüssel wird nie angezeigt oder kopiert.
- **Generate**: neue Schlüssel vom Typ Ed25519, ECDSA oder RSA. Vorhandene Dateien werden nie überschrieben.
- **Agent**: die Schlüssel, die Ihr ssh-agent oder Pageant hält.
- **Known hosts**: Einträge filtern und entfernen. Sie bestätigen, indem Sie das Ende des Fingerprints eintippen; jede andere Zeile bleibt, wie sie war.
- **Deploy…** fügt einen öffentlichen Schlüssel über einen offenen SSH-Tab ohne zweite Anmeldung in `authorized_keys` des Hosts ein ([#52](https://github.com/smodugno/MyTerm/pull/52)). Die Karte zeigt zuerst Konto und Host-Key, und die Datei wird nie neu geschrieben. Vorerst nur für Tabs mit der eingebauten Engine.

### Builds und Projekt

- Jeder Merge in main veröffentlicht jetzt einen frischen unsignierten Vorschau-Build mit allen acht Paketen, nur wenn jedes Paket seine Prüfungen besteht ([#56](https://github.com/smodugno/MyTerm/pull/56)). Der Updater der App bietet Vorschau-Builds nie an.
- Der Name MyTerm ist im Microsoft Store reserviert, und das Store-Paket wird gebaut ([#44](https://github.com/smodugno/MyTerm/pull/44), [#45](https://github.com/smodugno/MyTerm/pull/45)). Es ist noch nicht eingereicht.
- Eine Nutzerrecherche brachte 10 neue Einträge in die Funktionsliste ([#47](https://github.com/smodugno/MyTerm/pull/47)), und die Doku-Seiten wurden aktualisiert ([#49](https://github.com/smodugno/MyTerm/pull/49)).

## Behoben

- **Windows-Downloads starteten auf einem frischen Windows nicht** („VCRUNTIME140.dll was not found“). Die C-Laufzeit wird wieder statisch gelinkt, und der Build prüft das ([#48](https://github.com/smodugno/MyTerm/pull/48)). Geprüft auf Windows Server 2022 mit `--self-check`.
- **macOS meldete Downloads als „beschädigt“.** Die App ist jetzt als Ganzes ad hoc signiert, also zeigt macOS die übliche Meldung „kann nicht überprüft werden“, bis Builds notarisiert sind ([#54](https://github.com/smodugno/MyTerm/pull/54)).
- **Diktat und synthetische Eingaben in RDP-Tabs** kamen in Windows-Konsolen nur als einzelne Buchstaben an. Live geprüft gegen Windows Server 2022 ([#46](https://github.com/smodugno/MyTerm/pull/46)).
- **SFTP auf langsamen Leitungen** bricht nicht mehr mitten in der Übertragung mit „Timeout“ ab, und Cancel greift bei einer hängenden Leitung. Uploads bei emulierten 50 ms stiegen von 6,4 auf 22,3 MiB/s ([#55](https://github.com/smodugno/MyTerm/pull/55)).
- Die eingebaute SSH-Engine lehnt Kanäle ab, die der Server öffnet, wenn MyTerm sie nicht angefordert hat ([#50](https://github.com/smodugno/MyTerm/pull/50)).
- Die Zeile „..“ und ausgerichtete Spalten im Files-Bereich sowie umbrechender Text auf der Startseite kamen erst jetzt in einen Download, mit dem Vorschau-Build vom 30. November ([80e4ddb](https://github.com/smodugno/MyTerm/commit/80e4ddb), [ef9d779](https://github.com/smodugno/MyTerm/commit/ef9d779)).
- Ein wackliger X11-Test in CI ([#59](https://github.com/smodugno/MyTerm/pull/59)).

**Im Review:** Links im Terminal, ein Tab-Menü, Logging-Einstellungen, ZMODEM und gemerkte Passwörter.

## Noch nicht getestet

Windows 10 und 11 auf dem Desktop (nur Windows Server) und die Linux-Pakete von Hand. SFTP über eine echte WAN-Leitung oder von Windows aus. X11 von Windows- oder Linux-Clients. Der Tab für SSH-Schlüssel unter Windows und auf dem Bildschirm. Deploy gegen Netzwerkgeräte. Die macOS-Meldung auf dem Bildschirm. Die Zertifizierung durch den Microsoft Store.

Ausprobiert? Sagen Sie uns in einem [Issue](https://github.com/smodugno/MyTerm/issues), was funktioniert hat.
