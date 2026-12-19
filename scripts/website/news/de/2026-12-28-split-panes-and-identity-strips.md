---
title: Geteilte Bereiche, Multi-Input und ein Identitätsstreifen pro Bereich
slug: split-panes-and-identity-strips
publish: 2026-12-28
summary: Bis zu neun Bereiche pro Tab auf einer SSH-Verbindung, Eingabe in alle gleichzeitig, ohne versehentlich die Produktion zu treffen, und ein Streifen pro Bereich.
image: assets/crops/split-detail.png
image_alt: Zwei lokale zsh-Bereiche nebeneinander, jeder mit eigenem Identitätsstreifen.
image_full: assets/shots1120/terminal-split-dark.png
image_caption: Zwei Bereiche in einem Tab, jeder mit eigenem Identitätsstreifen. Fiktive Demodaten.
source: 68c0f76f7f5e
---

Geteilte Bereiche kamen am 27. November 2026 in MyTerm ([05543fd](https://github.com/smodugno/MyTerm/commit/05543fd)), und die Art, wie jeder Bereich seine Identität zeigt, wurde am 28. November überarbeitet.

## Teilen

Ein Tab nimmt bis zu neun Bereiche auf, angeordnet in Spalten, Zeilen oder einem Raster (Change Split Layout wechselt zwischen ihnen).

| Aktion | macOS | Windows und Linux |
|---|---|---|
| Rechts teilen | ⌘D | Alt+Shift+= |
| Unten teilen | ⌘⇧D | Alt+Shift+- |
| Nächster / vorheriger Bereich | ⌘] / ⌘[ | über die Befehlspalette |
| Fokussierten Bereich schließen | ⌘W | Ctrl+Shift+W |

Sie können einen Bereich auch anklicken, um ihn zu fokussieren. Bei SSH-Tabs nutzt eine Teilung die Verbindung des Tabs weiter, der neue Bereich öffnet also eine Shell ohne zweite Anmeldung. Das wurde mit drei Bereichen gegen eine Labor-VM geprüft.

Das Schließen eines einzelnen laufenden Bereichs in einer Teilung fragt vorher nach, genau wie das Schließen eines Tabs mit laufenden Sessions.

## Multi-Input

Multi-Input (⌘⌥I unter macOS, Ctrl+Shift+I unter Windows und Linux) tippt in alle Bereiche des Tabs gleichzeitig: Tasten, Text aus Eingabemethoden und bestätigtes Einfügen. Jeder beteiligte Bereich bekommt eine Umrandung und ein Abzeichen MULTI-INPUT, und ein dauerhafter Streifen sagt, wie viele Bereiche beteiligt sind, und hat eine Schaltfläche Stop.

Produktivbereiche sind standardmäßig ausgenommen. Sie beziehen sie mit einem bewussten zweiten Klick ein, und ein eigener Ring zeigt, welche Bereiche beteiligt sind, damit er nicht mit dem Tastaturfokus verwechselt wird ([cd56c0b](https://github.com/smodugno/MyTerm/commit/cd56c0b)). Multi-Input hat jetzt außerdem eine eigene Farbe statt des Staging-Orange, sodass „Eingabe in viele Bereiche“ und „das ist Staging“ nicht mehr gleich aussehen.

## Ein Streifen pro Bereich

Seit dem 28. November beginnt der Identitätsstreifen jedes Bereichs mit einer eigenen Umgebungsplakette und einem eigenen Band ([c281596](https://github.com/smodugno/MyTerm/commit/c281596)). Ein Tab kann einen Staging-Bereich und einen Produktivbereich nebeneinander enthalten. Der Tab zeigt den kritischsten davon, und die Statusleiste folgt dem fokussierten Bereich. Der fokussierte Bereich ist durch eine Akzentlinie gekennzeichnet statt durch einen Rahmen um den ganzen Bereich ([f8488b5](https://github.com/smodugno/MyTerm/commit/f8488b5)). Das Files-Dock und der Commander übernehmen ihre Umgebung aus ihrem eigenen Bereich, nicht aus dem Tab ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

Bei der Prüfung fiel ein echter Fehler auf: Bei einem langen Pfad zum Home-Verzeichnis war der Ersatzpfad für den OpenSSH-Control-Socket im temporären Ordner von macOS länger als die Grenze von 104 Bytes für Socket-Pfade, und ssh scheiterte mit „ControlPath too long“. MyTerm probiert jetzt Kandidatenpfade durch, bis einer passt, zuletzt ein auf den Besitzer geprüftes `/tmp`.

## Noch nicht fertig

Stand 28. November 2026 sind Teilungen flach: Es gibt keine verschachtelten Teilungsbäume, keinen Fokuswechsel nach Richtung, keine Größenänderung per Ziehen, und Layouts werden nicht gespeichert und wiederhergestellt. Das ist unter TERM-004 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml) aufgeführt.
