# Ukrainian keyword brief for MyTerm.org/uk/

How Ukrainian-speaking network engineers, sysadmins and SREs search for this kind of tool, and which phrase each
translated page is written around. Written on 28 November 2026, before the Ukrainian titles and headings.

**Evidence.** No keyword-volume data was available (Google Keyword Planner needs an account: an owner action; Google
Search Console has no Ukrainian data until /uk/ is indexed). Ukrainian-language pages about SSH clients are few: most
results for Ukrainian queries are English or Russian pages. Each term below is marked:

- **observed**: the phrase appears in the title or text of a Ukrainian page found on 28 November 2026 (source given);
- **observed (snippet)**: seen in a search result title or summary, the page itself was not opened;
- **guess**: a natural phrasing for this audience that was not seen in a Ukrainian source. Treat it as a hypothesis
  to check against Keyword Planner and, after launch, against Search Console queries for /uk/.

Nothing here says how often a phrase is searched. Rankings are measured after launch, not assumed.

## Terms

| Term | Status | Source / note |
|---|---|---|
| SSH-клієнт для Windows | observed (snippet) | cloudzy.com/uk/blog/best-ssh-client-for-windows/ (Ukrainian version of a hosting blog; the snippet calls MobaXterm an "SSH-клієнт для Windows 10") |
| SSH-клієнт, SSH-клієнти | observed (snippet) | the same page; the hyphenated form follows Ukrainian spelling of compounds with a Latin abbreviation |
| клієнт віддаленого входу OpenSSH | observed | man.archlinux.org/man/ssh.1.uk (Ukrainian man page of `ssh`); not used as a search phrase, it shows the established wording |
| підключитися через SSH | observed (snippet) | hostinger.com/ua support article «Як підключитися до хостинг-тарифу через SSH» (title from the result) |
| безкоштовний SSH-клієнт | guess | "безкоштовний" is the usual qualifier in Ukrainian download portals; Russian results use «бесплатный» the same way |
| SSH-клієнт для Mac / для Linux | guess | built from the observed Windows form |
| менеджер SSH-підключень, менеджер підключень | guess | Ukrainian Windows says «підключення» (Підключення до віддаленого робочого стола); «з’єднання» is also used; the site uses «підключень» |
| SSH-клієнт із вкладками | guess | |
| альтернатива PuTTY | guess | no Ukrainian title seen; English "PuTTY alternatives" results dominate (tecmint.com, comparitech.com, alternativeto.net) |
| аналог MobaXterm, альтернатива MobaXterm | guess | the usual Ukrainian form of "X alternative"; results for Ukrainian queries are English (macpaw.com, setapp.com, alternativeto.net) |
| аналог MobaXterm для Mac / для Linux | guess | MobaXterm itself is Windows-only (Mobatek changelog, cited on the pages) |
| Чи є MobaXterm для Mac? | guess | question form; used only as a question answered with the sourced fact |
| SFTP-клієнт для Mac / для Ubuntu | guess | |
| альтернатива Termius / SecureCRT | guess | the English product names are kept |
| jump-хост | guess | Ukrainian admins keep the English term; the site writes «jump-хост» |
| serial-консоль, консольний порт | guess | «консольний порт» is how network-gear manuals and admins name the port |

Context, not for the pages: results for these queries also list KiTTY, Bitvise, Solar-PuTTY, SmarTTY, WinSCP,
electerm and the OpenSSH client built into Windows 10/11. The comparison pages compare only the products the English
pages compare.

## One primary phrase per page

Same rule as the English map in website/README.md ("Search terms"): primary phrase first in the title (at most 60
characters, brand last), in the description (at most 155), the H1 and the first sentence; secondary phrases a few
times as natural sentences. No phrase makes a claim stronger than the English page.

