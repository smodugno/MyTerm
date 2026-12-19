---
title: Files und der zweispaltige Commander
slug: files-and-commander
publish: 2026-12-21
summary: SFTP über die eigene Verbindung des Terminals, Übertragungen, die geprüft werden, bevor sie als fertig gelten, und ein Commander mit Total-Commander-Tasten.
source: f5ae291d08c0
---

Wenn Sie in MyTerm einen SSH-Tab öffnen, arbeitet das Files-Dock daneben über dieselbe Verbindung: keine zweite Anmeldung und keine zweite Host-Key-Frage. Dieser Beitrag zeigt, wie das funktioniert und was „fertig“ bei einer Übertragung bedeutet.

## Files über die Verbindung des Tabs

Die erste Version kam am 27. November 2026 und nutzte den Control-Socket des System-OpenSSH ([6001002](https://github.com/smodugno/MyTerm/commit/6001002)). Am 28. November kam die eingebaute SSH-Engine hinzu, bei der SFTP als neuer Kanal auf der Verbindung des Tabs geöffnet wird ([588d0bf](https://github.com/smodugno/MyTerm/commit/588d0bf)). Fällt dieser Kanal aus, meldet das nur Files und bietet Reconnect an. Das Terminal arbeitet weiter.

Files öffnet sich jetzt auch von selbst. Sobald die Shell eines SSH-Tabs läuft, versucht MyTerm im Hintergrund SFTP. Auf einem Linux- oder Unix-Server öffnet sich das Dock in Ihrem Home-Verzeichnis. Auf einem Switch, Router oder einer Firewall ohne SFTP bleibt es geschlossen, ohne Fehlermeldung. Öffnen Sie es dort von Hand, sagt es „This device has no SFTP“. View > „Open Files automatically“ schaltet das ab.

Das Dock ist an einen ausdrücklich angegebenen Host und eine Identität gebunden. Es errät nie aus dem Prompt-Text, wo Sie sich befinden.

## Was eine abgeschlossene Übertragung bedeutet

Eine Übertragung wird erst als abgeschlossen gemeldet, nachdem sie geprüft wurde ([b58a6f4](https://github.com/smodugno/MyTerm/commit/b58a6f4), [f7290fc](https://github.com/smodugno/MyTerm/commit/f7290fc)):

1. Die Daten gehen in eine neue, zufällig benannte, versteckte temporäre Datei neben dem Ziel. In eine vorhandene Datei wird nie geschrieben.
2. Größe und Änderungszeit werden geprüft. Die SHA-256-Prüfung ist standardmäßig aktiv: Sie führt `sha256sum` oder `shasum` über dieselbe Verbindung aus, mit dem Pfad auf stdin und nie in der Befehlszeile.
3. Erst dann wird die Datei an ihren Platz verschoben. Ein neuer Name kann keine Datei überschreiben, die inzwischen aufgetaucht ist, und ein Ersatz behält die Rechte der alten Datei.

Existiert das Ziel bereits, nennt eine Karte Host und vollständigen Pfad mit Größe und Datum beider Seiten. Sie bietet Skip, Rename, Newer only und Overwrite an, mit „apply to all“ für den ganzen Stapel ([101c56d](https://github.com/smodugno/MyTerm/commit/101c56d)). Ordner werden mit ihrem gesamten Inhalt kopiert, Links werden nie verfolgt, und der Durchlauf stoppt bei 100.000 Einträgen oder 64 Ebenen und sagt das auch ([170bbf8](https://github.com/smodugno/MyTerm/commit/170bbf8)).

## Der Commander

Am 28. November kam Tools > „Open in Commander“ hinzu ([f6e63d2](https://github.com/smodugno/MyTerm/commit/f6e63d2)). Es öffnet einen Tab mit diesem Computer links und dem Server rechts, über die bestehende Verbindung des SSH-Tabs. Die Tasten sind die von Total Commander: Tab wechselt das Panel, F5 kopiert, F6 verschiebt, F7 legt einen Ordner an, F8 löscht und F2 benennt um. Dateien lassen sich auch zwischen den Panels ziehen.

Jedes Kopieren, Verschieben und Löschen zeigt eine Karte, die beide Seiten nennt, und in der Produktion braucht es einen zweiten Druck. Beim Verschieben wird jedes Original erst entfernt, nachdem seine Kopie verifiziert wurde. Lokales Löschen landet unter macOS 15 und neuer im Papierkorb, unter Linux, wenn `gio` installiert ist. Anderswo sagt die Karte, dass das Löschen endgültig ist. Files und der Commander teilen sich eine Übertragungswarteschlange, und jeder übernimmt die Umgebung aus seinem eigenen Bereich ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

## Grenzen

Stand 28. November 2026 braucht SFTP unter Windows die eingebaute Engine, und den Commander hat unter Windows und Linux noch niemand mit eigenen Augen geprüft. Die Übertragungsfunktionen sind als teilweise umgesetzt markiert (SFTP-001, SFTP-005 und XFER-002 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)).
