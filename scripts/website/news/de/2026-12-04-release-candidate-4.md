---
title: MyTerm 0.1.0-rc.4: Dutzende Tabs ohne „Too many open files“ und Open all mit vier Hosts gleichzeitig
slug: release-candidate-4
publish: 2026-12-04
kind: announcement
summary: RC4 hebt das Limit offener Dateien an: Dutzende Tabs scheitern nicht mehr mit „Too many open files“, und Open all meldet wirklich vier Hosts zugleich an.
source: 9892a38e69b1
---

[MyTerm v0.1.0-rc.4](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4) wurde am 4. Dezember 2026 auf GitHub veröffentlicht. Es behebt die beiden bekannten Probleme von [RC3](/news/release-candidate-3), die beide bei Tests von Hand an RC3 unter macOS aufgefallen sind, und ändert sonst nichts. Es ist weiterhin ein Pre-Release: Eine stabile Version gibt es noch nicht.

## Herunterladen und prüfen

Auf der [Release-Seite](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4): `.dmg` und `.zip` für Macs mit Apple Silicon, `.msi` und portables `.zip` für Windows x64, `.deb`, `.rpm`, AppImage und `.tar.gz` für Linux x64. Die Mac-App ist signiert und von Apple notarisiert; die Dateien für Windows und Linux sind noch nicht codesigniert, deshalb warnt Windows SmartScreen. Prüfen Sie jede Datei gegen `SHA256SUMS` ([so geht's](/articles/is-MyTerm-safe-to-install)).

## Behoben

### Dutzende Tabs ohne „Too many open files“

Mit 47 offenen Tabs (30 SSH-Sessions aus **Open all** und 17 lokale Shells) scheiterte die nächste lokale Shell mit „Too many open files (os error 24)“, und beim erneuten Versuch gleich wieder. Eine Mac-App, die aus dem Finder oder dem Dock gestartet wird, bekommt ein Soft-Limit von 256 offenen Dateien, und MyTerm hat es nie angehoben, obwohl jeder Terminal-Tab einige Dateideskriptoren belegt. Jetzt hebt MyTerm unter macOS und Linux beim Start sein eigenes Soft-Limit an, bis zum Hard-Limit, aber höchstens auf 10.240. Es senkt das Limit nie, und der Start scheitert nie daran. Windows kennt kein solches Limit ([#129](https://github.com/smodugno/MyTerm/pull/129)).

### Open all meldet vier Hosts gleichzeitig an

**Open all** auf einem Ordner mit 12 Hosts zeigte vier als verbindend und acht als wartend an, und doch sah der Server alle 12 Verbindungen, bevor überhaupt ein Passwort eingegeben war. Schlug ein Passwort immer wieder fehl, hielt nichts an. Vier gleichzeitig ist in echten Netzen wichtig: OpenSSH beginnt, nicht authentifizierte Verbindungen jenseits seiner Einstellung `MaxStartups` abzulehnen, und ein falsches Passwort, das auf vielen Hosts probiert wird, kann ein Konto sperren. Jetzt behält ein Tab seinen Platz, bis seine Anmeldung endet: angemeldet, fehlgeschlagen, keine Versuche mehr, getrennt oder geschlossen. Auch eine noch offene Passwortabfrage hält den Platz. Eine fehlgeschlagene Anmeldung pausiert den Rest, mit **Resume** und **Cancel the rest**, selbst wenn Sie diese Leiste geschlossen hatten. PROD-Sessions kommen nie in die Warteschlange ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Verbessert

- Jeder Terminal-Tab belegt einen Dateideskriptor weniger: 4 statt 5 unter macOS, gemessen von einem Test ([#129](https://github.com/smodugno/MyTerm/pull/129)).
- Wird das Limit trotzdem erreicht, nennt die Meldung es und die Zahl der offenen Terminals und schlägt vor, Tabs zu schließen.
- Ein pausiertes **Open all**, bei dem nichts mehr läuft, stoppt seinen Timer, sodass ein untätiges Fenster keine Arbeit verrichtet ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Neu

- `MyTerm_DEBUG_FDS=1` gibt das Limit offener Dateien vor und nach dem Anheben aus, für Fehlerberichte.

## Noch nicht getestet

- Beide Korrekturen haben Regressionstests: Einer senkt das Limit auf 256 und öffnet dann 70 lokale Terminal-Sessions; der andere zählt angenommene Verbindungen in einem simulierten Lab und schlägt mit dem alten Code fehl, weil er 12 statt 4 zählt.
- Noch nicht von Hand wiederholt: die signierte App aus dem Finder mit 47 oder mehr echten Tabs und **Open all** gegen einen echten SSH-Server mit falschem Passwort.
- Windows und Linux: für diese Korrekturen nur CI.

Sie arbeiten mit großen Host-Beständen? Lesen Sie unseren Leitfaden zum [Verwalten vieler SSH-Sessions](/docs/guides/manage-many-ssh-sessions), und schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions), was Ihnen auffällt.
