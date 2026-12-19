# Brazilian Portuguese keyword brief for MyTerm.org/pt-br/

How Brazilian network engineers, sysadmins and SREs search for this kind of tool, and which phrase each translated
page is written around. Written on 28 November 2026, before the pt-BR titles and headings.

**Evidence.** No keyword-volume data was available (Google Keyword Planner needs an account: an owner action; Google
Search Console has no Portuguese data until /pt-br/ is indexed). Each term below is marked:

- **observed**: the phrase appears in the title or text of a Portuguese page found on 28 November 2026 (source given);
- **observed (snippet)**: seen in a search result title or summary, the page itself was not opened;
- **guess**: a natural phrasing for this audience that was not seen in a source. Treat it as a hypothesis to check
  against Keyword Planner and, after launch, against Search Console queries for /pt-br/.

Nothing here says how often a phrase is searched. Rankings are measured after launch, not assumed. Sources from
Portugal (pplware.sapo.pt) are marked: European Portuguese wording (gestor, separadores) is not used on the pages.

## Terms

| Term | Status | Source / note |
|---|---|---|
| cliente SSH | observed (snippet) | hardware.com.br, «Usando o SSH no Windows»; thectoclub.com/pt, «10 melhores alternativas ao PuTTY para SSH & Telnet em 2026» |
| cliente SSH para Windows / para Mac / para Linux | guess | the per-system form follows the English pages; the hardware.com.br article is Windows-specific |
| cliente SSH grátis / gratuito | guess | both adjectives are common; the pages use «grátis» (shorter in titles), «gratuito» may appear in running text |
| alternativas ao PuTTY | observed (snippet) | thectoclub.com/pt (title above) |
| alternativa ao MobaXterm | guess | the usual pt-BR form of "X alternative" («alternativa ao …»); the Portuguese snippets seen were search summaries, not pages |
| alternativa ao MobaXterm para Mac / para Linux | guess | MobaXterm itself is Windows-only (Mobatek changelog) |
| alternativa ao Termius, alternativa ao SecureCRT | guess | |
| gerenciador de conexões SSH | observed (snippet) | sourceforge.net/projects/sdkservermatrix (pt summary «Gerenciador de conexões SSH, RDP e SQL*Plus») |
| gerenciador SSH | observed (snippet) | huntscreens.com/pt/products/termique («um gerenciador SSH multiplataforma») |
| gerenciar SSH em time | observed (snippet) | tabnews.com.br, «Qual é a melhor ferramenta para gerenciar SSH em time?» (a question title, Brazilian forum) |
| interface de guias / abas | observed (snippet) | solarwinds.com/pt/free-tools/solar-putty («uma interface de guias»); «abas» is the more common Brazilian word (guess), the pages use «abas» |
| cliente SFTP para Ubuntu | guess | ionos.com/pt-br/digitalguide (title «Como instalar um servidor SFTP do Ubuntu») shows the «… do Ubuntu» pattern for servers; the client query itself was not seen |
| cliente SFTP para Mac | guess | |
| terminal com abas | guess | |
| alternativa ao terminal do Mac | observed (snippet) | setapp.com/pt-br/tutoriais/alternativa-terminal-mac (URL and title) |
| gestor de sessões | observed (snippet), European Portuguese | pplware.sapo.pt, «MTPutty – O Putty com um gestor gráfico de sessões»; not used on the pages |
| jump host | guess | Brazilian docs and chats keep the English term; the pages write «jump host» |
| console serial | guess | the usual Brazilian network-engineer wording; the pages write «console serial» / «consoles seriais» |

## Page map

One primary phrase per page, two or three secondary ones. Used in the title (primary first, brand last, at most
60 characters), the meta description (at most 155), the H1 and the first sentence, as natural sentences.

