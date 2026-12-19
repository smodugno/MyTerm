---
title: Wo MyTerm steht und wie Sie helfen können
slug: roadmap-and-contributing
publish: 2027-04-12
summary: Der letzte Beitrag der ersten Serie: was der Funktions-Tracker sagt, wie die Roadmap bis 1.0 aussieht und welche Beiträge gerade am meisten helfen.
source: fd4c57dcd3d4
---

Dies ist der zwanzigste wöchentliche Beitrag. Die Serie begann mit der Seite Hosts und ging über SSH, Dateien, Tunnel, Konsolen, Logging und Releases. Jeder Beitrag beschrieb, was zum Zeitpunkt des Schreibens existierte, am 28. November 2026, mit den Commits dahinter. Dieser hier tritt einen Schritt zurück.

## Ehrlich zählen

MyTerm erfasst jede geplante Funktion in einer maschinenlesbaren Datei, [docs/features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml), die auch die Funktionstabellen auf dieser Website speist. Am 28. November 2026 führte sie 200 Funktionen:

- 53 teilweise: Sie funktionieren, aber nicht jeder Abnahmepunkt ist erfüllt oder verifiziert;
- 1 in Arbeit;
- 146 geplant;
- **noch keine als umgesetzt oder verifiziert markiert.**

Die letzte Zeile ist Absicht. In dieser Datei bedeutet `implemented`, dass die Funktion ihre Abnahmekriterien erfüllt, und `verified` verlangt zusätzlich bestandene Tests auf jeder Plattform, für die sie gilt ([ENGINEERING_RULES.md](https://github.com/smodugno/MyTerm/blob/main/docs/ENGINEERING_RULES.md)). Das meiste, was diese Beiträge gezeigt haben, ist echt und nutzbar und nach diesem Maßstab trotzdem nur teilweise fertig. Über diese Zahlen hinaus wird kein Fortschritt in Prozent veröffentlicht.

## Der Weg zu 1.0

Die [Roadmap](https://github.com/smodugno/MyTerm/blob/main/ROADMAP.md) fasst den Umfang von 1.0 in einer Zeile zusammen. Dazu gehören ein schnelles GPU-Terminal und lokale Shells, SSH mit Jump-Hosts, Agent und MFA, Sicherheit bei der Host-Identität und SFTP mit verifizierten Übertragungen. Dann Tunnel, serielle Konsolen, 10.000 Sessions mit Import aus MobaXterm, PuTTY und OpenSSH, Workspaces, Logging, Hervorhebung, die Befehlspalette und signierte Update-Prüfungen, unter macOS, Windows und Linux. Telnet und mosh kommen danach, dann eingebettetes RDP, VNC, X11 und FTP/FTPS in der App und später der Netzwerk-Werkzeugkasten und Enterprise-Funktionen wie eine Richtliniendatei und eine CLI für Automatisierung. Die Roadmap verspricht keine Termine, und jede Stufe ist kostenlos.

Die Lücken, die die früheren Beiträge genannt haben, etwa verschachtelte Teilungen, Regeldateien für farbige Ausgabe, Anmeldung über Passwortmanager, die FTP-Session in der App, Logging von Windows-Shells und Code-Signierung, fallen alle unter diese Meilensteine.

## Wie Sie helfen können

MyTerm steht unter Apache-2.0 und bleibt kostenlos: keine kostenpflichtige Edition, keine Konten, keine Telemetrie. Der [Leitfaden für Beiträge](https://github.com/smodugno/MyTerm/blob/main/CONTRIBUTING.md) sagt, was in dieser Phase am meisten hilft:

1. **Fehlerberichte und echte Arbeitsabläufe.** Wie Sie tatsächlich mit 50 Tabs und ein paar tausend Hosts arbeiten, ist mehr wert als ein Funktionswunsch. Nutzen Sie [GitHub Issues](https://github.com/smodugno/MyTerm/issues) oder [Discussions](https://github.com/smodugno/MyTerm/discussions).
2. **Tests unter Windows und Linux.** Die meisten Zeilen „nicht verifiziert“ in diesen Beiträgen betreffen diese beiden Systeme. Ein Lauf eines Vorschau-Builds auf einer frischen Maschine, schriftlich festgehalten, schließt echte Lücken.
3. **Die Designdokumente** in `docs/` lesen und darauf hinweisen, was falsch ist.
4. **Code**, abgezeichnet nach dem [Developer Certificate of Origin](https://developercertificate.org/), in einem Pull Request mit Conventional Commits und grüner CI auf allen drei Systemen.

Zwei Regeln gelten für jeden Beitrag. Nehmen Sie nie echte Hostnamen, Adressen, Zugangsdaten oder Kundenausgaben auf: Verwenden Sie fiktive Daten, wie es jeder Screenshot in diesen Beiträgen tut. Und behaupten Sie kein Test-, Plattform- oder Benchmark-Ergebnis, das Sie nicht selbst ausgeführt haben. Um MyTerm selbst zu bauen, lesen Sie den [Build-Leitfaden](https://github.com/smodugno/MyTerm/blob/main/docs/BUILD_GUIDE.md). Sicherheitsprobleme laufen über die [Sicherheitsrichtlinie](https://github.com/smodugno/MyTerm/blob/main/SECURITY.md), nicht über ein öffentliches Issue.

Danke fürs Lesen. Neuigkeiten gibt es weiterhin im [Atom-Feed](/news.xml), und das vollständige Entwicklungsprotokoll steht auf der [News-Seite](/news).
