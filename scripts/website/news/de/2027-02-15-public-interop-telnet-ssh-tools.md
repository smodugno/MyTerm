---
title: Telnet, SSH und Netzwerk-Tools im Test gegen öffentliche Server
slug: public-interop-telnet-ssh-tools
publish: 2027-02-15
summary: Sechs Telnet-Dienste, vier SSH-Implementierungen und die Netzwerk-Tools, am 28. November 2026 nur lesend getestet. Zwei echte Fehler gefunden und behoben.
source: 41bbdb8031f6
---

Tests gegen den eigenen Code beweisen nur, dass der Code mit sich selbst übereinstimmt. Am 28. November 2026 liefen der Telnet-Client, die eingebaute SSH-Engine und die Netzwerk-Tools von MyTerm gegen öffentliche Dienste, die für die anonyme Nutzung gedacht sind. Der vollständige Bericht steht in [PUBLIC_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/PUBLIC_INTEROP_2026-11-28.md).

## Die Regeln

Jeder Durchlauf war leicht und nur lesend: eine Verbindung pro Server und Modus, kein Konto, kein Passwort (nicht einmal veröffentlichte Demo-Passwörter), kein geöffneter SSH-Kanal und keine gescannten Bereiche. RDP und VNC blieben bewusst außen vor, weil es für sie keine legitimen öffentlichen Testserver gibt.

## Telnet: sechs Server, ein Fehler

Ein Prüfprogramm ließ den echten Client durch einen Abgriff laufen, der jedes Byte in beide Richtungen aufzeichnet. Anschließend prüfte es, dass der von MyTerm angezeigte Text Byte für Byte mit einer unabhängigen Dekodierung dessen übereinstimmt, was der Server gesendet hatte. Die Server waren telehack.com, freechess.org, nethack.alt.org, towel.blinkenlights.nl, aardmud.org und ein Hobby-BBS. Zusammen boten sie Authentifizierung, Verschlüsselung, MUD-Kompression, GMCP und Line Mode an, was der Client ablehnte. Der angezeigte Datenstrom stimmte auf jedem Server mit der Referenz überein, ohne Aushandlungsschleifen.

**Der Fehler:** Das BBS fragt nach dem Terminaltyp, bevor es das Angebot von MyTerm, ihn zu senden, formell annimmt. Der Client antwortete erst, wenn die Option vereinbart war, also erfuhr der Server nie, dass er mit `xterm-256color` sprach. Da MyTerm das Angebot selbst gemacht hat, gilt eine solche Anfrage als Annahme, so verhält sich auch BSD telnet. Behoben in [559f224](https://github.com/smodugno/MyTerm/commit/559f224), mit einem Regressionstest, der mit dem alten Code fehlschlägt.

## SSH: vier Implementierungen, ein Fehler

Die eingebaute Engine verband sich mit github.com, gitlab.com, test.rebex.net und einem ssh-chat-Server und bot dabei nur einen frisch erzeugten Wegwerfschlüssel an, der nirgends registriert ist. Sie nutzte eine temporäre known_hosts-Datei und las `~/.ssh` nie. Die Durchläufe deckten die erste Verbindung, einen festgeschriebenen Schlüssel, einen gehashten festgeschriebenen Schlüssel und einen absichtlich falschen Pin ab. Die Fingerprints der Host-Keys stimmten mit denen überein, die GitHub und GitLab veröffentlichen, und bei beiden wurde ein falscher Pin als „host key changed“ abgewiesen, bevor die Authentifizierung begann. Bei ssh-chat, das jeden öffentlichen Schlüssel akzeptiert, meldete sich der Wegwerfschlüssel an, und die Engine trennte sofort, ohne einen Kanal zu öffnen.

**Der Fehler:** Bei der Anmeldung an ssh-chat meldete die Engine einen HMAC neben `chacha20-poly1305`. Dieser HMAC wird ausgehandelt, aber nie verwendet, weil AEAD-Chiffren ihre eigene Integritätsprüfung mitbringen, und `ssh -v` gibt für sie `<implicit>` aus. Einen Algorithmus anzuzeigen, der nichts schützt, ist in einer Sicherheitsanzeige irreführend. Behoben in [035a9d1](https://github.com/smodugno/MyTerm/commit/035a9d1), mit Tests.

## Netzwerk-Tools

Portprüfungen gegen github.com und scanme.nmap.org (ein Host, den das Nmap-Projekt genau dafür bereitstellt) zeigten offene, geschlossene und gefilterte Ports korrekt an. Der Durchlauf umfasste außerdem erfolgreiche und fehlgeschlagene DNS-Abfragen, Ping mit Antworten und mit vollständigem Verlust sowie ein Traceroute mit stummen Hops und Hops über mehrere Router. Fehler wurden keine gefunden.

## Was das nicht abdeckt

Alle Durchläufe liefen von einem Mac über IPv4. Telnet wurde nicht gegen echte Netzwerkgeräte getestet, und SSH-Anmeldung per Passwort, Shells, SFTP und Portweiterleitungen wurden nicht über das Internet getestet. Der Bericht nennt außerdem Folgearbeiten, etwa die Anzeige der ausgehandelten Algorithmen bei fehlgeschlagener Anmeldung und eine Warnung vor Servern ohne strikten Schlüsselaustausch.
