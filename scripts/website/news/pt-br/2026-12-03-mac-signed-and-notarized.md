---
title: O MyTerm para Mac agora é assinado e notarizado pela Apple; a Microsoft Store chega com o RC1
slug: mac-signed-and-notarized
publish: 2026-12-03
kind: announcement
summary: Os builds para Mac agora são assinados com Developer ID e notarizados pela Apple; o macOS os abre sem avisos. A Microsoft Store e o Homebrew chegam com o RC1.
source: 52271690d222
---

Até hoje, todo download do MyTerm para Mac era não assinado, e o macOS avisava: «desenvolvedor não identificado», ou até «danificado». Isso muda agora. Tudo abaixo é o estado em 3 de dezembro de 2026.

## O que há de novo

### Assinado e notarizado no macOS

Os builds para Mac do branch principal agora são assinados com o Developer ID da Apple do projeto, **Developer ID Application: Pavel Stegnii**, e notarizados pela Apple ([#98](https://github.com/smodugno/MyTerm/pull/98)). Verificamos o primeiro, o build 0bbbf8d, no log de build: o `spctl` informa `source=Notarized Developer ID` para o app e para o .dmg, e o ticket de notarização está grampeado (stapled) nos dois. Isso significa que o Mac consegue verificar o ticket sem consultar a Apple antes.

Na prática, um clique duplo abre o MyTerm. Na primeira vez, o macOS pergunta uma vez se você quer abrir um app baixado da internet, como faz com qualquer app de fora da App Store. Nada de ir até **Privacidade e Segurança** para clicar em **Abrir Mesmo Assim**, nada de comando `xattr`. Nosso artigo [O MyTerm é seguro para instalar?](/articles/is-MyTerm-safe-to-install) mostra como verificar a assinatura você mesmo no Terminal.

O novo ícone **Trail** também está no app: o Dock e o Finder já o mostram ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)). A janela About ainda mostra o ícone antigo; essa correção está em revisão.

### Homebrew, com o RC1

Um tap do Homebrew está pronto. Quando o v0.1.0-rc.1 for publicado, este comando vai instalar os release candidates:

```
brew install --cask smodugno/tap/MyTerm@rc
```

Ainda não funciona: o tap recebe o primeiro cask com o RC1.

### Microsoft Store, com o RC1

A conta de desenvolvedor e o nome na Store estão configurados. O job que envia cada release para a Store a partir do pipeline de release está em revisão. A primeira versão vai para a Microsoft junto com o RC1. A revisão da Microsoft costuma levar de um a três dias úteis. Depois da aprovação, a página na Store será apps.microsoft.com/detail/9P17PJMVCL8P. Ela ainda não está no ar, e o MyTerm não está na Store hoje.

Por que a Store importa: a Microsoft assina o que distribui, então uma instalação pela Store não mostra aviso do SmartScreen. Os arquivos .msi e .zip no GitHub continuam não assinados por enquanto, então o Windows pode avisar sobre eles.

## Corrigido

- As mensagens «danificado» e «desenvolvedor não identificado» no macOS, para builds a partir do 0bbbf8d.
- O ícone em branco no Dock no macOS mais recente ([#88](https://github.com/smodugno/MyTerm/discussions/88)).

## Ainda não testado

- A assinatura foi verificada no log de build, ainda não baixando um build de prévia em um Mac recém-instalado e abrindo o app.
- Os builds para Mac são só para Apple silicon. Ainda não há build para Intel.
- O comando do Homebrew e a página na Store só podem ser testados quando o RC1 existir.

Todo download continua vindo com um arquivo `SHA256SUMS`, e o MyTerm continua grátis, sem conta e sem telemetria. Dúvidas, ou ainda aparece algum aviso? Conte para nós no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
