---
title: SSH-Tunnel, die hinter sich aufräumen
slug: ssh-tunnels
publish: 2027-02-01
summary: Gespeicherte lokale, Remote- und SOCKS-Weiterleitungen mit Live-Status, standardmäßig auf Loopback, ohne vorgewählten Träger-Host, ohne verwaiste ssh-Prozesse.
source: aee7f01e4189
---

Tunnel sind die Funktion, die man einmal einrichtet und dann vergisst, bis plötzlich ein Port belegt ist oder ein altes `ssh -N` von letzter Woche noch läuft. Der Tunnelmanager von MyTerm kam am 27. November 2026, zuerst als Engine ([387de43](https://github.com/smodugno/MyTerm/commit/387de43)) und dann als Tab ([d2030d9](https://github.com/smodugno/MyTerm/commit/d2030d9)).

## Was Sie einrichten können

Öffnen Sie den Tab Tunnels über die Befehlsleiste oder die Befehlspalette. Ein Tunnel ist eine gespeicherte lokale (`-L`), Remote- (`-R`) oder dynamische SOCKS-Weiterleitung (`-D`) über einen SSH-Server. Den Server wählen Sie, indem Sie Ihre gespeicherten Sessions durchsuchen, wobei jede ihre Umgebung zeigt, oder indem Sie `user@host` eintippen. Nichts ist vorgewählt, ein Tunnel läuft also nie unbemerkt über einen Produktiv-Host ([737b696](https://github.com/smodugno/MyTerm/commit/737b696)). Tunnel lassen sich in Gruppen ordnen.

Jeder Tunnel zeigt seinen Live-Status: aktiv, verbindet neu oder fehlgeschlagen mit Begründung. Web-Ziele bekommen eine Schaltfläche „Open in browser“. Tunnel laufen weiter, wenn Sie den Tab schließen, weil der Runner nicht zum Tab gehört.

## Vorgaben, die Sie schützen

- **Standardmäßig Loopback.** Einen Listener ans LAN zu binden, erfordert eine ausdrückliche Zustimmung und wird als Risiko gemeldet.
- **Konflikte werden vor dem Start erkannt.** Doppelte Listen-Adressen werden markiert, und ein belegter lokaler Port schlägt sofort mit einer klaren Meldung fehl, etwa „port 8080 on 127.0.0.1 is already in use“.
- **Autostart nutzt nie einen PROD-Träger.**
- **Keine Geheimnisse in der Datei.** `tunnels.toml` enthält keine Passwörter und wird atomar geschrieben, mit einer Sicherungskopie.

## Wie es läuft

Die Engine führt Ihr System-`ssh -N` mit strukturierten Argumenten aus (nie als Shell-String), mit `ExitOnForwardFailure`, `BatchMode` und Keepalives. Bricht die Verbindung ab, verbindet sie mit einem begrenzten Backoff von höchstens 60 Sekunden neu. Das Stoppen eines Tunnels beendet ssh zusammen mit seiner ganzen Prozessgruppe. Jeder Tunnel hat außerdem einen privaten Control-Socket, sodass übrig gebliebene ssh-Prozesse auch nach einem Absturz von MyTerm selbst darüber gefunden und beendet werden können.

Der Tab wurde am 27. November gegen eine Labor-VM geprüft: Die Weiterleitung kam hoch, das SSH-Banner der Gegenseite wurde durch sie gelesen, und nach Stop war kein ssh-Prozess mehr übrig.

## Korrekturen nach einem echten Server

Ein Labortest gegen einen echten Server brachte drei Unebenheiten zutage, behoben am 28. November ([f567c48](https://github.com/smodugno/MyTerm/commit/f567c48)). `user@host` als Träger einzutippen, funktioniert jetzt ohne zusätzlichen Klick. Die Bezeichnungen der Tunneltypen laufen nicht mehr aus dem Formular. Und die Fehlermeldung zu einem nicht vertrauenswürdigen Host-Key sagt jetzt, was zu tun ist.

## Grenzen

Stand 28. November 2026 melden sich Tunnel nur mit Schlüsseln oder dem Agent an. Ein Tunnel, der ein Passwort braucht, wird noch nicht unterstützt. Unter Windows arbeitet der Runner ohne Control-Socket, und dieser Weg wurde noch nicht auf einer echten Maschine verifiziert. RDP- und VNC-Sessions können diese Engine bereits für ihre Option „via SSH“ nutzen; darum geht es in einem späteren Beitrag. Das Design ist in [ADR-0005](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0005-tunnels-openssh-runner.md) festgehalten, der Stand ist TUN-001 in [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
