---
title: MyTerm 0.1.0-rc.2: rótulos de ambiente próprios e troca de senhas
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: O RC2 traz rótulos de ambiente próprios, Change e Forget para senhas salvas, colagem mais rígida em PROD e correções no RDP. Assinado e notarizado no macOS.
source: 83979e32926c
---

O [MyTerm v0.1.0-rc.2](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) foi publicado no GitHub em 4 de dezembro de 2026, poucos segundos antes do RC3. Ele é o RC1 ([notícia](/news/release-candidate-1)) mais tudo o que foi mesclado em 3 de dezembro, descrito em detalhes no nosso post [Desde o RC1](/news/since-rc1-labels-and-password-changes). Ainda é um pre-release: não existe versão estável. Se você vai instalar hoje, pegue o [RC3](/news/release-candidate-3), que corrige os problemas conhecidos listados abaixo.

## Download e verificação

A [página do release](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) tem um `.dmg` e um `.zip` para Macs com Apple silicon, um `.msi` e um `.zip` portátil para Windows x64, e `.deb`, `.rpm`, AppImage e `.tar.gz` para Linux x64. O app para Mac é assinado com o nosso Developer ID e notarizado pela Apple. Os arquivos para Windows e Linux ainda não têm assinatura de código, então o Windows SmartScreen exibe um aviso antes da primeira execução. Confira cada arquivo com o `SHA256SUMS`, por exemplo com `shasum -a 256 -c SHA256SUMS --ignore-missing`; veja [como verificar um download](/articles/is-MyTerm-safe-to-install).

## Novidades

### Os seus próprios rótulos de ambiente

Cada time dá nomes diferentes aos seus ambientes: DEV, QA, UAT, o nome de um cliente. **Settings → Hosts → Environment labels** agora aceita os seus, cada um com uma cor e uma opção **production-like**. Um rótulo tipo produção recebe todas as proteções de PROD: a proteção de colagem, nada de reconexão automática e a faixa de PROD; assim, a rede em produção de um cliente fica protegida como a sua própria produção ([#105](https://github.com/smodugno/MyTerm/pull/105)). O [modelo de segurança](/docs/security) explica como funciona a marcação de PROD.

### Change e Forget para uma senha salva

Senhas são trocadas de tempos em tempos. **Change password…** e **Forget password**, no editor de sessões, atualizam ou removem a senha no chaveiro do sistema sem apagar a sessão ([#101](https://github.com/smodugno/MyTerm/pull/101)).

### Option as Meta e Alt as Meta

Para o Emacs e para navegar por palavras no shell: a tecla Option esquerda, a direita ou as duas no macOS, e Alt no Windows e no Linux; desativado por padrão ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Corrigido

- **Proteção de colagem em PROD:** um único comando terminado em quebra de linha rodava na hora em PROD. Agora qualquer colagem com quebra de linha pergunta antes ([#102](https://github.com/smodugno/MyTerm/pull/102)).
- **Remember this password** funciona depois de um erro de digitação ([#101](https://github.com/smodugno/MyTerm/pull/101)).
- **RDP:** a área de trabalho não fica mais preta depois de um redimensionamento ([#97](https://github.com/smodugno/MyTerm/pull/97)), arquivos grandes da área de transferência chegam com indicação de progresso ([#103](https://github.com/smodugno/MyTerm/pull/103)) e nomes de usuário com espaços funcionam ([#117](https://github.com/smodugno/MyTerm/pull/117)).
- **Shift+F10** chega ao programa do terminal ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Melhorado

- **Cmd-clique** em um endereço web simples pergunta antes de abrir; **Enter** abre o único host que sobra em um filtro, a menos que seja PROD; **Move Tab Left** e **Right** no menu Window do macOS ([#106](https://github.com/smodugno/MyTerm/pull/106)).
- A janela About mostra o novo ícone ([#110](https://github.com/smodugno/MyTerm/pull/110)).

## Problemas conhecidos, corrigidos no RC3

- Em alguns shells, fechar uma aba de shell local podia pular a pergunta enquanto um programa estava rodando ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- Em PROD, pressionar Reconnect uma única vez reconectava depois de uma queda da conexão ([#124](https://github.com/smodugno/MyTerm/pull/124)).
- Em uma nova sessão, o Tab pulava os campos de nome de usuário e porta ([#128](https://github.com/smodugno/MyTerm/pull/128)).

## Ainda não testado

- O RC1 e o RC2 foram testados à mão no macOS; esses testes encontraram os problemas acima. No Windows, a CI instala e inicia os arquivos; ninguém testou o RC2 à mão lá.
- Os pacotes do RC2 para Linux, à mão, em um desktop.
- Arquivos grandes pela área de transferência do RDP com um servidor Windows.
- Um aviso de atualização do RC1 para o RC2.

Dúvidas ou problemas? Conte para nós no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
