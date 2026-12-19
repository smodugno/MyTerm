---
title: RDP und VNC: standardmäßig ein eingebauter RDP-Tab, auf Wunsch der System-Client
slug: rdp-and-vnc
publish: 2027-03-15
summary: RDP-Sessions öffnen standardmäßig in einem eingebauten MyTerm-Tab, mit Zwischenablage und Zertifikats-Pinning. VNC und auf Wunsch RDP öffnen im System-Client.
source: 48e5c561b919
---

Wer Server verwaltet, verwaltet selten nur Linux. MyTerm speichert RDP- und VNC-Sessions neben SSH-Sessions. Seit dem 2. Dezember 2026 öffnet eine RDP-Session standardmäßig **in einem MyTerm-Tab**, ein Mac braucht also keine App von Microsoft ([#93](https://github.com/smodugno/MyTerm/pull/93)). Der Client Ihres Systems ist nur eine Einstellung entfernt. Dieser Beitrag beschreibt den Stand bei RC1 am 3. Dezember 2026 sowie die Korrekturen, die danach folgten.

## RDP im Tab, die Vorgabe

Der Tab zeigt den Remote-Desktop mit demselben Identitätsstreifen und denselben Tastaturregeln wie ein SSH-Bereich ([erster Beitrag](/news/rdp-in-a-tab)).

- Das Protokoll übernimmt [IronRDP](https://github.com/Devolutions/IronRDP) in einem eigenen Hilfsprozess pro Tab, ein fehlerhafter Server kostet also nur einen Tab.
- MyTerm prüft das Zertifikat des Servers selbst. Bei der ersten Verbindung sehen Sie es mit seinem SHA-256-Fingerprint, bevor irgendetwas gesendet wird; danach ist es festgeschrieben, und ein geändertes Zertifikat führt zum harten Abbruch.
- Windows meldet sich mit der Authentifizierung auf Netzwerkebene (NLA) an. Server ohne NLA wie xrdp funktionieren ebenfalls: Beim ersten Mal fragt eine Karte nach, bevor ein Passwort nur durch TLS geschützt gesendet wird. Die alte Standard RDP Security wird nie angeboten ([#28](https://github.com/smodugno/MyTerm/pull/28)).
- Die Grafik-Pipeline, die neuere Windows- und GNOME-Server nutzen, wird unterstützt, mit Rückfall auf die ältere Bitmap-Grafik. H.264 ist nicht eingebaut.
- Text und Dateien gehen in beide Richtungen über die Zwischenablage ([#74](https://github.com/smodugno/MyTerm/pull/74)); seit RC1 zeigen große Dateien ihren Fortschritt oder sagen, warum sie fehlgeschlagen sind ([#103](https://github.com/smodugno/MyTerm/pull/103)).
- Zwei Sessions zum selben Host auf verschiedenen Ports bekommen getrennte Tabs ([#100](https://github.com/smodugno/MyTerm/pull/100)). Nach RC1 wird der Desktop außerdem nach einer Größenänderung neu gezeichnet ([#97](https://github.com/smodugno/MyTerm/pull/97)), und Benutzernamen mit Leerzeichen funktionieren ([#117](https://github.com/smodugno/MyTerm/pull/117)).

Von Hand getestet von macOS aus gegen Windows Server 2022 und in der CI gegen xrdp, einschließlich Größenänderungen. Noch nicht da: Laufwerks- und Druckerfreigabe, Audio, mehrere Monitore, RD Gateway und automatisches Wiederverbinden.

## Der System-Client, wenn Sie ihn wählen

**Settings → Remote desktop → RDP client** wechselt zwischen Built-in und System app, und jede Session hat ihre eigene Auswahl **Open in**. Eine Session durch einen SSH-Tunnel nutzt immer den System-Client, weil der Tab noch keinen Tunnel nutzen kann. VNC öffnet immer im Viewer des Systems; eingebautes VNC gibt es noch nicht.

| | RDP | VNC |
|---|---|---|
| macOS | Windows App über eine temporäre `.rdp`-Datei; FreeRDP aus Homebrew, wenn keine App von Microsoft installiert ist | Bildschirmfreigabe (`vnc://`) |
| Windows | `mstsc.exe` | TigerVNC, RealVNC, TightVNC oder UltraVNC |
| Linux | Remmina oder FreeRDP | `vncviewer` oder Remmina |

Ist die System-App gewählt, aber keine installiert, öffnet eine direkte RDP-Session stattdessen im Tab, mit einem Hinweis.

**An den Client wird nie ein Passwort geschrieben oder übergeben.** Die `.rdp`-Datei enthält nur Adresse, Benutzername und Bildschirmmodus. Sie liegt in einem privaten Ordner (0700, die Datei 0600) und wird nach dem Start gelöscht ([86c81bb](https://github.com/smodugno/MyTerm/commit/86c81bb)). Produktiv-Sessions brauchen ein zweites Öffnen. Die Starts unter Windows und Linux sind durch Unit-Tests der erzeugten Argumente abgedeckt, aber noch nicht auf echten Maschinen geprüft.

Schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions), was mit Ihren Servern funktioniert.
