---
title: Onde o MyTerm está e como ajudar
slug: roadmap-and-contributing
publish: 2027-04-12
summary: A última publicação da primeira série: o que diz o rastreador de recursos, como é o roadmap até a 1.0 e as contribuições que mais ajudam agora.
source: fd4c57dcd3d4
---

Esta é a vigésima publicação semanal. A série começou pela página Hosts e passou por SSH, arquivos, túneis, consoles, log e releases. Cada publicação descreveu o que existia quando foi escrita, em 28 de novembro de 2026, com os commits por trás. Esta dá um passo atrás.

## Contando com honestidade

O MyTerm registra cada recurso planejado em um único arquivo legível por máquina, [docs/features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml), que também alimenta as tabelas de recursos deste site. Em 28 de novembro de 2026 ele listava 200 recursos:

- 53 parciais: funcionam, mas nem todo item de aceitação foi atendido ou verificado;
- 1 em andamento;
- 146 planejados;
- **nenhum marcado ainda como implementado ou verificado.**

Essa última linha é proposital. Nesse arquivo, `implemented` significa que o recurso atende aos critérios de aceitação, e `verified` exige também testes passando em todas as plataformas a que ele se aplica ([ENGINEERING_RULES.md](https://github.com/smodugno/MyTerm/blob/main/docs/ENGINEERING_RULES.md)). A maior parte do que estas publicações mostraram é real e utilizável, e ainda assim parcial por essa medida. Nenhuma porcentagem de progresso é publicada além dessas contagens.

## O caminho até a 1.0

O [roadmap](https://github.com/smodugno/MyTerm/blob/main/ROADMAP.md) resume o escopo da 1.0 em uma linha. Ele cobre um terminal rápido na GPU e shells locais, SSH com jump hosts, agente e MFA, segurança da identidade do host e SFTP com transferências verificadas. Depois vêm túneis, consoles seriais, 10.000 sessões com importação do MobaXterm, do PuTTY e do OpenSSH, workspaces, log, destaque, a paleta de comandos e verificação de atualizações assinada, no macOS, no Windows e no Linux. Telnet e mosh vêm em seguida, depois RDP embutido, VNC, X11 e FTP/FTPS no app, e mais tarde a caixa de ferramentas de rede e recursos corporativos, como um arquivo de políticas e uma CLI de automação. O roadmap não promete datas, e todos os níveis são grátis.

As lacunas apontadas nas publicações anteriores, como divisões aninhadas, arquivos de regras para as cores da saída, login com gerenciadores de senhas, a sessão FTP no app, log de shells do Windows e assinatura de código, estão todas dentro desses marcos.

## Como ajudar

O MyTerm é Apache-2.0 e continua grátis: sem edição paga, sem contas, sem telemetria. O [guia de contribuição](https://github.com/smodugno/MyTerm/blob/main/CONTRIBUTING.md) diz o que mais ajuda nesta fase:

1. **Relatos de bugs e fluxos de trabalho reais.** Como você realmente trabalha com 50 abas e alguns milhares de hosts vale mais do que um pedido de recurso. Use as [GitHub Issues](https://github.com/smodugno/MyTerm/issues) ou as [Discussions](https://github.com/smodugno/MyTerm/discussions).
2. **Testes no Windows e no Linux.** A maioria das linhas "não verificado" destas publicações é sobre esses dois sistemas. Uma execução de um build de prévia em uma máquina limpa, com um relato por escrito, fecha lacunas reais.
3. **Leitura dos documentos de projeto** em `docs/`, apontando o que está errado.
4. **Código**, com sign-off pelo [Developer Certificate of Origin](https://developercertificate.org/), em um pull request com conventional commits e CI verde nos três sistemas.

Duas regras valem em toda contribuição. Nunca inclua nomes de host, endereços, credenciais ou saídas reais de clientes: use dados sintéticos, como fazem todas as capturas de tela destas publicações. E não afirme um resultado de teste, plataforma ou benchmark que você não executou. Para compilar o MyTerm você mesmo, veja o [guia de build](https://github.com/smodugno/MyTerm/blob/main/docs/BUILD_GUIDE.md). Problemas de segurança seguem pela [política de segurança](https://github.com/smodugno/MyTerm/blob/main/SECURITY.md), não por uma issue pública.

Obrigado pela leitura. As notícias continuam no [feed Atom](/news.xml), e o registro completo de desenvolvimento está na [página de notícias](/news).
