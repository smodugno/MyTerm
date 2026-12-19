---
title: MyTerm geht in den Microsoft Store, und RC5 trifft auf Windows 11
slug: store-submission-and-windows-11
publish: 2026-12-04
kind: announcement
summary: MyTerm 0.1.0-rc.5 ist beim Microsoft Store eingereicht und wartet auf die Prüfung. Außerdem haben wir RC5 von Hand unter Windows 11 getestet.
source: debced16e6dc
---

Am 4. Dezember 2026 haben wir [MyTerm 0.1.0-rc.5](/news/release-candidate-5) beim Microsoft Store eingereicht. Die Prüfung durch Microsoft (Zertifizierung) dauert meist ein bis drei Werktage; sobald der Store-Eintrag online ist, melden wir uns wieder. Bis dahin nutzen Sie unter Windows die `.msi` oder das portable `.zip` von der [Download-Seite](/download).

## Warum eine Store-Version

- **Keine SmartScreen-Warnung.** Unsere Windows-Dateien sind noch nicht code-signiert, deshalb warnt Windows vor der `.msi`; Store-Pakete signiert Microsoft bei der Auslieferung.
- **Updates über Windows.** Windows installiert und aktualisiert MyTerm wie jede andere Store-App; die eigene Update-Prüfung von MyTerm ist in dieser Version aus. Wie jeder MyTerm-Build ist sie kostenlos und braucht kein Konto.
- **Dieselbe App.** Gebaut von derselben CI aus demselben Commit wie das GitHub-Release.

Die Screenshots für den Store-Eintrag stammen aus dem echten Windows-Build, mit erfundenen Hosts und Adressen aus Dokumentationsbereichen:

![Die Seite Hosts unter Windows](/assets/news/store-windows/hosts.png)
![Zwei PowerShell-Bereiche nebeneinander](/assets/news/store-windows/split.png)
![Die Befehlspalette](/assets/news/store-windows/palette.png)
![Das Theme Light](/assets/news/store-windows/light.png)

## RC5 unter Windows 11, von Hand getestet

RC5 hat zwei Runden manueller Tests auf unserem neuen Testrechner mit Windows 11 Enterprise 24H2 durchlaufen.

### Was funktioniert

- **Installation.** Die in Edge heruntergeladene `.msi` stimmt mit `SHA256SUMS` überein. Edge und SmartScreen warnen, dass die Datei selten heruntergeladen wird („isn't commonly downloaded“) und der Herausgeber unbekannt ist – bei einer unsignierten Datei zu erwarten; Smart App Control hat sie nicht blockiert. **About** zeigt 0.1.0-rc.5.
- **Lokale Shells.** PowerShell und cmd in Tabs, Farben, Suche im Scrollback, Ctrl+Shift+C / Ctrl+Shift+V. Einfügen per Rechtsklick funktioniert, wenn Sie es einschalten (**Settings › Terminal › Paste with the mouse**; standardmäßig aus).
- **Tabs und Bereiche.** Umbenennen, Duplizieren, Umsortieren, Teilen, **Close other tabs**, Ctrl+Shift+T und die Befehlspalette mit Ctrl+Shift+P.
- **SSH, SFTP und Tunnel.** Anmeldung per Schlüssel, die Host-Key-Prüfung bei der ersten Verbindung (danach keine Nachfrage mehr), Download, Upload mit den Auswahlmöglichkeiten bei „Datei existiert bereits“, eine lokale Portweiterleitung und ein SOCKS-Proxy.
- **Zwischenablage über Remotedesktop.** Text mit kyrillischen Buchstaben kommt in beide Richtungen zwischen Mac und Windows unversehrt an.
- **Themes.** Dark, Light und High contrast; Maximieren, Wiederherstellen und die Andocklayouts von Windows 11 (Win+Z).
- **Export.** Terminalausgabe als Text und als HTML gespeichert.
- **Speicher.** MyTerm selbst brauchte etwa 15 MB ohne Tabs und 149 MB mit 30 PowerShell-Tabs, bei 0 % CPU im Leerlauf; der Beenden-Dialog zählte alle 30 Sessions.
- **Deinstallation.** **Settings › Apps** entfernt das Programm und behält Ihre gespeicherten Sessions.

Der eingebaute Remotedesktop-Client hat sich außerdem zum ersten Mal mit Network Level Authentication (NLA) bei Windows 11 angemeldet.

### Was wir gefunden haben und für RC6 beheben

- **Anmeldekarte für Remotedesktop:** Tab wechselte nicht zwischen den Feldern für Benutzername und Passwort; verlangte ein Server NLA und war kein Passwort eingegeben, verschwanden die Felder; gespeicherte Zugangsdaten konnten „RDP RDP …“ heißen. Behoben ([#138](https://github.com/smodugno/MyTerm/pull/138)).
- **SSH:** Fehlt die Schlüsseldatei einer Session, fragt MyTerm stillschweigend nach einem Passwort, statt zu melden, dass die Datei fehlt.
- **Dateibereich:** Beim Umbenennen einer Datei markiert Ctrl+A den alten Namen nicht, sodass der neue Name angehängt wird.
- **Titelleiste:** Unter Windows folgt sie dem hellen oder dunklen Modus von Windows, nicht dem Theme von MyTerm.

### Noch nicht getestet

- Updates aus der App heraus unter Windows und der erste Start mit leerem Profil: Diese Tests laufen gerade.
- Anzeigeskalierung von 125 % und 150 %: Über Remotedesktop lässt sie sich nicht ändern.
- Die Sprachausgabe (Narrator) über die Grundlagen hinaus und 60 Tabs (der Testrechner hat 4 GB Arbeitsspeicher).
- X11-Weiterleitung und Remotedesktop zu einem anderen Computer aus Windows heraus.

Etwas gefunden? Schreiben Sie uns in [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
