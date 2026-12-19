---
title: MyTerm 0.1.0-rc.3: sichereres Wiederverbinden bei PROD und ein Session-Editor ganz per Tastatur
slug: release-candidate-3
publish: 2026-12-04
kind: announcement
summary: RC3: PROD verbindet erst nach zweitem Druck neu, Tab erreicht jedes Feld im Session-Editor, klarere Dateikonflikt-Karten, kontrastreichere Farben.
source: 232b734bf2ec
---

[MyTerm v0.1.0-rc.3](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3) wurde am 4. Dezember 2026 auf GitHub veröffentlicht, direkt nach [RC2](/news/release-candidate-2). Es behebt, was Tests von Hand an RC1 und RC2 unter macOS gefunden haben, das meiste davon dort, wo ein Fehlgriff am teuersten ist: bei Produktions-Sessions und an der Tastatur. Es ist noch ein Pre-Release und der neueste Release Candidate.

## Herunterladen und prüfen

Auf der [Release-Seite](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3): `.dmg` und `.zip` für Macs mit Apple Silicon, `.msi` und portables `.zip` für Windows x64, `.deb`, `.rpm`, AppImage und `.tar.gz` für Linux x64. Die Mac-App ist signiert und von Apple notarisiert; die Dateien für Windows und Linux sind noch nicht codesigniert. Prüfen Sie jede Datei gegen `SHA256SUMS` ([so geht's](/articles/is-MyTerm-safe-to-install)).

## Behoben

### PROD verbindet erst nach dem zweiten Druck neu

Nach einem Verbindungsabbruch verband ein Druck auf **R** oder ein Klick auf **Reconnect** eine PROD-Session sofort wieder. Jetzt macht der erste Druck die Aktion nur scharf, und die Leiste zeigt „PROD: press R again or click Reconnect“. **Enter** allein verbindet PROD nie neu, und **Esc** entschärft wieder. Andere Sessions verbinden sich weiterhin mit einem Druck neu ([#124](https://github.com/smodugno/MyTerm/pull/124)). Ein kalter PROD-Tab aus einem Workspace wechselt mit **Tab** jetzt nur noch zwischen seiner Karte und **Connect**.

### Tab erreicht jedes Feld des Session-Editors

In **New session** übersprang Tab Benutzername und Port und kreiste dann durch die Umgebungs-Chips, sodass sich keine Session ohne Maus anlegen ließ. Tab folgt jetzt der Reihenfolge auf dem Bildschirm, und die Pfeiltasten wählen innerhalb einer Gruppe von Chips ([#128](https://github.com/smodugno/MyTerm/pull/128)).

### Dateikonflikt-Karten sagen, wo, und Esc funktioniert

Trifft ein Download oder Upload auf eine vorhandene Datei, nennt die Karte `user@host:port`, zeigt den Dateinamen vollständig und kürzt nur den Ordner. **Esc** antwortet mit der sicheren Schaltfläche (Skip, beim Löschen Cancel). Steuerzeichen und bidirektionale Zeichen in entfernten Namen werden angezeigt, nicht interpretiert, damit sich ein präparierter Name nicht tarnen kann ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Das Entfernen der PROD-Markierung fragt sichtbar nach

Das zweite Save war gewollt, aber leicht zu übersehen. Die Schaltflächen heißen jetzt **Confirm save** und **Confirm & connect** ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Das Schließen einer beschäftigten lokalen Shell fragt wieder nach

RC2 konnte eine Shell, in der ein Programm lief, ohne Rückfrage schließen. Behoben ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Neu

- **Reopen closed tab** im Tab-Menü, für die letzten zehn Tabs, und eine Zusammenfassung, bevor ein Import etwas schreibt ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Verbessert

- **High contrast:** Jede Terminalfarbe erreicht mindestens 7:1; **F2 rename** lässt sich rückgängig machen ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- Release-Prüfungen der Pakete können nicht mehr versehentlich bestehen ([#121](https://github.com/smodugno/MyTerm/pull/121)).

## Bekannte Probleme in RC3

- **Open all** auf einem Ordner startete alle Verbindungen auf einmal statt jeweils vier, und wenn eine Anmeldung ihre Passwortversuche aufgebraucht hatte, hielt der Rest nicht an ([#130](https://github.com/smodugno/MyTerm/pull/130)).
- Mit etwa 47 offenen Tabs unter macOS konnte ein neuer Tab mit „Too many open files“ scheitern ([#129](https://github.com/smodugno/MyTerm/pull/129)).

Beide Korrekturen sind gemergt und in den [Vorschau-Builds](https://github.com/smodugno/MyTerm/releases) enthalten und kommen mit dem nächsten Release Candidate.

## Getestet und noch nicht getestet

- Von Hand getestet: RC3 unter macOS (dieser Lauf hat die bekannten Probleme gefunden) und das `.deb` von RC3 unter Ubuntu 26.04 mit X11: Terminal, Zwischenablage, kyrillische Eingabe, 2×-Skalierung, dunkles Theme.
- Die Korrekturen oben haben automatisierte Tests; die Konfliktkarte wurde noch nicht gegen einen echten SFTP-Server ausprobiert.
- Nicht von Hand getestet: Windows (nur CI), Wayland, Intel-Macs.

Sie verwalten viele SSH-Sessions? Unser [Leitfaden](/docs/guides/manage-many-ssh-sessions) behandelt Ordner und Umgebungen. Schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions), was Ihnen auffällt.