| Page | Primary | Secondary |
|---|---|---|
| /uk/ | безкоштовний SSH-клієнт і менеджер підключень | менеджер SSH-підключень; SSH-клієнт із вкладками; аналог MobaXterm |
| /uk/download | завантажити MyTerm | SSH-клієнт для Windows, macOS і Linux |
| /uk/download-windows | безкоштовний SSH-клієнт для Windows | SFTP-клієнт для Windows; альтернатива PuTTY із вкладками |
| /uk/download-macos | безкоштовний SSH-клієнт для Mac | SFTP-клієнт для Mac; «Чи є MobaXterm для Mac?» (only as a question, FAQ) |
| /uk/download-linux | безкоштовний SSH-клієнт для Linux | SFTP-клієнт для Ubuntu; менеджер SSH-підключень для Linux |
| /uk/mobaxterm-alternative | аналог MobaXterm для Mac і Linux | альтернатива MobaXterm з відкритим кодом |
| /uk/ssh-client-mac-linux | SSH-клієнт для Mac і Linux | SSH-менеджер для Mac; термінал із вкладками |
| /uk/termius-securecrt-alternative | альтернатива Termius і SecureCRT | альтернатива Royal TS; порівняння SSH-клієнтів |
| /uk/alternatives | альтернативи PuTTY, Termius, SecureCRT | порівняння менеджерів SSH-підключень |
| /uk/faq | question forms: «Чи MyTerm безкоштовний?», «Чи є MobaXterm для Mac або Linux?» | де зберігаються SSH-паролі |
| /uk/articles/free-ssh-connection-manager | безкоштовний SSH-клієнт (paired with «менеджер SSH-підключень») | менеджер SSH-підключень; SSH-клієнт для Windows, Mac і Linux; аналог MobaXterm («Чи є аналог MobaXterm для Mac?», FAQ); аналог PuTTY / «Чи є PuTTY для Mac?»; SSH-клієнт із SFTP; з відкритим кодом; без підписки й без облікового запису |
| /uk/articles/is-MyTerm-safe-to-install | чи безпечно встановлювати MyTerm (title: «Чи безпечний MyTerm?», H1 and first FAQ question: «Чи безпечно встановлювати MyTerm?») | «Windows захистив ваш ПК» (SmartScreen title as used elsewhere on this site; exact Windows uk string not confirmed); «невстановлений розробник» / «пошкоджено» (macOS alerts, not checked on a Ukrainian system); підписаний і нотаризований застосунок для Mac; як перевірити нотаризацію (spctl, codesign); MyTerm у Microsoft Store / Homebrew (only «разом із RC1»); контрольна сума SHA256SUMS |
| /uk/articles/mobaxterm-for-mac | «Чи є MobaXterm для Mac?» (question form only; title «MobaXterm для Mac? Безкоштовні аналоги 2026», H1 «Чи є MobaXterm для Mac? Безкоштовні аналоги у 2026 році») (guess) | альтернатива MobaXterm для Mac (first H2 paragraph); безкоштовний аналог MobaXterm для Mac (FAQ); безкоштовні аналоги (guess) |
| /uk/articles/move-mobaxterm-sessions-to-mac-linux | експорт сесій MobaXterm (title «Експорт сесій MobaXterm: перехід на Mac і Linux», H1 «Як експортувати сесії MobaXterm і перенести їх на Mac або Linux») (guess) | як експортувати сесії MobaXterm (FAQ); де MobaXterm зберігає сесії / MobaXterm.ini (FAQ); імпорт сесій MobaXterm у MyTerm (guess). Word order avoids «MobaXterm на Mac» outside questions (banned pattern) |
| /uk/articles/termius-without-account-or-subscription | Termius без облікового запису й підписки (guess; «без акаунта» not used, the glossary fixes «обліковий запис») | чи можна користуватися Termius без облікового запису (FAQ); безкоштовна альтернатива Termius з відкритим кодом (FAQ); local-first SSH-клієнт (English term kept) (guess) |
| /uk/articles/free-rdp-client-mac | безкоштовний RDP-клієнт для Mac (guess) | альтернатива Windows App; альтернатива Microsoft Remote Desktop для Mac; RDP-клієнт для Mac з відкритим кодом (FAQ) (guess) |

## To do with an account (owner)

- Google Keyword Planner (location Ukraine, language Ukrainian): volumes for the primary phrases above,
  "SSH-клієнт" vs "SSH клієнт", "підключень" vs "з’єднань", how many Ukrainian users search in Russian or English.
- After /uk/ is indexable: Search Console queries and impressions filtered by /uk/ after 30/60/90 days, compared
  with this table; Bing Webmaster Tools (the site already sends IndexNow).
