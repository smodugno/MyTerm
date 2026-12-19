---
title: Erster Start auf einem frischen Windows Server und die zwei Fehler, die er fand
slug: first-run-on-clean-windows
publish: 2027-03-22
summary: Der erste MyTerm-Build auf einem frischen Windows Server 2022 startete nicht. Warum die CI das nicht sah, wie es behoben wurde und was seitdem geprüft ist.
source: bfd76180a56d
---

MyTerm wird bei jedem CI-Lauf für Windows gebaut. Bauen ist aber nicht dasselbe wie Laufen auf einer Maschine, die niemand für die Entwicklung eingerichtet hat. Am 28. November 2026 wurde ein unsignierter CI-Vorschau-Build auf eine frische virtuelle Maschine mit Windows Server 2022 im Labor kopiert. Er fand sofort zwei Fehler.

## Fehler 1: „VCRUNTIME140.dll wurde nicht gefunden“

Die App startete überhaupt nicht. Die ausführbare Datei war gegen die C-Laufzeitbibliothek von Microsoft als separate DLL gelinkt, und auf einem frischen Windows Server ist dieses Redistributable nicht installiert.

Warum hat die CI das nicht bemerkt? Die CI führte unter Windows bereits einen Startcheck aus, `MyTerm --version`. Die Windows-Runner von GitHub haben das Visual-C++-Redistributable aber vorinstalliert, also bestand der Check auf einer Maschine, die das Problem nie zeigen würde.

## Fehler 2: ein Konsolenfenster

Der zweite Fehler war kosmetisch, aber lästig. Neben der App öffnete sich ein schwarzes Konsolenfenster, weil die ausführbare Datei als Konsolenprogramm gebaut war.

## Die Korrektur

Beides wurde am selben Tag in [ae3070e](https://github.com/smodugno/MyTerm/commit/ae3070e) behoben:

- Die C-Laufzeitbibliothek wird unter Windows jetzt statisch gelinkt, eingestellt in `.cargo/config.toml`. Die CI- und Release-Jobs übergeben dasselbe Flag ausdrücklich, weil das Setzen von `RUSTFLAGS` in einem Job die Flags der Konfigurationsdatei ersetzt.
- Builds im Release-Stil nutzen das Windows-GUI-Subsystem, es öffnet sich also keine Konsole.
- Der Desktop-CI-Job **schlägt jetzt fehl, wenn `MyTerm.exe` noch `VCRUNTIME140.dll` importiert**. Diese Prüfung hängt nicht davon ab, was auf dem Runner zufällig installiert ist.

Der fehlerhafte Vorschau-Build steht weiterhin auf GitHub Releases und ist als auf frischem Windows defekt gekennzeichnet. Der korrigierte ist [preview-ae3070e](https://github.com/smodugno/MyTerm/releases/tag/preview-ae3070e), und er sagt klar, dass er ein unsignierter Test-Build und kein Release ist.

## Was danach geprüft wurde

Der korrigierte Vorschau-Build lief auf derselben VM ([f8e6b01](https://github.com/smodugno/MyTerm/commit/f8e6b01) hält das Ergebnis fest). Windows SmartScreen warnte vor einem unbekannten Herausgeber, was bei einem unsignierten Build zu erwarten ist. MyTerm startete auf der Erststartseite Hosts. Ein lokaler PowerShell-Tab funktionierte über ConPTY, mit Prompt und funktionierender Eingabe.

Mehr wurde auf dieser Maschine nicht verifiziert. Stand 28. November 2026 wurden SSH und RDP im Windows-Build, der MSI-Installer und eine frische Linux-Maschine **nicht** von Hand geprüft. Sie stehen als offen unter APP-102 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).

## Windows-Konventionen, die schon da sind

Einige Arbeit für Windows kam schon früher, am 27. November ([c850b28](https://github.com/smodugno/MyTerm/commit/c850b28)). Tastenkürzel der App nutzen Ctrl+Shift, damit ein einfaches Ctrl+Buchstabe bei der Shell bleibt, Alt+1 bis 9 wechselt die Tabs, und Shift+Insert und Ctrl+Insert fügen ein und kopieren. Die lokale Shell ist PowerShell, und das System-OpenSSH kommt aus System32. Ein Test wertet jedes Tastenkürzel aus, nachdem eine fehlerhafte Belegung die App einmal beim Start abstürzen ließ. Die Auswahl der lokalen Shell listet außerdem PowerShell 7 und 5, cmd, Git Bash, MSYS2, Cygwin und WSL-Distributionen ([5c7f4b9](https://github.com/smodugno/MyTerm/commit/5c7f4b9)). Unter Windows nutzen neue SSH-Sessions standardmäßig die eingebaute Engine, weil das mitgelieferte OpenSSH eine Verbindung nicht zwischen Bereichen teilen kann.

Die Lehre ist einfach: Ein Startcheck in der CI beweist, dass das Programm auf einem CI-Runner läuft, und nicht mehr. Die echte Prüfung ist eine frische Maschine.
