---
title: Farbige Ausgabe: Standard, Rich und ein Kontrastschutz
slug: output-colouring
publish: 2027-01-11
summary: MyTerm färbt Fehler, Warnungen und Zustandswechsel in einfacher Terminalausgabe ein. Zwei Profile, Syslog-Schweregrade und Farben, die lesbar bleiben müssen.
image: assets/crops/highlight-detail.png
image_alt: Log eines lokalen Terminals mit hervorgehobenen Fehlern, Warnungen und Zustandswechseln.
image_full: assets/shots1120/terminal-highlight-dark.png
image_caption: Farbige Ausgabe in einem lokalen Terminal. Fiktive Demodaten.
source: fc376a57b5eb
---

Vieles, was Netzwerk- und Systemingenieure den ganzen Tag lesen, ist ungefärbter Text: Syslog, `show`-Befehle, Service-Logs. MyTerm kann diese Ausgabe nach Bedeutung einfärben. Der erste Teil kam am 28. November 2026 ([d0bad0f](https://github.com/smodugno/MyTerm/commit/d0bad0f), auf Basis der Regel-Engine in [5391e01](https://github.com/smodugno/MyTerm/commit/5391e01)), die Profile folgten am selben Nachmittag.

## Was eingefärbt wird und was nicht

Der Schalter ist Settings > Terminal > Highlight output, standardmäßig aktiv. Drei Regeln sorgen dafür, dass er nicht stört:

- Verändert wird nur Text, den der Server in der Standardfarbe gelassen hat. Färbt ein Programm seine Ausgabe selbst, gewinnen dessen Farben.
- In Vollbildprogrammen (dem alternativen Bildschirm) wird nichts gezeichnet, `vim`, `htop` und `less` sehen also aus wie immer.
- Es ist nur eine Dekoration auf dem Bildschirm. Kopierter Text und Session-Logs bleiben unverändert.

## Zwei Profile

Die erste Version markierte zu viel. Bei einer Sammlung von 101 Beispielzeilen zeichnete sie etwa 160 farbige Abschnitte pro 100 Zeilen. Damit wird alles zum Alarm. Am 28. November wurden die Regeln in Profile aufgeteilt ([5662d75](https://github.com/smodugno/MyTerm/commit/5662d75), [27d72c6](https://github.com/smodugno/MyTerm/commit/27d72c6)):

- **Standard** (die Vorgabe): Fehler, Warnungen, Zustandswechsel auf up oder established und dezente Zeitstempel. 59 Abschnitte pro 100 Zeilen bei derselben Sammlung.
- **Rich** (Settings > Terminal > Rich colouring): zusätzlich IPv4- und IPv6-Adressen, MAC-Adressen, Schnittstellennamen wie `Gi0/1`, `eth0` oder `ae1.100`, URLs und allgemeine Erfolgswörter. 150 Abschnitte pro 100 Zeilen.

Routinewörter sind kein Alarm mehr: `idle`, `notice`, `blocked`, `drop`, ein alleinstehendes `down` und `0 errors` werden nicht mehr rot gemalt.

Für Netzwerkgeräte werden Syslog-Tags von Cisco und Arista der Form `%FACILITY-SEVERITY-MNEMONIC` nach Schweregrad gelesen: 0 bis 3 sind Fehler, 4 ist eine Warnung, 5 bis 7 bleiben ungefärbt ([90ccea3](https://github.com/smodugno/MyTerm/commit/90ccea3)). Auslöser war `%LINK-3-UPDOWN`, das ungefärbt auf dem Bildschirm erschien.

## Der Kontrastschutz

Die Farben sind nicht fest vorgegeben. Jede Bedeutung (Fehler, Warnung, Erfolg, Adresse, Schnittstelle, URL) wird auf eine der eigenen ANSI-Farben des Terminalschemas abgebildet, sodass ein eigenes Schema stimmig bleibt. Bevor eine Farbe verwendet wird, muss sie gegenüber dem Hintergrund einen Kontrast von 4,5:1 erreichen. Gelingt das nicht, werden normale und helle Variante getauscht, und besteht keine von beiden, wird nichts gezeichnet. Gedämpfter Text wie Zeitstempel wird mit mindestens 5:1 aus Vorder- und Hintergrund abgeleitet, statt die oft zu dunkle ANSI-Farbe 8 zu nutzen. Die ermittelten Farben werden pro Palette zwischengespeichert, ein Frame berechnet also nichts Neues.

## Noch nicht fertig

Stand 28. November 2026: das Laden einer eigenen Regeldatei in der App, ein Schalter pro Session oder Ordner, Regelsätze für Junos, FortiOS, PAN-OS und Check Point sowie ein Benchmark der Frame-Zeit. All das sind offene Punkte unter TERM-015 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
