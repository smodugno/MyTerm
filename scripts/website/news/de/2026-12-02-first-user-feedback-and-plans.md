---
title: Die ersten Nutzer probieren MyTerm aus. Das wünschen sie sich
slug: first-user-feedback-and-plans
publish: 2026-12-02
kind: announcement
summary: Eingebautes RDP als Standard, Copy on select und das Mac-Symbol sind behoben; Passwortwechsel und eigene Labels in Arbeit. Dazu RC-Testbefunde und ein Plan.
source: 2c99e403bcc2
---

Menschen außerhalb des Projekts nutzen inzwischen die Vorschau-Builds und schreiben uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). Am 1. und 2. Dezember 2026 kamen sechs Threads. Danke. Hier der Stand vom 3. Dezember.

## Was sich die Tester wünschen

| Wunsch | Status |
|---|---|
| RDP-Sessions auf dem Mac ohne die App von Microsoft öffnen ([#89](https://github.com/smodugno/MyTerm/discussions/89)) | **Behoben** in [#93](https://github.com/smodugno/MyTerm/pull/93) |
| Copy on select wie in PuTTY ([#90](https://github.com/smodugno/MyTerm/discussions/90)) | **Behoben** in [#95](https://github.com/smodugno/MyTerm/pull/95) |
| Leeres Dock-Symbol unter dem neuesten macOS ([#88](https://github.com/smodugno/MyTerm/discussions/88)) | **Behoben** in [#96](https://github.com/smodugno/MyTerm/pull/96) |
| Ein gespeichertes Passwort ändern oder vergessen lassen ([#87](https://github.com/smodugno/MyTerm/discussions/87)) | In Arbeit |
| Eigene Umgebungslabels neben PROD ([#86](https://github.com/smodugno/MyTerm/discussions/86)) | In Arbeit |
| Ein Git-Plugin ([#66](https://github.com/smodugno/MyTerm/discussions/66)) | Kommt mit dem Plugin-System, später |

„Behoben“ schreiben wir erst, wenn der Pull Request gemergt ist.

**RDP.** Ein Tester sollte Windows App installieren, obwohl MyTerm einen eigenen RDP-Tab hat. Jetzt öffnen sich RDP-Sessions standardmäßig in diesem Tab. **Settings → Remote desktop → RDP client** wechselt zwischen Built-in und System app, und jede Session hat ihre eigene Auswahl **Open in**. Zwei Grenzen bleiben: Eine Session durch einen SSH-Tunnel braucht weiterhin die System-App, und VNC öffnet sich noch im Viewer des Systems.

**Copy on select** ist eine Einstellung, standardmäßig aus, mit optionalem Einfügen per Maustaste; Einfügen in PROD fragt weiterhin vorher nach. Das **Mac-Symbol** bringt jetzt das Format mit, das neuere macOS-Versionen erwarten; auf unserem macOS 26 haben wir das leere Symbol nicht gesehen, deshalb bestätigt der Melder die Korrektur. Alle drei Korrekturen kommen mit dem nächsten Vorschau-Build.

**In Arbeit.** **Change password** und **Forget password** kommen in den Session-Editor und ins Fenster Credentials. Eigene Labels (DEV, QA, ein Kundenname) bekommen eine Farbe und optional eine Kennzeichnung „wie Produktion“. Bis es Plugins gibt, laufen `git`, `lazygit` und `tig` in jedem Tab.

## Was der Testlauf des Release Candidate gefunden hat

Der erste Release-Candidate-Build wurde unabhängig und von Hand unter macOS, Windows und Linux getestet. Dabei kamen echte Probleme ans Licht, und mit ihnen wird RC1 nicht veröffentlicht:

- Unter macOS konnte das Speichern von Zugangsdaten die App einfrieren. **Behoben** in [#99](https://github.com/smodugno/MyTerm/pull/99).
- **Remember password** funktionierte nicht immer. In Arbeit.
- Ein Weg zum Einfügen in eine PROD-Session umging den Einfügeschutz. In Arbeit.
- Die portablen Linux-Pakete stürzten beim Start ab. **Behoben** in [#107](https://github.com/smodugno/MyTerm/pull/107).
- Ein RDP-Tab wurde nach einer Größenänderung nicht immer neu gezeichnet. In Arbeit.
- PROD-Dialoge ließen sich nicht vollständig mit der Tastatur bedienen. **Behoben** in [#104](https://github.com/smodugno/MyTerm/pull/104).

## Signierte Mac-Downloads: in Arbeit

MyTerm hat jetzt einen Apple-Developer-Account und ein Developer-ID-Zertifikat. Signierung und Notarisierung in der CI sind gemergt ([#98](https://github.com/smodugno/MyTerm/pull/98)), aber noch kein signierter Build wurde geprüft. Ab dem nächsten Build werden Mac-Downloads mit Developer ID signiert und von Apple notarisiert, sodass sie sich ohne die Warnung „beschädigt“ oder „nicht verifizierter Entwickler“ öffnen. Den Mac App Store nutzen wir nicht: Seine Sandbox blockiert Shells, ssh-agent, serielle Schnittstellen und `~/.ssh`. Stattdessen planen wir Homebrew.

## Was als Nächstes kommt und wann

All das ist **geplant**. Die Termine sind grob, und Termine können sich verschieben.

| Wann (grob) | Was |
|---|---|
| Dezember 2026 | **RC1**, nach den restlichen Korrekturen oben. |
| Dezember 2026 oder Januar 2027 | **RC2**, um signierte Update-Hinweise in der App zu testen. Die Signaturschlüssel des Projektinhabers für Updates sind jetzt eingebaut ([#94](https://github.com/smodugno/MyTerm/pull/94)), damit RC1 erfahren kann, dass es RC2 gibt. |
| 1. Quartal 2027 | Der Microsoft Store; Homebrew für macOS. |
| 2027 | Das Plugin-System (und damit Git), eine Oberfläche für den Vault, eingebautes VNC. |

Die [Roadmap](/roadmap) enthält denselben Plan.

## Sagen Sie uns, was fehlt

Haben Sie einen Vorschau-Build ausprobiert? Schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions), was kaputt ist oder was fehlt. Bitte schwärzen Sie Hostnamen und Adressen in Screenshots.
