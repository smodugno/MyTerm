---
title: Ruhigere Umgebungsfarben und ein sanfteres helles Theme
slug: calmer-colours-and-light-theme
publish: 2027-01-18
summary: Nur Produktion behält in Listen die rote Markierung, Staging und Lab wurden ruhiger, das helle Theme verlor sein reines Weiß, mit Kontrasttests auch bei Hover.
image: assets/crops/hero-hosts-light.png
image_alt: Gut lesbarer heller Ausschnitt der Seite Hosts mit Suche und Karten mit den Markierungen PROD und STG.
image_full: assets/shots1120/hosts-light.png
image_caption: Die Seite Hosts im hellen Theme. Fiktive Demodaten.
source: 89d61db96ba7
---

Wenn jede Zeile einer Liste eine farbige Markierung trägt, sticht keine mehr hervor. Am 28. November 2026 änderte MyTerm, wie Umgebungen in Listen aussehen, und machte sein helles Theme sanfter. Die wichtigste Farbe, das Rot der Produktion, hat jetzt weniger Konkurrenz.

## Ruhigere Listen

Die Änderung kam mit [b21e3a0](https://github.com/smodugno/MyTerm/commit/b21e3a0). In der Seitenleiste, den Karten und der Listenansicht der Seite Hosts und in der Tunnelliste gilt:

- **PROD behält seine getönte Plakette.** Als einzige Umgebung.
- **Staging und Lab sind ein kleines farbiges Quadrat plus graue Bezeichnung**, rechtsbündig in einer Spalte, damit sie eine Linie bilden statt eines ausgefransten Rands.
- **Nur PROD-Karten haben den roten Rand.** Gruppenzusammenfassungen nennen Produktion zuerst.
- **Ein eingeklappter Ordner mit Produktion sagt „N prod“**, sodass sich ein Produktiv-Host nicht durch Einklappen seines Ordners verstecken lässt.
- Eine offene Session ist ein kleiner Ring statt eines grünen Punkts, und Karten wiederholen bei SSH nicht mehr das Verbindungssymbol.

Ordner bekamen ein gefülltes schiefergraues Ordnersymbol in derselben Spalte wie die Session-Symbole. Zeilen der Seitenleiste nutzen jetzt die volle Breite, und die Adressspalte erscheint erst, wenn die Seitenleiste mindestens 320 px breit ist.

Wo die Sicherheit davon abhängt, hat sich nichts geändert: Identitätsstreifen, Tab, Palette, Bestätigungen und der Kopf des Session-Editors sehen genauso aus wie vorher.

## Ein sanfteres helles Theme

Das helle Theme ist etwa 5 % dunkler, ohne rein weiße Flächen und mit randlosen Karten ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)). Der helle Terminalhintergrund wechselte von `#FCFCFA` zu `#F0EFEB`, wobei sieben helle ANSI-Farben ersetzt wurden, damit sie darauf lesbar bleiben ([2396081](https://github.com/smodugno/MyTerm/commit/2396081)).

## Kontrast ist ein Test, kein Versprechen

MyTerm hat seit dem 27. November die Themes Dark, Light, High contrast und Follow system ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Farben sind Rollen, die an einer Stelle pro Theme zugeordnet werden, und ein Test prüft jedes Theme: 4,5:1 für Text (7:1 bei hohem Kontrast) und 3:1 für Rahmen von Bedienelementen.

Die neue Arbeit erweiterte diesen Test auf überfahrene und ausgewählte Zeilen, für Text, Umgebungsmarkierungen und Plaketten. Mit den alten hellen Farben schlägt er fehl: Die Staging-Markierung auf einer überfahrenen Zeile lag bei 2,89:1, unter der Grenze von 3:1. Mit den neuen besteht er. Die wenigen ausgenommenen Farbpaare werden im Test benannt, statt stillschweigend übersprungen zu werden. Das helle Schema des Terminals hat eine eigene Kontrastprüfung, die auch den neuen Hintergrund festschreibt.

## Noch nicht fertig

Stand 28. November 2026 ist die Theme-Funktion (APP-002 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) in Arbeit: ausgewählte Akzentfarben und der Import von Terminalschemata sind noch geplant.
