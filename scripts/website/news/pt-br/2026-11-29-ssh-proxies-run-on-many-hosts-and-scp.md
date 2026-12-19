---
title: Proxies SSH, um comando em muitos hosts e SCP para equipamentos de rede
slug: ssh-proxies-run-on-many-hosts-and-scp
publish: 2026-11-29
kind: announcement
summary: SSH via SOCKS5, HTTP e comandos de proxy, um comando em muitos hosts com um canário primeiro e SCP para equipamentos sem SFTP. Primeiras prévias.
source: c0b711fb87a6
---

Tudo abaixo já está no branch principal e entra no próximo build de prévia, salvo indicação em contrário. Recursos novos são primeiras partes, marcadas como parciais.

## Novidades

### SSH através de um proxy

Uma sessão SSH salva pode passar por um proxy SOCKS5, um proxy HTTP CONNECT ou um comando de proxy, como o gerenciador de sessões de um provedor de nuvem (`aws ssm start-session --target %h`). A configuração fica no editor de sessões, em **Network → Proxy** ([#38](https://github.com/smodugno/MyTerm/pull/38)).

- Também funciona na frente de jump hosts.
- Um comando de proxy é uma lista de argumentos, nunca uma linha de shell.
- A senha de um proxy vem só de uma credencial de senha com nome cuja lista de hosts inclui o proxy, e exige o motor SSH integrado.
- Uma sessão com configurações de proxy inválidas não abre; ela nunca recorre a uma conexão direta.
- Com o motor OpenSSH do sistema, comandos de proxy são recusados no Windows por enquanto.

### Rodar um comando em muitos hosts

**Tools → Run command on hosts…** usa os hosts selecionados na barra lateral ([#40](https://github.com/smodugno/MyTerm/pull/40)).

- **Preview** lista cada host com seu ambiente, endereço, cadeia de saltos e a forma como vai fazer login.
- Um host canário roda primeiro; você lê o resultado e depois aperta Continue.
- Hosts PROD, e hosts sem ambiente, precisam cada um de uma marcação e ganham seu próprio canário.
- Um registro de auditoria é gravado antes de qualquer envio.
- Os resultados são agrupados por saída idêntica e podem ser exportados como TSV ou JSON.

Só com o motor integrado; ainda sem comandos de várias linhas.

### SCP quando o equipamento não tem SFTP

Roteadores, switches e appliances muitas vezes recusam SFTP. O painel Files agora passa para o **SCP mode**: digite um caminho e use **Download** ou **Upload files…**, pela própria conexão do terminal ([#41](https://github.com/smodugno/MyTerm/pull/41)).

- Com as somas de verificação ligadas, os dois sentidos são conferidos com SHA-256.
- Substituir um arquivo existente pergunta antes: o SCP não grava com nome temporário.
- Só arquivos avulsos; pastas ainda não.

### Novidades menores

- tmux, vim e neovim podem copiar para a sua área de transferência (OSC 52), só logo depois de você digitar naquele painel e até 1 MB. ⌘-clique (Ctrl-clique no Windows e no Linux) abre endereços web ([#34](https://github.com/smodugno/MyTerm/pull/34)).
- O motor SSH integrado oferece primeiro a troca de chaves pós-quântica ML-KEM ([#37](https://github.com/smodugno/MyTerm/pull/37)).
- O site tem uma página de [roadmap](/roadmap) ([#42](https://github.com/smodugno/MyTerm/pull/42)).

## Corrigido

- A caixa Connect aceita endereços `rdp://` e `vnc://`; fechar uma aba com RDP ativo cita a sessão em vez de "0 live sessions" ([#32](https://github.com/smodugno/MyTerm/pull/32)).
- A correção do texto branco invisível no tema High contrast foi incorporada ([#30](https://github.com/smodugno/MyTerm/pull/30)).
- Uma atualização de biblioteca por causa de um alerta de segurança no curve25519-dalek; nossos builds não usavam o código afetado ([#36](https://github.com/smodugno/MyTerm/pull/36)).
- A página de [privacidade](/privacy) agora cita o Cloudflare Web Analytics, que não usa cookies ([#35](https://github.com/smodugno/MyTerm/pull/35), [#39](https://github.com/smodugno/MyTerm/pull/39)).
- **Prévia de copiar e colar no RDP (ainda em revisão, não incorporada):** copiar vários arquivos na sessão remota colocava só o primeiro na área de transferência do Mac, e o Finder colava um arquivo. Agora todos vão, e uma gravação incompleta é informada como erro. Encontrado num teste real com Windows Server 2022 ([a0cfb84](https://github.com/smodugno/MyTerm/commit/a0cfb84)).

## Ainda não testado

Os testes de macOS e Windows no GitHub estão sendo pulados; estas mudanças só passaram pela execução de Linux. Proxies, SCP e Run on hosts não foram testados à mão no Windows nem no Linux, e as telas novas não foram conferidas no app rodando. O SCP ainda não foi usado com um equipamento de rede real, e o SCP pelo motor OpenSSH do sistema não foi testado de ponta a ponta.

Experimentou? Conte o que funcionou numa [issue](https://github.com/smodugno/MyTerm/issues).
