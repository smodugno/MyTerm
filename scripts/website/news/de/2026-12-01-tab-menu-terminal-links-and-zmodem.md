---
title: Ein Tab-Menü, Links im Terminal, ZMODEM und Logging pro Session
slug: tab-menu-terminal-links-and-zmodem
publish: 2026-12-01
kind: announcement
summary: Ein Tab-Menü mit Disconnect, Terminal-Links mit ihrer echten Adresse, ZMODEM, Logging pro Session, gemerkte SSH-Passwörter und eine known_hosts-Korrektur.
source: c2866611fc79
---

Alles hier ist am 1. Dezember 2026 im Hauptzweig gelandet. Neue Funktionen sind erste Ausbaustufen und als teilweise markiert. Alles davon steckt im [Vorschau-Build f1fe4e2 vom 1. Dezember](https://github.com/smodugno/MyTerm/releases/tag/preview-f1fe4e2).

## Neu

### Ein Menü auf jedem Tab

Rechtsklick auf einen Tab oder Shift+F10 darauf ([#57](https://github.com/smodugno/MyTerm/pull/57)):

- **Duplicate**, **Rename** (⌘⇧R unter macOS, sonst Ctrl+Shift+F2), **Edit session**, **Open Files**, **Split right**, **Copy SSH command**.
- **Disconnect** beendet die Verbindung, behält aber den Tab und seine Ausgabe. Erst R oder die Schaltfläche Reconnect verbindet wieder.
- **Close other tabs**, oder die Tabs links oder rechts. PROD-Hosts werden immer genannt.
- Tabs lassen sich per Ziehen umsortieren, oder mit Move tab left und right.

### Links im Terminal und Befehlsmarken

OSC-8-Links (`ls --hyperlink`, `gcc`, `git`) zeigen ihre echte Adresse, bevor sich irgendetwas öffnet ([#53](https://github.com/smodugno/MyTerm/pull/53)). Weblinks öffnen sich mit ⌘-Klick oder Ctrl-Klick; ssh-, mailto- und rdp-Links fragen zuerst; javascript- und data-Links öffnen sich nie. Sendet die Shell OSC-133-Marken, springen Sie zwischen Prompts, fehlgeschlagene Befehle bekommen eine Markierung, und es gibt **Copy last command output** ([Einrichtung der Shell](https://github.com/smodugno/MyTerm/blob/main/docs/user/LINKS_AND_PROMPTS.md)).

### Logging, ZMODEM und Passwörter

- Der Session-Editor hat einen Tab **Logging**: automatisch oder nie protokollieren, Ordner, Dateiname mit Live-Vorschau, anhängen oder neue Datei, reiner Text oder Rohbytes, Zeitstempel. Eingaben werden nie protokolliert. **Edit → Save output to file** oder **as HTML** speichert den Scrollback ([#58](https://github.com/smodugno/MyTerm/pull/58)).
- Starten Sie `sz` oder `rz` auf einem Server, Switch oder einer seriellen Konsole, und der Bereich bietet an, Dateien über das Terminal selbst zu empfangen oder zu senden ([#60](https://github.com/smodugno/MyTerm/pull/60)). Empfangene Dateien ersetzen nie vorhandene.
- Mit dem standardmäßigen System-ssh unter macOS und Linux zeigt eine Passwortabfrage eine Karte mit **Remember this password**, nie vorab angehakt ([#25](https://github.com/smodugno/MyTerm/pull/25)). Wie in MobaXterm meldet sich die gespeicherte Session danach selbst an, aber nur bei einem Host, der schon in known_hosts steht.

### X11 und die Website

- X11 nutzt ein laufendes XQuartz direkt nach der Installation, ohne Abmelden, und bietet **Start XQuartz** an. Hinweise im Bereich verdecken das Terminal nicht mehr ([#62](https://github.com/smodugno/MyTerm/pull/62)).
- Die Website hat [Artikel](/articles/), Anleitungen unter [Docs](/docs/guides/) und eine Seite [Vergleich](/alternatives) mit 12 Programmen, darunter mRemoteNG, Remmina, WindTerm und electerm ([#64](https://github.com/smodugno/MyTerm/pull/64), [#68](https://github.com/smodugno/MyTerm/pull/68)). Der Name des Sprachmenüs enthält jetzt seinen sichtbaren Text, was Lighthouse bemängelt hatte ([#65](https://github.com/smodugno/MyTerm/pull/65)).

## Behoben

- **Windows: Eine Verbindung, die geöffnet wurde, während MyTerm known_hosts speicherte, konnte scheitern.** Schreibende Vorgänge sperren jetzt eine eigene Datei und tauschen known_hosts in einem Schritt aus, und eine nicht lesbare known_hosts stoppt die Verbindung, statt als „keine bekannten Hosts“ zu gelten ([#67](https://github.com/smodugno/MyTerm/pull/67)). Gefunden hat es die Windows-CI.
- Der Session-Editor scrollt wieder, Textfelder nehmen einen Klick irgendwo in ihrem Feld an, und „Edit selected session“ in der Befehlspalette funktioniert ([#57](https://github.com/smodugno/MyTerm/pull/57)).
- Gespeicherte Ausgabe enthält nie die versteckten Befehlsmarken ([03be1dc](https://github.com/smodugno/MyTerm/commit/03be1dc)).

## Noch nicht getestet

Unter macOS auf dem Bildschirm gesehen: Links im Terminal, das Tab-Menü, Rename und Disconnect daraus und das Schließen der Tabs links oder rechts. Noch nicht auf dem Bildschirm gesehen: Tabs ziehen, ⌘⇧R, der Tab Logging, Save output, die X11-Hinweisleiste, die ZMODEM-Karte und die Karte zum Merken des Passworts. Nicht getestet: Windows- und Linux-Desktops, ZMODEM über echtes Telnet, Disconnect gegen einen echten Host, gemerkte Passwörter mit dem System-ssh von Windows (unverändert, es fragt weiter im Terminal).

Ausprobiert? Sagen Sie uns in einem [Issue](https://github.com/smodugno/MyTerm/issues), was funktioniert hat.
