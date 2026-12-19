---
title: Die Website und Barrierefreiheit in der App und auf der Seite
slug: website-and-accessibility
publish: 2027-04-05
summary: Wie MyTerm.org gebaut ist (statisch, strikte CSP, Google Analytics) und was MyTerm heute für Tastatur und Kontrast tut, einschließlich dessen, was fehlt.
image: assets/crops/hosts-theme-high-contrast.png
image_alt: Host-Karten im Theme mit hohem Kontrast mit Umgebungsmarkierungen.
image_full: assets/shots1120/hosts-high-contrast.png
image_caption: Host-Karten im Theme mit hohem Kontrast. Fiktive Demodaten.
source: e8a93d3157e4
---

Diese Website ging am 28. November 2026 online ([b10c857](https://github.com/smodugno/MyTerm/commit/b10c857)). Sie folgt denselben Regeln wie die App: nichts versteckt und nichts behauptet, was nicht im Repository steht.

## Wie die Website gebaut ist

Die Website ist einfaches HTML und CSS, ausgeliefert von Cloudflare Pages, mit ein paar kleinen eigenen Skripten: Eines füllt die Download-Schaltflächen aus der API von GitHub Releases, eines öffnet Screenshots in einem Betrachter, und eines lädt Google Analytics. Webfonts und Frameworks gibt es nicht. Google Tag Manager und Google Analytics zählen auf jeder Seite Besuche, mit Cookies, es sei denn, Sie widersprechen auf der [Datenschutzseite](/privacy#analytics) oder Ihr Browser sendet Global Privacy Control; Werbefunktionen sind aus. Die einzige andere Anfrage an eine andere Website ist die Release-Liste von `api.github.com` auf den Seiten Download und Releases. Die Antwort-Header setzen eine strikte Content Security Policy (`default-src 'none'`; Skripte, Styles und Bilder von dieser Website plus das Tag- und das Analytics-Skript von Google, keine Inline-Skripte). Die Datenschutzseite sagt genau das.

Ein paar Regeln halten sie ehrlich ([680e9db](https://github.com/smodugno/MyTerm/commit/680e9db)):

- Ein einziger Satz beschreibt überall den Release-Stand. Am 28. November lautete er „Ein signiertes Release gibt es noch nicht“; seit dem 3. Dezember nennt er den ersten Release Candidate und sagt, welche Builds signiert sind. Vorschau-Builds sind als Test-Builds gekennzeichnet, nie als Download eines Release.
- Die Funktionstabellen stammen aus `docs/features.toml`, das Changelog aus `CHANGELOG.md`.
- Seiten tragen eine datierte Zeile „Zuletzt aktualisiert“.
- Das Entwicklungsprotokoll wird aus der Git-Historie erzeugt, mit einem Link zu jedem Commit.

## Barrierefreiheit auf der Website

Die Neugestaltung am 28. November ([64b9ce2](https://github.com/smodugno/MyTerm/commit/64b9ce2)) machte die Screenshots lesbar. Ganze Fenster werden im Maßstab 1:1 gezeigt und Ausschnitte in natürlicher Größe, und jedes Bild öffnet sich in einem Betrachter, den Sie mit der Tastatur bedienen können. Ohne JavaScript bleibt es ein einfacher Link auf das PNG. Fließtext hat 17 px bei Zeilen von etwa 68 Zeichen. Es gibt einen Link zum Überspringen der Navigation, das helle Theme entspricht dem dunklen, das mobile Menü ist ein natives Aufklapp-Element, und bei 375 px Breite scrollt nichts seitwärts. Links in der Fußzeile haben Zielflächen von 24 px, und was sich nicht bedienen lässt, ist einfacher Text statt einer vorgetäuschten Schaltfläche.

## Barrierefreiheit in der App

- **Tastatur zuerst.** Seit dem 27. November bewegen Tab und Shift+Tab zwischen Schaltflächen, Tabs, Host-Karten und Menüzeilen, mit sichtbarem Fokusring, und Enter oder Leertaste betätigen das fokussierte Element ([32aad5e](https://github.com/smodugno/MyTerm/commit/32aad5e)). Textfelder zeigen den Ring nur, wenn der Fokus per Tastatur kam, ein Klick hinterlässt also keinen verirrten Ring.
- **Kontrast wird getestet.** Jedes Theme wird von einem Test geprüft: 4,5:1 für Text, 7:1 bei hohem Kontrast und 3:1 für Rahmen von Bedienelementen ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Seit dem 28. November deckt der Test auch überfahrene und ausgewählte Zeilen ab ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)).
- **Eine Untergrenze für Schrift.** Der Text in 10 px ist verschwunden: Markierungen und Tastenkappen haben mindestens 11 px (12 px unter Windows), Hinweise und Bildunterschriften 12 px ([ea245c4](https://github.com/smodugno/MyTerm/commit/ea245c4)).
- **Worte, nicht nur Farbe.** PROD, Telnet „not encrypted“, LOG FAILED und „Connect to PROD“ sind ausgeschrieben, hängen also nicht davon ab, Rot von Grün zu unterscheiden.

## Noch nicht fertig

Stand 28. November 2026 ist die Unterstützung von Screenreadern für die Terminalausgabe **geplant** (TERM-013 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) und wurde nicht mit VoiceOver, NVDA oder Orca getestet. Die Berücksichtigung reduzierter Bewegung und die ausgewählten Akzentfarben sind ebenfalls offen. Wenn Sie auf assistive Technik angewiesen sind, ist ein Bericht darüber, was bei Ihnen nicht funktioniert, einer der nützlichsten Beiträge, die Sie leisten können.
