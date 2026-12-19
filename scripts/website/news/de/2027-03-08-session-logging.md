---
title: Session-Logging, das laut scheitert
slug: session-logging
publish: 2027-03-08
summary: Logs pro Bereich als Plain oder Raw, mit Zeitstempeln, sicheren Dateinamen und Rotation, eine LOG-Plakette im Streifen und eine optionale Eingabesperre.
source: d3131f33174b
---

Ein Session-Log ist nur nützlich, wenn Sie sich darauf verlassen können, dass es vollständig ist. Das schlimmste Log ist das, das vor einer Stunde stillschweigend aufgehört hat. Das Session-Logging von MyTerm kam am 28. November 2026 ([8084000](https://github.com/smodugno/MyTerm/commit/8084000) für die Logging-Engine, [9d4ab3d](https://github.com/smodugno/MyTerm/commit/9d4ab3d) für die App) und ist darauf ausgelegt, nicht still zu versagen.

## Einschalten

Pane > „Start or stop logging“ (auch in der Befehlspalette) protokolliert einen Bereich. Settings > Logging schaltet es für jeden neuen Bereich ein. Standardmäßig ist es aus. Logging funktioniert für lokale Shells unter macOS und Linux sowie für SSH-, Telnet- und serielle Sessions.

Die Einstellungen:

- **Ordner:** standardmäßig der Ordner `logs` im Datenordner von MyTerm.
- **Vorlage für Dateinamen:** `{folder}/{session}_{date}_{time}.log`, auch mit `{host}`, `{user}` und `{pid}`. Zeichen, die das Betriebssystem nicht erlaubt, werden zu `_`, reservierte Windows-Namen werden ersetzt, Nicht-ASCII bleibt erhalten, und keine Vorlage kann aus dem Log-Ordner hinauszeigen ([f36583c](https://github.com/smodugno/MyTerm/commit/f36583c) hat diese Regel für Windows verschärft).
- **Plain oder Raw.** Plain ist der Text, wie Sie ihn gesehen haben, mit entfernten Escape-Sequenzen und angewendeten Wagenrückläufen und Rückschritten. Raw ist jedes Byte.
- **Zeitstempel** pro Zeile im Format ISO 8601, in Ortszeit oder UTC.
- **Rotation** in eine neue Datei nach 10 MB, 100 MB oder 1 GB, immer am Ende einer Zeile, nie mittendrin.

## Was protokolliert wird und was nicht

Protokolliert wird nur, was der Bereich **empfängt**. Einen Eingabepfad gibt es gar nicht, ein Passwort, das an einer Abfrage ohne Echo eingetippt wird, landet also nie im Log. Ein Test prüft genau das mit einem Passwort, das an einer `stty -echo`-Abfrage eingegeben wird. Log-Dateien werden privat angelegt (0600, Ordner 0700) und nie über einen symbolischen Link geschrieben. Der Demo-Modus protokolliert nie.

## Laut scheitern

Während protokolliert wird, zeigt der Identitätsstreifen **LOG**. Schlägt das Schreiben fehl, weil die Platte voll ist, die Berechtigung fehlt, der Ordner entfernt wurde oder die Platte nicht hinterherkommt, wechselt der Streifen auf **LOG FAILED** mit Retry und Stop, und es erscheint eine Warnung, die bleibt, bis Sie sie schließen.

Für auditierte Arbeit gibt es „Lock input if logging fails“. Ist das aktiv, erreicht nichts, was Sie tippen oder einfügen, die Session, bis das Logging wieder funktioniert oder Sie es stoppen. So können Sie nicht auf einem Host weiterarbeiten, während das Log eine Lücke hat.

Das Terminal wartet nie auf die Platte. Die Session übergibt die Ausgabe an eine begrenzte Warteschlange von 8 MiB, und ein eigener Thread schreibt sie. Stockt die Platte so stark, dass die Warteschlange voll läuft, wird auch das als Fehler gemeldet. Ein Test mit zählendem Allokator prüft, dass das Logging im laufenden Betrieb pro Datenblock nichts allokiert.

## Noch nicht fertig

Stand 28. November 2026 lassen sich lokale Shells unter Windows noch nicht protokollieren; der Befehl sagt das. Das Logging wurde zur Laufzeit unter Windows und Linux noch nicht geprüft, eine wirklich volle Platte wurde nicht getestet (nur ein eingeschleuster Fehler), und einen Performance-Benchmark unter starker Ausgabe gibt es noch nicht. Erzwungenes Logging in Produktivbereichen existiert im Code, aber noch keine Richtliniendatei, die es einschaltet. Stand: TERM-014 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
