# SEO keywords, December 2026: "Free SSH connection manager" article

Page: `/articles/free-ssh-connection-manager` (and its six translations). Research done on 2 December 2026.

## How this was researched, and its limits

- Real searches for each query below, reading the titles of the first results. No keyword-volume tool was
  available, so nothing here says how often a phrase is searched. Rank the phrases again with Search Console data
  30, 60 and 90 days after publishing.
- The search tool used does not return "People also ask" boxes or related searches, and Reddit could not be read
  (search and page fetch were both refused). The FAQ questions therefore come from question-form titles on forums
  and Q&A sites, not from Google's PAA box. Results came from a US index, not from local Google or Yandex.
- Several German and French download portals could not be opened, so the evidence for those two languages is partial.

## Search intent

Commercial investigation: the reader already uses PuTTY, MobaXterm, Termius or plain `ssh`, has outgrown it
(too many hosts, a new Mac, a subscription they don't want), and is comparing tools before installing one. They want
a table, prices, platforms and an honest "which one for whom", not a definition. A smaller informational share asks
what a connection manager is; that intent belongs to `/articles/what-is-a-connection-manager`.

## English cluster

| Role | Phrase | Evidence in result titles | Where it goes |
|---|---|---|---|
| Primary | free SSH connection manager | "free SSH client" leads vendor and download titles (WinSCP, Bitvise, PuTTY); "SSH connection manager" leads tool-discovery titles and is mostly held by command-line tools, so a desktop app has room | title, H1, description, first sentence |
| Secondary | open source SSH client | directory and project wording ("free and open source") | short answer, section 7, FAQ |
| Secondary | SSH session manager / saved sessions | Linux-leaning titles; "ssh session manager mac" is crowded by AWS Session Manager, so it is used in prose only | section 1 |
| Secondary | SSH client with SFTP | product descriptors ("SSH and SFTP client"); weak as a bare query | section 3 heading |
| Secondary | PuTTY alternative, PuTTY for Mac | the most common comparison titles ("PuTTY alternatives", "PuTTY for Mac") | FAQ question, section 2, links to `/putty-alternative` |
| Secondary | MobaXterm alternative for Mac | list articles and forum titles ("MobaXterm equivalent for Mac users") | FAQ question, link to `/mobaxterm-alternative` |
| Secondary | Termius alternative, free, no account | launch titles of new clients ("open source alternative to Termius") | section 7, FAQ, link to `/termius-alternative` |
| Secondary | SecureCRT alternative | directory pages only; few articles | "Which one to pick", link to `/securecrt-alternative` |
| Modifier | no subscription, no account | used in launch titles, not as a head term | section 7 |

Left out on purpose: "best SSH client 2026" (the site makes no "best" claims) and "remote desktop manager free"
(navigational, owned by Devolutions; answered once in the FAQ).

This page must not compete with existing ones: "MobaXterm alternative", "PuTTY alternative" and the other
`<tool> alternative` phrases stay primary on their own pages and appear here only as link text.

## Questions used for the FAQ (as found)

"MobaXterm equivalent for Mac users" (vendor community forum), "Similar alternative to MobaXterm on Mac" (Q&A site),
"Best PuTTY alternative for macOS" (network vendor community), "Is Remote Desktop Manager free?" (review site),
"Ask HN: Saving SSH/Telnet sessions in OSX" and "Ask HN: What tools have helped you work on remote servers over SSH?"
(Hacker News titles, not opened again for this note).

## What people say they want (Hacker News threads, as reported by the search; not re-read line by line)

No subscription for a terminal; less memory than Electron clients; the MobaXterm combination of tabs, saved sessions
and an SFTP browser on Mac and Linux; proof that secrets stay local; import and export for a thousand or more
devices. The article's nine checks follow this list. Jump hosts did not come up in the threads read; they are in the
article because the project's own users ask for them.

## Per language (native phrasing, not translations)

| Language | Primary on the page | Secondary | Evidence and doubts |
|---|---|---|---|
| Russian | бесплатный SSH-клиент | менеджер SSH-подключений; SSH-клиент для Windows, Mac и Linux; аналог MobaXterm; аналог PuTTY | "Лучшие SSH-клиенты для Windows, Linux и macOS", "выбираем удобный SSH-клиент" in titles. "аналог" against "альтернатива" was not settled by titles; both are used once |
| Ukrainian | безкоштовний SSH-клієнт | менеджер SSH-підключень; SSH-клієнт для Windows; аналог MobaXterm | few native results, Russian pages rank for Ukrainian queries; low confidence |
| German | SSH-Client kostenlos | PuTTY-Alternative; SSH-Client für Windows, Mac und Linux; Open Source; SSH-Verbindungsmanager | download portals write "kostenlos", not "gratis"; "PuTTY-Alternativen" in magazine titles; "Verbindungsmanager" is rare |
| French | client SSH gratuit | gestionnaire de connexions SSH; alternative à PuTTY; client SSH et SFTP; open source | "Les meilleurs clients SSH gratuits pour Windows"; "gestionnaire de connexions SSH" recurs on one large blog |
| Spanish | cliente SSH gratis | gestor de conexiones SSH; alternativas a PuTTY; cliente SSH para Windows, Mac y Linux; código abierto | "gratis" and "gratuito" both appear in titles; "gestor de conexiones SSH" on two sites |
| Brazilian Portuguese | cliente SSH gratuito | gerenciador de conexões SSH; alternativas ao PuTTY; cliente SSH para Windows, Mac e Linux; código aberto | Brazilian titles use "gerenciador" ("gestor" is European); the exact phrase "gerenciador de conexões SSH" was seen once only |

"MobaXterm alternative" phrasing in German, French, Spanish, Portuguese and Ukrainian was not confirmed by native
titles (only English directory pages ranked).

## Title and description (English)

- Title, 56 characters: `Free SSH connection manager: 12 tools compared | MyTerm`
- Description, 148 characters: `What to look for in a free SSH connection manager, and an honest table of 12 tools:
  price, platforms, open source, SFTP, RDP/VNC, sync and accounts.`

Each language writes its own title (at most 60 characters) and description (at most 155) around its primary phrase.

# Second page: `/articles/is-MyTerm-safe-to-install` (3 December 2026)

Search intent: reassurance before installing. The reader has found MyTerm, downloaded it or is about to, and
either asks "is it safe" or has just seen a system warning and searches its exact words. The words of the system
dialogs are the strongest phrases here, because people paste them into the search box.

| Role | Phrase | Where it goes |
|---|---|---|
| Primary | is MyTerm safe (to install) | title, H1, first FAQ question |
| Secondary | signed and notarized Mac app; how to check notarization (spctl, codesign) | sections 1-3, FAQ |
| Secondary | "Windows protected your PC" (the SmartScreen dialog title); SmartScreen warning unsigned app | Windows section, FAQ |
| Secondary | "unidentified developer", "app is damaged" (macOS dialogs) | macOS section, link to `/articles/macos-app-is-damaged` |
| Secondary | MyTerm Microsoft Store; MyTerm Homebrew / brew install | Windows and Homebrew sections, FAQ (both "with RC1", never as available today) |
| Modifier | SHA256SUMS, checksum | checksum section |

Per language, use the exact localized text of the two system dialogs as Windows and macOS show it in that
language (the SmartScreen title "Windows protected your PC" and the macOS "unidentified developer" / "damaged"
alerts), plus the local form of "is it safe to install". No volume data was available; check Search Console at
30/60/90 days.
