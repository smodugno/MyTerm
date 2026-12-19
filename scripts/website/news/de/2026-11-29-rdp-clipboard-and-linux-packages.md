---
title: Kopieren und Einfügen in RDP-Tabs und Linux-Pakete für mehr Systeme
slug: rdp-clipboard-and-linux-packages
publish: 2026-11-29
kind: announcement
summary: Text und Dateien gehen jetzt in beide Richtungen zwischen Ihrem Rechner und einem RDP-Tab. Dazu Korrekturen für Linux-Pakete und das High-contrast-Design.
source: 8ee8256d808e
---

Diese Arbeit ist in Prüfung und im Test; sie kommt in die nächste Vorschau-Version, sobald die Prüfungen durch sind. Zuerst das Neue, dann die Korrekturen.

## Neu

### Text kopieren und einfügen in RDP-Tabs

Text geht jetzt in beide Richtungen zwischen Ihrem Rechner und der entfernten Sitzung ([501154b](https://github.com/smodugno/MyTerm/commit/501154b)).

- Auf dem Mac oder PC kopieren, in den entfernten Desktop klicken und einfügen. Unter macOS funktionieren **⌘C, ⌘X und ⌘V** auch in der entfernten Sitzung; sie werden als Strg+C/X/V gesendet, wie es Microsofts eigener Mac-Client tut.
- In der entfernten Sitzung kopieren und auf Ihrem Rechner einfügen.
- Ihr Text geht nur hinüber, wenn die Gegenseite ihn anfordert, während der Tab Ihre Tastatur hat; bis 1 MB, nie abgeschnitten.
- Eine Gegenseite, die von sich aus etwas kopiert, kann Ihre Zwischenablage nicht ersetzen: Text kommt dort nur direkt nach Ihrer Arbeit im Tab an. Sonst erscheint **Copy remote text** in der Leiste des Tabs.
- Bei Produktions-Hosts (PROD) geht Ihr Text nur beim Einfügen hinüber, und mehrzeiliges Einfügen braucht einen zweiten Druck.

Von Hand gegen Windows Server 2022 geprüft.

### Dateien in RDP-Tabs und aus ihnen kopieren

Auch Dateien funktionieren, in beide Richtungen ([e3b3dd9](https://github.com/smodugno/MyTerm/commit/e3b3dd9), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

- **Von Ihrem Rechner:** Dateien im Finder oder Explorer kopieren und in einem entfernten Ordner ⌘V oder Strg+V drücken. Sie können Dateien auch auf den entfernten Desktop ziehen oder **Send files…** nutzen. Verlassen Sie den Tab, werden die Dateien aus der entfernten Zwischenablage genommen.
- **Von der Gegenseite:** Dateien dort kopieren; kleine Kopien (bis 256 MB und 200 Dateien) landen in Ihrer Zwischenablage, bereit zum Einfügen im Finder oder Explorer. Größere warten auf **Copy to clipboard** oder **Save remote files…**.
- Nichts wird überschrieben: Eine Datei, die es schon gibt, bekommt einen neuen Namen wie „report (1).pdf". Gefährliche Namen werden übersprungen und aufgelistet. Gespeicherte Dateien werden wie bei einem Browser als heruntergeladen markiert.
- Nicht für PROD-Hosts. Ordner werden noch nicht kopiert.

Gegen Windows Server 2022 geprüft: je zwei Dateien kamen in jede Richtung Byte für Byte an.

### RDP im Tab aus den Linux-Paketen

`.deb`, `.rpm` und AppImage enthalten jetzt den RDP-Helfer, sodass RDP im Tab gleich nach der Installation funktioniert ([65b0e65](https://github.com/smodugno/MyTerm/commit/65b0e65)). Auf einem Rechner ohne eigenen RDP-Client (ohne Remmina oder FreeRDP) öffnen sich RDP-Sitzungen in einem MyTerm-Tab statt mit einer Fehlermeldung ([1a71b27](https://github.com/smodugno/MyTerm/commit/1a71b27)).

## Behoben

- **Linux-Pakete auf älteren Systemen.** Das `.rpm` ließ sich auf Rocky Linux 9 nicht installieren, weil das Programm eine neuere C-Bibliothek brauchte, als RHEL 9, Debian 12 oder Ubuntu 22.04 haben. Es wird jetzt für diese Systeme und neuere gebaut, und der Build prüft das ([388e297](https://github.com/smodugno/MyTerm/commit/388e297)). Auf Rocky Linux 9.9 geprüft: Es installiert sich und startet.
- **Das portable Linux-Archiv auf einem frischen Ubuntu-Desktop.** Das `.tar.gz` startete nicht, weil einer normalen Ubuntu-Installation zwei kleine Tastatur-Bibliotheken fehlen. Archiv und AppImage bringen sie jetzt mit ([e2d7a8a](https://github.com/smodugno/MyTerm/commit/e2d7a8a)).
- **Weißer Text im High-contrast-Design.** Reinweißer Terminaltext wurde schwarz auf schwarz gezeichnet, sodass Befehle und die meiste Ausgabe verschwanden. Unter Linux gefunden; betroffen waren alle Systeme ([c1e37f6](https://github.com/smodugno/MyTerm/commit/c1e37f6)).
- **Zwei Zwischenablage-Korrekturen aus dem Test:** ein veralteter Hinweis „files on the remote clipboard" und Save, das eine noch laufende Kopie in die Zwischenablage abbrach ([0ee3695](https://github.com/smodugno/MyTerm/commit/0ee3695), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

## Noch nicht geprüft

Dateien aus einer Windows-Sitzung kopieren und im Finder einfügen, Kopieren und Einfügen mit xrdp- und GNOME-Servern, Speichern auf USB-Sticks mit FAT oder exFAT und sehr große Kopien.

Ausprobiert? Sagen Sie uns in einem [Issue](https://github.com/smodugno/MyTerm/issues), was funktioniert hat.
