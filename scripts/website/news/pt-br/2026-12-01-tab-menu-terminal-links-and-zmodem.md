---
title: Um menu de aba, links no terminal, ZMODEM e log por sessão
slug: tab-menu-terminal-links-and-zmodem
publish: 2026-12-01
kind: announcement
summary: Um menu de aba com Disconnect, links que mostram o endereço real, ZMODEM, log por sessão, senhas SSH lembradas e uma correção no known_hosts.
source: c2866611fc79
---

Tudo isto chegou à main em 1º de dezembro de 2026. As novidades são primeiras etapas, parciais. Tudo está no [build de prévia f1fe4e2 de 1º de dezembro](https://github.com/smodugno/MyTerm/releases/tag/preview-f1fe4e2).

## Adicionado

### Um menu em cada aba

Clique com o botão direito numa aba ou pressione Shift+F10 sobre ela ([#57](https://github.com/smodugno/MyTerm/pull/57)):

- **Duplicate**, **Rename** (⌘⇧R no macOS, Ctrl+Shift+F2 nos outros), **Edit session**, **Open Files**, **Split right**, **Copy SSH command**.
- **Disconnect** encerra a conexão, mas mantém a aba e sua saída. Só R ou o botão Reconnect conectam de novo.
- **Close other tabs**, ou as da esquerda ou da direita. Hosts PROD são sempre nomeados.
- Arraste as abas para reordená-las, ou use Move tab left e right.

### Links no terminal e marcas de comandos

Links OSC 8 (`ls --hyperlink`, `gcc`, `git`) mostram o endereço real antes de abrir qualquer coisa ([#53](https://github.com/smodugno/MyTerm/pull/53)). Links web abrem com ⌘-clique ou Ctrl-clique; links ssh, mailto e rdp perguntam antes; links javascript e data nunca abrem. Com as marcas OSC 133 do shell, você ganha saltos entre prompts, um marcador nos comandos que falharam e **Copy last command output** ([configuração do shell](https://github.com/smodugno/MyTerm/blob/main/docs/user/LINKS_AND_PROMPTS.md)).

### Log, ZMODEM e senhas

- O editor de sessões tem uma aba **Logging**: registrar automaticamente ou nunca, pasta, nome de arquivo com prévia ao vivo, anexar ou criar um arquivo novo, texto puro ou bytes brutos, carimbos de hora. O que você digita nunca vai para o log. **Edit → Save output to file** ou **as HTML** salva o histórico de rolagem ([#58](https://github.com/smodugno/MyTerm/pull/58)).
- Rode `sz` ou `rz` num servidor, switch ou console serial, e o painel oferece receber ou enviar arquivos pelo próprio terminal ([#60](https://github.com/smodugno/MyTerm/pull/60)). Arquivos recebidos nunca substituem os existentes.
- Com o ssh do sistema, o padrão no macOS e no Linux, uma pergunta de senha mostra um cartão com **Remember this password**, nunca marcado por padrão ([#25](https://github.com/smodugno/MyTerm/pull/25)). Como no MobaXterm, a sessão salva depois entra sozinha, mas só num host que já está no known_hosts.

### X11 e o site

- O X11 usa um XQuartz em execução logo depois da instalação, sem sair da sessão, e oferece **Start XQuartz**. As notas do painel não cobrem mais o terminal ([#62](https://github.com/smodugno/MyTerm/pull/62)).
- O site tem [Artigos](/articles/), guias dentro de [Docs](/docs/guides/) e uma página [Comparar](/alternatives) com 12 ferramentas, incluindo mRemoteNG, Remmina, WindTerm e electerm ([#64](https://github.com/smodugno/MyTerm/pull/64), [#68](https://github.com/smodugno/MyTerm/pull/68)). O nome do menu de idioma agora contém o texto visível, algo que o Lighthouse tinha apontado ([#65](https://github.com/smodugno/MyTerm/pull/65)).

## Corrigido

- **Windows: uma conexão aberta enquanto o MyTerm salvava o known_hosts podia falhar.** Agora as gravações travam um arquivo separado e trocam o known_hosts por um novo num só passo, e um known_hosts ilegível interrompe a conexão em vez de contar como "nenhum host conhecido" ([#67](https://github.com/smodugno/MyTerm/pull/67)). A CI do Windows encontrou o problema.
- O editor de sessões volta a rolar, os campos de texto aceitam um clique em qualquer ponto da caixa e "Edit selected session" da paleta funciona ([#57](https://github.com/smodugno/MyTerm/pull/57)).
- A saída salva nunca contém as marcas de comandos ocultas ([03be1dc](https://github.com/smodugno/MyTerm/commit/03be1dc)).

## Ainda não testado

Visto na tela no macOS: links do terminal, o menu de aba, Rename e Disconnect a partir dele, e fechar as abas da esquerda ou da direita. Ainda não visto na tela: arrastar abas, ⌘⇧R, a aba Logging, Save output, a barra de notas do X11, o cartão do ZMODEM e o de lembrar a senha. Não testado: desktops Windows e Linux, ZMODEM por Telnet real, Disconnect contra um host real e senhas lembradas com o ssh do sistema no Windows (sem mudança: ele ainda pergunta no terminal).

Experimentou? Conte o que funcionou numa [issue](https://github.com/smodugno/MyTerm/issues).
