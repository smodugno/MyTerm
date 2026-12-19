---
title: MyTerm 0.1.0-rc.4: dezenas de abas sem "Too many open files" e Open all de quatro em quatro
slug: release-candidate-4
publish: 2026-12-04
kind: announcement
summary: O RC4 eleva o limite de arquivos abertos: dezenas de abas não falham mais com "Too many open files", e o Open all faz login de fato em quatro hosts por vez.
source: 9892a38e69b1
---

O [MyTerm v0.1.0-rc.4](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4) foi publicado no GitHub em 4 de dezembro de 2026. Ele corrige os dois problemas conhecidos do [RC3](/news/release-candidate-3), ambos encontrados nos testes manuais do RC3 no macOS, e não muda mais nada. Continua sendo um pre-release: ainda não existe versão estável.

## Download e verificação

Na [página do release](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4): `.dmg` e `.zip` para Macs com Apple silicon, `.msi` e `.zip` portátil para Windows x64, `.deb`, `.rpm`, AppImage e `.tar.gz` para Linux x64. O app para Mac é assinado e notarizado pela Apple; os arquivos para Windows e Linux ainda não têm assinatura de código, por isso o Windows SmartScreen exibe um aviso. Confira cada arquivo com o `SHA256SUMS` ([como](/articles/is-MyTerm-safe-to-install)).

## Corrigido

### Dezenas de abas sem "Too many open files"

Com 47 abas abertas (30 sessões SSH do **Open all** e 17 shells locais), o shell local seguinte falhava com "Too many open files (os error 24)", e falhava de novo ao tentar outra vez. Um app de Mac iniciado pelo Finder ou pelo Dock recebe um limite flexível (soft limit) de 256 arquivos abertos, e o MyTerm nunca o aumentava, enquanto cada aba de terminal mantém alguns descritores de arquivo. Agora o MyTerm aumenta o próprio limite flexível na inicialização, até o limite rígido (hard limit), mas no máximo para 10.240, no macOS e no Linux. Ele nunca reduz o limite e nunca deixa de iniciar por causa disso. O Windows não tem esse tipo de limite ([#129](https://github.com/smodugno/MyTerm/pull/129)).

### Open all faz login em quatro hosts por vez

O **Open all** em uma pasta com 12 hosts dizia que quatro estavam conectando e oito aguardando, mas o servidor via todas as 12 conexões antes de qualquer senha ser digitada. Quando uma senha falhava repetidas vezes, nada parava. Quatro por vez faz diferença em redes reais: o OpenSSH começa a recusar conexões não autenticadas além do que permite a configuração `MaxStartups`, e uma senha errada tentada em muitos hosts pode bloquear uma conta. Agora uma aba mantém a sua vaga até o login terminar: autenticada, com falha, sem tentativas restantes, desconectada ou fechada. Um prompt de senha que ainda está aberto também mantém a vaga. Um login com falha pausa os demais, com **Resume** e **Cancel the rest**, mesmo que você tenha fechado essa barra. Sessões PROD nunca entram na fila ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Melhorado

- Cada aba de terminal usa um descritor de arquivo a menos: 4 em vez de 5 no macOS, medido por um teste ([#129](https://github.com/smodugno/MyTerm/pull/129)).
- Se o limite for atingido mesmo assim, a mensagem informa o limite e o número de terminais abertos, e sugere fechar abas.
- Um **Open all** pausado sem nada em andamento para o seu timer, então uma janela ociosa não faz nenhum trabalho ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Novidades

- `MyTerm_DEBUG_FDS=1` mostra o limite de arquivos abertos antes e depois do aumento, para relatórios de bug.

## Ainda não testado

- As duas correções têm testes de regressão: um reduz o limite para 256 e depois abre 70 sessões de terminal locais; o outro conta as conexões aceitas em um laboratório simulado e, com o código antigo, falha com 12 em vez de 4.
- Ainda não repetido à mão: o app assinado iniciado pelo Finder com 47 ou mais abas reais, e o **Open all** contra um servidor SSH real com uma senha errada.
- Windows e Linux: só CI para essas correções.

Trabalha com inventários grandes? Veja o nosso guia para [gerenciar muitas sessões SSH](/docs/guides/manage-many-ssh-sessions) e conte o que você encontrar no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