| Page | Primary | Secondary |
|---|---|---|
| `/pt-br/` | cliente SSH e gerenciador de conexões grátis | alternativa ao MobaXterm; terminal com abas; gerenciador de conexões SSH |
| `/pt-br/download` | baixar o MyTerm | cliente SSH para Windows, macOS e Linux |
| `/pt-br/download-windows` | cliente SSH grátis para Windows | cliente SFTP para Windows; alternativa ao PuTTY |
| `/pt-br/download-macos` | cliente SSH grátis para Mac | cliente SFTP para Mac; existe MobaXterm para Mac? (question form, FAQ) |
| `/pt-br/download-linux` | cliente SSH grátis para Linux | cliente SFTP para Ubuntu; gerenciador de conexões SSH para Linux |
| `/pt-br/mobaxterm-alternative` | alternativa ao MobaXterm | alternativa ao MobaXterm para Mac; para Linux; de código aberto |
| `/pt-br/ssh-client-mac-linux` | cliente SSH para Mac e Linux | gerenciador SSH para Mac; terminal multissessão; abas |
| `/pt-br/termius-securecrt-alternative` | alternativa ao Termius e ao SecureCRT | gerenciador de conexões SSH grátis; clientes SSH comparados |
| `/pt-br/alternatives` | alternativas ao PuTTY, Termius, SecureCRT | comparação de gerenciadores de conexões SSH |
| `/pt-br/faq` | question forms: o MyTerm é grátis?, existe MobaXterm para Mac ou Linux? | onde ficam as senhas SSH |
| `/pt-br/articles/free-ssh-connection-manager` | cliente SSH gratuito (as «Cliente SSH gratuito: …», paired with gerenciador de conexões SSH; «grátis» in running text) | gerenciador de conexões SSH; cliente SSH para Windows, Mac e Linux; alternativas ao PuTTY / existe PuTTY para Mac? (FAQ); equivalente ao MobaXterm para Mac (FAQ question); de código aberto; sem assinatura e sem conta |
| `/pt-br/articles/is-MyTerm-safe-to-install` | MyTerm é seguro? (as «O MyTerm é seguro para instalar?» in H1 and FAQ, «MyTerm é seguro?» in the title) | «O Windows protegeu o computador» (SmartScreen title in pt-BR Windows); «não é possível verificar o desenvolvedor» / «desenvolvedor não identificado» and «está danificado» (macOS); «Privacidade e Segurança» → «Abrir Mesmo Assim»; assinado e notarizado; verificar a assinatura com spctl; MyTerm na Microsoft Store / Homebrew (only as «com o RC1») |
| `/pt-br/articles/mobaxterm-for-mac` | existe MobaXterm para Mac? (question form only, in title, H1 and FAQ; guess) | alternativa ao MobaXterm para Mac (first paragraph, FAQ; guess); alternativas grátis em 2026 (guess); Compartilhamento de Tela / XQuartz as the macOS pieces (guess) |
| `/pt-br/articles/move-mobaxterm-sessions-to-mac-linux` | exportar sessões do MobaXterm (title, first sentence, H2, FAQ; guess) | levar sessões do MobaXterm para o Mac ou o Linux (H1; «para o Mac» keeps it a move, not a product claim; guess); onde o MobaXterm guarda as sessões / MobaXterm.ini (guess); importar sessões do MobaXterm (guess) |
| `/pt-br/articles/termius-without-account-or-subscription` | Termius sem conta e sem assinatura (guess) | dá para usar o Termius sem conta? (H2, FAQ; guess); o Termius é grátis? / sem assinatura (guess); alternativa ao Termius grátis e de código aberto (guess); local-first kept in English (guess) |
| `/pt-br/articles/free-rdp-client-mac` | cliente RDP grátis para Mac (title, H1, H2; «gratuito» in the first sentence; guess) | alternativa ao Windows App (H1; guess); alternativa ao Microsoft Remote Desktop para Mac (guess); cliente RDP de código aberto para Mac (FAQ; guess) |

Context, not for the pages: Portuguese search summaries for these queries mostly list Solar-PuTTY, Bitvise, KiTTY,
Termius and MobaXterm itself. The comparison pages compare only the products the English pages compare.
