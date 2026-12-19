---
title: RDP im Tab: der erste experimentelle Build
slug: rdp-in-a-tab
publish: 2026-11-28
kind: announcement
summary: MyTerm zeigt jetzt einen Windows-Desktop in einem eigenen Tab neben Ihren SSH-Sessions. Experimentell und standardmäßig aus: wie es funktioniert, was fehlt.
source: e29a2f39fafd
---

Bisher öffnete eine RDP-Session den Client Ihres Systems (Windows App unter macOS, `mstsc` unter Windows, FreeRDP oder Remmina unter Linux). Das bleibt die Vorgabe. Neu ist ein zweiter Weg: Der Remote-Desktop öffnet sich **in einem MyTerm-Tab**, mit demselben Identitätsstreifen und denselben Tastaturregeln wie jeder SSH-Bereich.

Er ist experimentell. Schalten Sie ihn unter **Settings → Remote desktop → „Open RDP sessions in a tab“** ein oder pro Session mit **„Open in: MyTerm tab“** im Session-Editor.

## Wie es funktioniert

Das RDP-Protokoll übernimmt [IronRDP](https://github.com/Devolutions/IronRDP), eine Open-Source-Implementierung in Rust, die in einem **eigenen Hilfsprozess pro Tab** läuft ([9c6d93e](https://github.com/smodugno/MyTerm/commit/9c6d93e), [13243c1](https://github.com/smodugno/MyTerm/commit/13243c1)). Ein Server, der den Hilfsprozess zum Absturz bringt, kostet Sie diesen einen Tab, sonst nichts. Die App behandelt alles, was der Hilfsprozess meldet, als nicht vertrauenswürdig, und der Hilfsprozess beendet sich, wenn MyTerm verschwindet.

Neu gezeichnet werden nur geänderte Teile des Desktops, nichts, solange der Tab verborgen ist, und der Remote-Desktop folgt der Fenstergröße, wenn der Server das zulässt. Klicken Sie hinein, um ihm die Tastatur zu geben; ⌘; (macOS) oder Ctrl+Shift+Space holt sie zurück. **Ctrl+Alt+Del** und **Disconnect** sitzen im Streifen.

## Erst das Zertifikat, dann das Passwort

Das ist der Teil, auf den wir am meisten geachtet haben.

- MyTerm prüft das Zertifikat des Servers selbst, mit derselben Prüfung, die auch der FTPS-Client nutzt. Bei der ersten Verbindung sehen Sie das Zertifikat, seinen SHA-256-Fingerprint und den Grund, warum ihm nicht vertraut wird, und **es wurde noch nichts gesendet**. Sie vertrauen ihm für diesen Host und Port, und es wird festgeschrieben. Ändert sich das Zertifikat später, führt das zum harten Abbruch, auch wenn das neue von einer vertrauenswürdigen Stelle signiert ist.
- **Das Passwort wird erst gelesen, nachdem das Zertifikat akzeptiert wurde**, einmal pro Verbindung und nur innerhalb der Authentifizierung auf Netzwerkebene (NLA).
- NLA ist standardmäßig Pflicht. Eine Session kann ausdrücklich TLS ohne NLA erlauben, und dann wird **überhaupt kein Passwort gesendet**; Sie melden sich stattdessen am Anmeldebildschirm von Windows an. Der alte Modus „Standard RDP Security“ wird nie angeboten.
- **„Remember this password in the keychain“** ist standardmäßig aus. Setzen Sie das Häkchen, wird das Passwort erst nach einer erfolgreichen NLA-Anmeldung gespeichert, als benannter Zugangsdatensatz nur für diesen Host. Lehnt der Server ein gespeichertes Passwort später ab, fragt MyTerm Sie erneut; von selbst versucht es nie noch einmal, ein einziges veraltetes Passwort kann also kein Konto sperren.
- Eine Produktiv-Session braucht einen zweiten Druck auf Connect.

Vor der Aufnahme gab es zwei Runden mit Sicherheitskorrekturen ([a958f58](https://github.com/smodugno/MyTerm/commit/a958f58), [7794d4e](https://github.com/smodugno/MyTerm/commit/7794d4e)): Bytes, die vor Beginn der Verschlüsselung im Klartext gesendet werden, werden abgewiesen, und ein Passwort kann nur die Verbindung erreichen, die danach gefragt hat.

## Was getestet wurde

- In der CI bei jeder Änderung: gegen einen echten **xrdp**-Server unter Linux sowie gegen gefälschte Server, die versuchen, die Sicherheitsstufe herabzusetzen.
- Von Hand am 28. November 2026: von macOS zu einer Maschine mit **Windows Server 2022** über NLA. Zertifikatskarte, Desktop, Maus, Tastatur, Größenänderung, Ctrl+Alt+Del und Disconnect funktionierten. Zwei Tastaturfehler tauchten auf und werden behoben: Text, der ohne physische Taste eingegeben wurde (Diktat, manche Auto-Type-Werkzeuge), kam als falscher Buchstabe an, und eine Taste in einer schnellen Folge ging verloren.
- Noch nicht getestet: der Tab auf Windows- und Linux-Desktops und die Kosten pro Frame bei einem belebten Desktop.

## Noch nicht da

Zwischenablage, Laufwerks- und Druckerfreigabe, Audio, mehrere Monitore, RD Gateway, automatisches Wiederverbinden und RDP durch einen SSH-Tunnel im Tab (eine getunnelte Session öffnet vorerst im System-Client). Die Pakete `.deb`, `.rpm`, AppImage und `.msi` bekommen den Hilfsprozess als Nächstes; bis dahin bieten sie den System-Client an.

Schon ausprobiert? Erzählen Sie uns in einem [Issue](https://github.com/smodugno/MyTerm/issues), was funktioniert hat.
