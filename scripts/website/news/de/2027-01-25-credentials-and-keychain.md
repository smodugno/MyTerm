---
title: Zugangsdaten liegen im Schlüsselbund des Betriebssystems, nirgendwo sonst
slug: credentials-and-keychain
publish: 2027-01-25
summary: Benannte Zugangsdaten nur im Schlüsselbund, in der Anmeldeinformationsverwaltung oder im Secret Service, klare Regeln fürs Senden und Passwortmanager-CLIs.
source: ee3c5684a803
---

Ein Terminal, das Passwörter speichert, muss zwei Fragen beantworten: wo sie liegen und wann sie es verlassen dürfen. Die Antworten von MyTerm kamen am 27. November 2026.

## Wo: im Geheimnisspeicher des Betriebssystems, ohne Ausweichlösung

Das Vault-Crate ([033d0b0](https://github.com/smodugno/MyTerm/commit/033d0b0)) speichert Geheimnisse im macOS-Schlüsselbund (als Einträge, die nicht synchronisiert werden), in der Windows-Anmeldeinformationsverwaltung oder im Linux Secret Service. Auf keinem Betriebssystem gibt es eine Ausweichlösung in einer Datei. Läuft auf einem Linux-Desktop kein Secret Service, sagt MyTerm, dass der Speicher nicht verfügbar ist, und speichert nichts, statt eine Datei zu schreiben. Im Speicher wird ein Geheimnis beim Freigeben genullt und in Debug-Ausgaben geschwärzt. Die Entscheidung ist in [ADR-0003](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0003-vault-keychain.md) festgehalten.

Ein Zugangsdatensatz hat einen Namen, einen Login und einen **Host-Geltungsbereich**: die Hosts, für die er verwendet werden darf. Der Geltungsbereich steht im Schlüsselbund-Eintrag selbst; die einfache Einstellungsdatei führt nur einen Index der Namen. Der Tab Credentials legt Zugangsdaten an, ändert und löscht sie und zählt, wie viele Sessions jeden einzelnen nutzen. Geheimnisse werden in maskierte Felder eingegeben, die direkt nach Gebrauch geleert und nie wieder angezeigt werden ([7285d3c](https://github.com/smodugno/MyTerm/commit/7285d3c)). Im Session-Editor wählt „Sign in with“ zwischen SSH-Schlüsseln und Agent oder einem benannten Zugangsdatensatz.

## Wann: gespeicherte Passwörter bei der Anmeldung

Bei Tabs mit der eingebauten SSH-Engine wird ein gespeichertes Passwort nur dann für Sie gesendet, wenn alles Folgende zutrifft ([c767083](https://github.com/smodugno/MyTerm/commit/c767083)):

- es ist die eigene Passwortabfrage des Zielhosts, nie die eines Jump-Hosts und nie eine keyboard-interactive-Frage;
- Host, Port und Benutzer passen zum Geltungsbereich des Zugangsdatensatzes;
- der Host-Key ist bereits bekannt, die erste Verbindung zu einem neuen Schlüssel bekommt also nie ein gespeichertes Passwort;
- es wurde auf dieser Verbindung noch nicht gesendet.

Lehnt der Server es ab, wird der Zugangsdatensatz als abgelehnt markiert und nie wieder gesendet. Sie bekommen die normale Passwortkarte mit dem Hinweis, dass das gespeicherte Passwort dieses Datensatzes abgewiesen wurde. Zugangsdaten mit „Confirm before use“ fragen vorher im Bereich nach.

## Passwortmanager

Ein Zugangsdatensatz kann auch auf 1Password (eine `op://`-Referenz), Bitwarden (eine Eintrags-ID mit einer bestehenden `bw unlock`-Sitzung) oder KeePassXC (eine `.kdbx`-Datei und ein Eintrag) verweisen. MyTerm fragt nie nach dem Master-Passwort eines Passwortmanagers. Das Datenbankpasswort von KeePassXC geht ausschließlich über die Standardeingabe an `keepassxc-cli` ([b6ad532](https://github.com/smodugno/MyTerm/commit/b6ad532)).

Die CLI des Herstellers wird als etwas behandelt, das Ihnen untergeschoben werden könnte ([b823ba1](https://github.com/smodugno/MyTerm/commit/b823ba1)). Ihre Datei und Ordner müssen Ihnen oder root gehören und dürfen für andere nicht beschreibbar sein. Ihre Identität wird festgeschrieben und Ihnen einmal zur Bestätigung gezeigt, und jede Änderung blockiert den nächsten Aufruf. Sie läuft mit minimaler Umgebung, außerhalb des UI-Threads und mit Zeitlimit. Geheimnisse werden nur bei Bedarf abgerufen, nie zwischengespeichert, und ein Fehlschlag weicht nie auf ein anderes Geheimnis aus. Die Schaltfläche Test sagt nur „OK, a secret was received“.

## Ehrlicher Stand

Stand 28. November 2026: Zugangsdaten aus Passwortmanagern werden bei der Anmeldung noch nicht verwendet, und die App sagt das. Sie wurden noch nicht mit den echten CLIs ausprobiert und sind unter Windows abgeschaltet. Die Geheimnisspeicher für Windows und Linux werden in der CI kompiliert, wurden aber noch nicht auf einem echten Desktop geprüft. Siehe VAULT-001, VAULT-101 und VAULT-102 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
