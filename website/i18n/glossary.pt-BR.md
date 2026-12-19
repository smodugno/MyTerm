# Brazilian Portuguese glossary for MyTerm.org/pt-br/

For translators and reviewers of website/i18n/pt-BR.toml. The reader is a Brazilian network engineer, sysadmin or SRE
who knows the English terms. Write for them, not word for word: a Brazilian technical writer's sentence, «você»,
facts exactly as in the English source. Numbers 9,9 MB and 10.000; dates 28/11/2026 (long form «28 de novembro de 2026»);
prices as the vendor publishes them, written US$&nbsp;10, €&nbsp;49 (the amount never changes).

## Never translated

- Product and company names: MyTerm, MobaXterm, Mobatek, PuTTY, SecureCRT, VanDyke, Termius, Royal TS / TSX,
  Remote Desktop Manager, Devolutions, Tabby, Xshell, NetSarang, OpenSSH, GitHub (GitHub Releases, GitHub Actions,
  GitHub Discussions), Homebrew, MacPorts, Remmina, FreeRDP, TigerVNC, RealVNC, TightVNC, UltraVNC, 1Password,
  Bitwarden, KeePassXC, GNOME Keyring, KWallet, Secret Service, Wine, PlayOnMac, CrossOver, Zed, GPUI, Rust,
  JetBrains Mono, Cloudflare Pages, Google Analytics.
- Protocols and standards: SSH, SFTP, FTP/FTPS, Telnet, RDP, VNC, mosh, SOCKS, X11, Wayland, Vulkan, Direct3D, D-Bus,
  OSC 7, MFA, keyboard-interactive, ProxyJump, ed25519, SHA-256, DCO, CI, GPU, CLI.
- Environment tags as the app shows them: PROD, STG, LAB (in running text «staging» and «lab» stay as in English).
- Everything in `<code>`, `<kbd>`, `<pre>`: commands, paths, file names, keys, package names, feature IDs (APP-102).
- Licence names: Apache-2.0, Apache License 2.0, MIT.
- **The app's own UI labels**, because the app is in English: Hosts page, Sessions sidebar, Files dock, Commander,
  menu commands (File → Import MobaXterm Sessions), "Connect to PROD", "MyTerm credential". Name the place in
  Portuguese around them: «página Hosts», «painel Files», «barra lateral Sessions».
- Third-party UI labels: the label a Brazilian Portuguese system shows, e.g. «Mais informações» / «Executar assim
  mesmo» (SmartScreen), «Ajustes do Sistema» → «Privacidade e Segurança» → «Abrir Mesmo Assim» (macOS), «Gerenciador de
  Credenciais», «Conexão de Área de Trabalho Remota», «Acesso às Chaves», «Chaves do iCloud». A label that the source
  quotes in English and that has no fixed Portuguese form stays English (<q>Desktop development with C++</q>).
- Common borrowings that Brazilian engineers use as they are: build, release, pre-release, commit, push, pull request,
  workflow, issue, log, shell, prompt, snippet, workspace, plugin, roadmap, changelog, loopback, headless, staging.
- Plates on the site: PREVIEW stays (it matches the preview-… release tags); RC1 stays RC1 (the release-candidate plate since 2026-12-03, replacing PRE-ALPHA/«PRÉ-ALFA»).

## Fixed translations

| English | Brazilian Portuguese |
|---|---|
| SSH client | cliente SSH |
| SFTP client | cliente SFTP |
| connection manager | gerenciador de conexões (SSH connection manager: gerenciador de conexões SSH) |
| SSH manager | gerenciador SSH |
| MobaXterm alternative | alternativa ao MobaXterm |
| free, open-source | grátis e de código aberto (titles: «open source» only when space is short) |
| free (price) | grátis; never «livre» (that is the free-software sense) |
| release candidate | release candidate (versão candidata, RC); «está em release candidate» |
| stable release | release estável |
| code-signed / signed and notarized | assinado (assinatura de código) / assinado e notarizado pela Apple |
| pre-alpha (only in news posts written before 2026-12-03; never for the current status) | pré-alfa |
| unsigned preview build | build de prévia não assinado |
| signed release | release assinado |
| build from source | compilar a partir do código-fonte; a compilação a partir do código-fonte |
| saved hosts / sessions | hosts salvos / sessões salvas |
| tab / tabbed terminals | aba / terminais em abas |
| pane / split panes | painel / painéis divididos |
| jump host | jump host |
| hop chain | cadeia de saltos |
| host key / fingerprint | chave de host / impressão digital |
| a changed host key is a hard stop | uma chave de host alterada bloqueia a conexão |
| tunnel | túnel (túnel SSH) |
| serial console | console serial |
| OS keychain | chaveiro do sistema (macOS: Keychain do macOS; login keychain: chaveiro de login) |
| credential | credencial |
| secret | segredo |
| identity strip | faixa de identidade |
| paste guard | proteção de colagem |
| scrollback | histórico de rolagem |
| command palette | paleta de comandos |
| built-in SSH engine | motor SSH integrado |
| verified transfer | transferência verificada |
| atomic rename | renomeação atômica |
| partial / planned (status chips) | parcial / planejado |
| feature status | status dos recursos |
| What works today | O que já funciona |
| Getting started | Primeiros passos |
| Security model | Modelo de segurança |
| telemetry | telemetria |
| demo data (synthetic) | dados de demonstração sintéticos |

## Phrases to avoid

The same rules as the English pages (website/README.md, "Search terms") and NAME_CHECK mitigation 2, in Portuguese.
The `banned` patterns in pt-BR.toml enforce the first four.

- «MobaXterm grátis», «MobaXterm gratuito», «clone do MobaXterm», «MobaXterm 2»: MyTerm is not a version of MobaXterm.
- «MobaXterm para Mac / para Linux» as a claim. Write «alternativa ao MobaXterm para Mac» or ask the question
  («Existe MobaXterm para Mac?»), as the FAQ does.
- «o melhor cliente SSH», «a melhor alternativa», «mais rápido que …», «nº 1»: no superlatives without a source.
- Any mention of how the text was made (no «tradução automática», «IA» and the like).
- «PuTTY grátis», «clone do Termius» and the same for every other product: name them only to describe compatibility.
- European Portuguese forms: «gestor», «separadores», «ficheiro», «palavra-passe», «ecrã». Use «gerenciador», «abas»,
  «arquivo», «senha», «tela».
- Softening the facts: «quase pronto», «estável», «testado no Windows». Status words are exactly the English ones:
  pré-alfa, não assinado, parcial, planejado, não verificado.
