---
title: Ein FTP- und FTPS-Client, der nie herabstuft
slug: ftp-and-ftps
publish: 2027-02-22
summary: Die eigene FTP/FTPS-Engine von MyTerm: TLS ist Pflicht, außer Sie wollen einfaches FTP, keine Befehlsinjektion über Dateinamen und ehrliche Prüfstufen.
source: c8ddc840591a
---

FTP ist alt, aber viele Appliances, Hosting-Panels und Datei-Ablagen sprechen es noch. Am 28. November 2026 bekam MyTerm einen eigenen FTP- und FTPS-Client, geschrieben auf tokio und rustls statt auf einer vorhandenen FTP-Bibliothek. Die Gründe stehen in [ADR-0007](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0007-ftp-own-client.md).

Zuerst der Stand. **Stand 28. November 2026 ist das eine Engine, keine Funktion, die Sie anklicken können.** Sie sitzt hinter derselben Übertragungs-Engine wie SFTP, aber eine FTP-Session gibt es in der App noch nicht.

## Der Protokollkern

Der Kern kam mit [d51e6f4](https://github.com/smodugno/MyTerm/commit/d51e6f4), mit 33 Unit-Tests und 16 Tests gegen einen FTP/FTPS-Mock-Server im selben Prozess.

- **Explizites FTPS ohne Weg nach unten.** AUTH TLS, dann PBSZ 0 und PROT P sind Pflicht. Lehnt der Server TLS ab, wird die Verbindung geschlossen, bevor das Passwort gesendet wird. Einfaches FTP gibt es nur als ausdrücklichen Modus „unencrypted“.
- **Zertifikate prüft das Betriebssystem.** Ein selbstsigniertes Zertifikat wird mit Subject, Namen, Gültigkeit und SHA-256 angezeigt, damit Sie ihm für genau diesen Host und Port vertrauen können. Ein geändertes Zertifikat führt zum harten Abbruch. Datenverbindungen nutzen die TLS-Sitzung der Steuerverbindung weiter und müssen dasselbe Zertifikat vorlegen.
- **Keine Injektion über Namen.** Ein Dateiname mit Zeilenumbruch wird abgelehnt, statt zum zweiten Befehl zu werden, und LIST bekommt nie ein Pfadargument.
- **Kein Vertrauen in die Adresse des Servers.** EPSV kommt zuerst. In einer PASV-Antwort wird die Adresse ignoriert und stattdessen der Server verwendet, mit dem Sie tatsächlich verbunden sind.
- Passwörter erscheinen nie in Fehlern oder Logs, und Dateinamen, die nicht UTF-8 sind, bleiben Byte für Byte erhalten.

## Ehrliche Prüfung

Das FTP-Backend ([0f61028](https://github.com/smodugno/MyTerm/commit/0f61028)) nutzt dieselben temporären Dateien, Konfliktfragen und Ordnerkopien wie SFTP. FTP kann weniger versprechen als SFTP, und die Engine sagt das, statt so zu tun als ob:

- ein Upload gilt als „checked by name“, weil FTP keine offenen Datei-Handles hat, gegen die man prüfen könnte;
- „SHA-256 verified“ gilt nur auf Servern, die `HASH SHA-256` oder `XSHA256` anbieten, nie MD5 oder CRC; sonst heißt es „size verified“;
- auf einem Server, der überhaupt keine Dateien umbenennen kann, stoppt ein Upload, bevor er etwas schreibt, und fragt, bevor er die Datei an Ort und Stelle schreibt. Von selbst tut er das nie.

## Öffentliche Server

Am selben Tag führte ein nur lesendes Prüfprogramm eine anonyme Anmeldung, eine Auflistung, SIZE, MDTM und einen kleinen Download gegen öffentliche Mirrors aus ([925704f](https://github.com/smodugno/MyTerm/commit/925704f); Ergebnisse in [FTP_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/FTP_INTEROP_2026-11-28.md)). Explizites FTPS funktionierte auf einem Server durchgehend, mit TLS 1.3 auf beiden Verbindungen. Einfaches FTP funktionierte auf vier Servern, sowohl mit MLSD als auch mit klassischen LIST-Auflistungen. Server ohne TLS wurden vor dem Passwort verlassen. Ein Server schickt jedem Client einen Handshake-Fehler; die Fehlermeldung sagt jetzt, dass der Server den Handshake beendet hat und kein Passwort gesendet wurde.

Ein Folgepunkt aus diesem Durchlauf wurde zu einer Korrektur ([3d75aac](https://github.com/smodugno/MyTerm/commit/3d75aac)). Eine tote erste Adresse, etwa IPv6, das Pakete stillschweigend verwirft, kostete bisher das volle Zeitlimit von 15 Sekunden. Verbindungsversuche starten jetzt im Abstand von 250 ms, im Stil von RFC 8305, und der erste, der sich verbindet, gewinnt.

## Noch nicht fertig

Noch offen: die FTP-Session in der App, Uploads auf echten Servern (öffentliche Mirrors sind nur lesbar, daher sind Testcontainer geplant) und Prüfungen unter Windows und Linux. Stand: PROTO-006 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
