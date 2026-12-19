---
title: Testando Telnet, SSH e ferramentas de rede contra servidores públicos
slug: public-interop-telnet-ssh-tools
publish: 2027-02-15
summary: Seis serviços Telnet, quatro implementações SSH e as ferramentas de rede, testados só para leitura em 28 de novembro de 2026. Dois bugs reais corrigidos.
source: 41bbdb8031f6
---

Testes contra o próprio código só provam que o código concorda consigo mesmo. Em 28 de novembro de 2026, o cliente Telnet, o motor SSH integrado e as ferramentas de rede do MyTerm foram executados contra serviços públicos feitos para uso anônimo. O relato completo está em [PUBLIC_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/PUBLIC_INTEROP_2026-11-28.md).

## As regras

Cada execução foi leve e só de leitura: uma conexão por servidor e modo, sem conta, sem senha (nem mesmo as senhas de demonstração publicadas), sem abrir canal SSH e sem varrer faixas de endereços. RDP e VNC ficaram de fora de propósito, porque não existem servidores públicos de teste legítimos para eles.

## Telnet: seis servidores, um bug

Uma sonda executou o cliente real através de um ponto de captura que registra cada byte nas duas direções. Depois verificou se o texto exibido pelo MyTerm era idêntico, byte a byte, a uma decodificação independente do que o servidor enviou. Os servidores foram telehack.com, freechess.org, nethack.alt.org, towel.blinkenlights.nl, aardmud.org e um BBS amador. Entre eles, ofereceram autenticação, criptografia, compressão MUD, GMCP e modo de linha, que o cliente recusou. O fluxo exibido bateu com a referência em todos os servidores, sem loops de negociação.

**O bug:** o BBS pede o tipo de terminal antes de aceitar formalmente a oferta do MyTerm de enviá-lo. O cliente só respondia depois que a opção era acordada, então o servidor nunca soube que estava falando com um `xterm-256color`. Como foi o próprio MyTerm que fez a oferta, um pedido desses conta como aceitação, que é também como o telnet do BSD se comporta. Corrigido em [559f224](https://github.com/smodugno/MyTerm/commit/559f224), com um teste de regressão que falha no código antigo.

## SSH: quatro implementações, um bug

O motor integrado conectou a github.com, gitlab.com, test.rebex.net e a um servidor ssh-chat, oferecendo só uma chave descartável recém-gerada, que não está registrada em lugar nenhum. Ele usou um arquivo known_hosts temporário e nunca leu o `~/.ssh`. As execuções cobriram o primeiro uso, uma chave fixada, uma chave fixada com hash e uma fixação propositalmente errada. As impressões digitais das chaves de host bateram com as que o GitHub e o GitLab publicam, e nos dois uma fixação errada foi recusada como "host key changed" antes de a autenticação começar. No ssh-chat, que aceita qualquer chave pública, a chave descartável fez login e o motor desconectou em seguida, sem abrir canal.

**O bug:** no login do ssh-chat, o motor informava um HMAC junto com `chacha20-poly1305`. Esse HMAC é negociado mas nunca usado, porque cifras AEAD trazem a própria verificação de integridade, e o `ssh -v` mostra `<implicit>` para elas. Mostrar um algoritmo que não protege nada é enganoso em uma tela de segurança. Corrigido em [035a9d1](https://github.com/smodugno/MyTerm/commit/035a9d1), com testes.

## Ferramentas de rede

As verificações de porta contra github.com e scanme.nmap.org (um host que o projeto Nmap disponibiliza para isso) mostraram corretamente portas abertas, fechadas e filtradas. A execução também cobriu DNS com sucesso e com falha, ping com respostas e com perda total, e um traceroute com saltos silenciosos e saltos com vários roteadores. Nenhum bug foi encontrado.

## O que isto não cobre

Todas as execuções partiram de um único Mac, por IPv4. O Telnet não foi testado em dispositivos de rede reais, e login SSH com senha, shells, SFTP e encaminhamento de portas não foram testados pela internet. O relato também lista próximos passos, como mostrar os algoritmos negociados quando o login falha e avisar sobre servidores sem troca de chaves estrita.
