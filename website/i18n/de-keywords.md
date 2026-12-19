# German keyword brief for MyTerm.org/de/

How German-speaking network engineers, sysadmins and SREs (Germany, Austria, Switzerland) search for this kind of
tool, and which phrase each translated page is written around. Written on 28 November 2026, before the German titles
and headings.

**Evidence.** No keyword-volume data was available (Google Keyword Planner needs an account: an owner action; Google
Search Console has no German data until /de/ is indexed). Each term below is marked:

- **observed**: the phrase appears in the title or text of a German page found on 28 November 2026 (source given);
- **observed (snippet)**: seen in a search result title or summary, the page itself was not opened;
- **guess**: a natural phrasing for this audience that was not seen in a source. Treat it as a hypothesis to check
  against Keyword Planner and, after launch, against Search Console queries for /de/.

Nothing here says how often a phrase is searched. Rankings are measured after launch, not assumed.

## Terms

| Term | Status | Source / note |
|---|---|---|
| SSH-Client, SSH-Clients | observed (snippet) | giga.de, "SSH-Clients: SFTP-/Terminal-Zugriff und die PuTTY-Alternativen" (title from the result); netzwelt.de download category "SSH-Clients, Telnet-Programme und Kommandozeilen" |
| PuTTY-Alternative(n) | observed (snippet) | same giga.de title; computerwoche.de, "KiTTY: alternativer PuTTY-Client mit Zusatzfunktionen" |
| SSH-Verbindungsmanager | observed (snippet) | korben.info/de, "SSH Pilot – Ein super SSH-Verbindungsmanager für Linux / macOS"; korben.info/de, "SSH-List – Ein SSH-Verbindungsmanager in Rust" |
| Verbindungsmanager (without SSH) | observed (snippet) | the same titles; also how German write-ups describe Ásbrú and Gnome Connection Manager |
| kostenlose Open-Source-Alternative zu Termius | observed (snippet) | korben.info/de, "Termix – Die kostenlose Open-Source-Alternative zu Termius" |
| FTP-Client für Mac | observed (snippet) | computerwoche.de, "Cyberduck – der FTP-Client für Mac-Profis"; "SFTP-Client für Mac" is the guess built from it |
| kostenloser SSH-Client für Windows / Mac / Linux | guess | "kostenlos" is the usual German qualifier in download portals (heise.de/download, netzwelt.de list PuTTY and MobaXterm as free downloads, snippets) |
| SSH-Client mit Tabs | guess | German write-ups say "Tabs" rather than "Registerkarten" for terminal tabs (techrepublic.com/de, Ásbrú and SSH Pilot descriptions, snippets) |
| MobaXterm-Alternative, Alternative zu MobaXterm | guess | no German title seen; English "MobaXterm alternative Mac" results dominate German searches (macpaw.com, setapp.com, alternativeto.net) |
| MobaXterm-Alternative für Mac / für Linux | guess | MobaXterm itself is Windows-only (Mobatek changelog, cited on the pages) |
| Gibt es MobaXterm für Mac? | guess | question form; used only as a question answered with the sourced fact |
| SFTP-Client für Ubuntu | guess | |
| SecureCRT-Alternative | guess | no German result seen; the English form is used in German IT texts |
| Jump-Host, Sprunghost | guess | German admins mostly write "Jump-Host"; "Sprunghost" is rare; the site writes "Jump-Host" |
| serielle Konsole | guess | standard German term; "Console-Kabel" in network-gear manuals |

