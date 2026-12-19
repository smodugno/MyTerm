---
title: MyTerm 0.1.0-rc.3: reconexões mais seguras em PROD e um editor de sessões só com o teclado
slug: release-candidate-3
publish: 2026-12-04
kind: announcement
summary: RC3: reconectar em PROD exige dois toques, o Tab chega a todo campo do editor de sessões, cartões de conflito mais claros e cores com mais contraste.
source: 232b734bf2ec
---

O [MyTerm v0.1.0-rc.3](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3) foi publicado no GitHub em 4 de dezembro de 2026, logo depois do [RC2](/news/release-candidate-2). Ele corrige o que os testes manuais do RC1 e do RC2 no macOS encontraram, a maior parte nos lugares onde um deslize custa mais caro: sessões de produção e o teclado. Ainda é um pre-release, e é o release candidate mais recente.

## Download e verificação

Na [página do release](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3): `.dmg` e `.zip` para Macs com Apple silicon, `.msi` e `.zip` portátil para Windows x64, `.deb`, `.rpm`, AppImage e `.tar.gz` para Linux x64. O app para Mac é assinado e notarizado pela Apple; os arquivos para Windows e Linux ainda não têm assinatura de código. Confira cada arquivo com o `SHA256SUMS` ([como](/articles/is-MyTerm-safe-to-install)).

## Corrigido

### Reconectar em PROD exige dois toques

Depois de uma queda da conexão, pressionar **R** uma vez ou clicar uma vez em **Reconnect** reconectava uma sessão PROD. Agora o primeiro toque arma a reconexão e a barra mostra "PROD: press R again or click Reconnect". O **Enter** sozinho nunca reconecta PROD, e o **Esc** desarma. As outras sessões continuam reconectando com um toque só ([#124](https://github.com/smodugno/MyTerm/pull/124)). Uma aba PROD fria de um workspace agora alterna com **Tab** apenas entre o seu cartão e o **Connect**.

### O Tab chega a todo campo do editor de sessões

Em **New session**, o Tab pulava o nome de usuário e a porta e depois ficava rodando entre os chips de ambiente, então não dava para criar uma sessão sem o mouse. Agora o Tab segue a ordem da tela, e as setas escolhem dentro de um grupo de chips ([#128](https://github.com/smodugno/MyTerm/pull/128)).

### Cartões de conflito de arquivos dizem onde, e o Esc funciona

Quando um download ou upload encontra um arquivo existente, o cartão mostra `user@host:port`, mantém o nome do arquivo inteiro e encurta só a pasta. O **Esc** responde com o botão seguro (Skip, ou Cancel em exclusões). Caracteres de controle e bidirecionais em nomes remotos são exibidos, não interpretados, então um nome forjado não consegue se disfarçar ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Remover a marcação PROD pede uma confirmação visível

O segundo Save era intencional, mas fácil de passar despercebido. Os botões agora dizem **Confirm save** e **Confirm & connect** ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Fechar um shell local ocupado volta a perguntar

O RC2 podia fechar sem perguntar um shell que estava rodando um programa. Corrigido ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Novidades

- **Reopen closed tab** no menu da aba, para as dez últimas abas, e um resumo antes que uma importação grave qualquer coisa ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Melhorado

- **Alto contraste:** todas as cores do terminal chegam a pelo menos 7:1; **renomear com F2** pode ser desfeito ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- As verificações de release dos pacotes não podem mais passar por acidente ([#121](https://github.com/smodugno/MyTerm/pull/121)).

## Problemas conhecidos no RC3

- **Open all** em uma pasta iniciava todas as conexões de uma vez, em vez de quatro por vez, e uma senha esgotada não pausava as demais ([#130](https://github.com/smodugno/MyTerm/pull/130)).
- Com cerca de 47 abas abertas no macOS, uma nova aba podia falhar com "Too many open files" ([#129](https://github.com/smodugno/MyTerm/pull/129)).

As duas correções já foram mescladas e estão nos [builds de prévia](https://github.com/smodugno/MyTerm/releases), e vão estar no próximo release candidate.

## Testado e ainda não testado

- Testado à mão: o RC3 no macOS (esse teste encontrou os problemas conhecidos) e o `.deb` do RC3 no Ubuntu 26.04 com X11: terminal, área de transferência, digitação em cirílico, escala 2×, tema escuro.
- As correções acima têm testes automatizados; o cartão de conflito ainda não foi testado com um servidor SFTP real.
- Não testado à mão: Windows (só CI), Wayland, Macs Intel.

Gerencia muitas sessões SSH? O nosso [guia](/docs/guides/manage-many-ssh-sessions) trata de pastas e ambientes. Conte o que você encontrar no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