Context, not for the pages: German search results for these queries also list KiTTY, Bitvise, SmarTTY, mRemoteNG,
Solar-PuTTY, electerm and the OpenSSH client built into Windows 10/11 (computerbase.de, "PuTTY adé: Windows 10 erhält
nativen SSH-Client und -Server", snippet). The comparison pages compare only the products the English pages compare.

## One primary phrase per page

Same rule as the English map in website/README.md ("Search terms"): primary phrase first in the title (at most 60
characters, brand last), in the description (at most 155), the H1 and the first sentence; secondary phrases a few
times as natural sentences. No phrase makes a claim stronger than the English page.

| Page | Primary | Secondary |
|---|---|---|
| /de/ | kostenloser SSH-Client und Verbindungsmanager | SSH-Verbindungsmanager; SSH-Client mit Tabs; MobaXterm-Alternative |
| /de/download | MyTerm herunterladen / Download | SSH-Client für Windows, macOS und Linux |
| /de/download-windows | kostenloser SSH-Client für Windows | SFTP-Client für Windows; PuTTY-Alternative mit Tabs |
| /de/download-macos | kostenloser SSH-Client für Mac | SFTP-Client für Mac; „Gibt es MobaXterm für den Mac?“ (only as a question, FAQ) |
| /de/download-linux | kostenloser SSH-Client für Linux | SFTP-Client für Ubuntu; SSH-Verbindungsmanager für Linux |
| /de/mobaxterm-alternative | MobaXterm-Alternative für Mac und Linux | Open-Source-Alternative zu MobaXterm |
| /de/ssh-client-mac-linux | SSH-Client für Mac und Linux | SSH-Manager für Mac; Terminal mit Tabs |
| /de/termius-securecrt-alternative | Alternative zu Termius und SecureCRT | Alternative zu Royal TS; SSH-Clients im Vergleich |
| /de/alternatives | Alternativen zu PuTTY, Termius, SecureCRT | SSH-Verbindungsmanager im Vergleich |
| /de/faq | question forms: „Ist MyTerm kostenlos?“, „Gibt es MobaXterm für Mac oder Linux?“ | wo SSH-Passwörter gespeichert werden |
| /de/articles/free-ssh-connection-manager | SSH-Client kostenlos (as „Kostenloser SSH-Client …“, paired with SSH-Verbindungsmanager; "kostenlos", not "gratis") | SSH-Verbindungsmanager; SSH-Client für Windows, Mac und Linux; PuTTY-Alternative / PuTTY für Mac; MobaXterm-Alternative für Mac (FAQ question); SSH-Client mit SFTP; Open Source; ohne Abo und ohne Konto |
| /de/articles/is-MyTerm-safe-to-install | Ist MyTerm sicher (title: „Ist MyTerm sicher?“, H1 and first FAQ question: „Ist MyTerm sicher zu installieren?“) | „Der Computer wurde durch Windows geschützt“ (SmartScreen title, Windows de); „nicht verifizierter Entwickler“ / „beschädigt“ (macOS alerts, link to /de/articles/macos-app-is-damaged); signierte und notarisierte Mac-App; Notarisierung prüfen (spctl, codesign); MyTerm im Microsoft Store / Homebrew (only „mit RC1“); Prüfsumme SHA256SUMS |
| /de/articles/mobaxterm-for-mac | „Gibt es MobaXterm für Mac?“ (guess; title „MobaXterm für Mac? Kostenlose Alternativen 2026“, H1 and FAQ only as a question) | MobaXterm-Alternative für Mac / MobaXterm-Alternativen für Mac (guess; first paragraph, H2 of the comparison); kostenlose Alternative zu MobaXterm für den Mac (guess, FAQ question; never „kostenlose MobaXterm…“); Bildschirmfreigabe, XQuartz |
| /de/articles/move-mobaxterm-sessions-to-mac-linux | MobaXterm-Sessions exportieren (guess; title „MobaXterm-Sessions auf Mac oder Linux exportieren“, first sentence) | MobaXterm-Sessions übertragen (guess, H1 „So übertragen Sie Ihre MobaXterm-Sessions auf einen Mac oder Linux“); MobaXterm.ini; MobaXterm-Sessions importieren (guess, H2); „Wo speichert MobaXterm seine Sessions?“ (guess, FAQ) |
| /de/articles/termius-without-account-or-subscription | Termius ohne Konto und ohne Abo (guess; „Konto“ as on the rest of the site, not „Account“) | kostenlose Open-Source-Alternative zu Termius (observed (snippet), korben.info/de, see Terms); Termius ohne Abo kostenlos (guess, FAQ); Local-first-SSH (guess, H1); SSH-Client ohne Konto (guess, H2) |
| /de/articles/free-rdp-client-mac | kostenloser RDP-Client für Mac (guess; title, H1, first sentence, last H2) | Alternative zur Windows App (guess, H1); Alternative zu Microsoft Remote Desktop für Mac (guess, running text); Open-Source-RDP-Client für Mac (guess, FAQ); „Was ist aus Microsoft Remote Desktop für Mac geworden?“ (guess, FAQ) |

## To do with an account (owner)

- Google Keyword Planner: volumes for the primary phrases above, "SSH-Client" vs "SSH Client", "kostenlos" vs
  "gratis", "Verbindungsmanager" vs "Session-Manager".
- After /de/ is indexable: Search Console queries and impressions filtered by /de/ after 30/60/90 days, compared
  with this table; Bing Webmaster Tools (the site already sends IndexNow).
