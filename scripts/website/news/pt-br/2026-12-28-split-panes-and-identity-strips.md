---
title: Painéis divididos, entrada múltipla e uma faixa de identidade por painel
slug: split-panes-and-identity-strips
publish: 2026-12-28
summary: Até nove painéis por aba em uma só conexão SSH, digitação em todos ao mesmo tempo sem tocar a produção por engano e uma faixa em cada painel.
image: assets/crops/split-detail.png
image_alt: Dois painéis zsh locais lado a lado, cada um com sua faixa de identidade.
image_full: assets/shots1120/terminal-split-dark.png
image_caption: Dois painéis em uma aba, cada um com sua faixa de identidade. Dados de demonstração sintéticos.
source: 68c0f76f7f5e
---

Os painéis divididos chegaram ao MyTerm em 27 de novembro de 2026 ([05543fd](https://github.com/smodugno/MyTerm/commit/05543fd)), e a forma como cada painel mostra sua identidade foi refeita em 28 de novembro.

## Dividir

Uma aba comporta até nove painéis, organizados em colunas, linhas ou grade (Change Split Layout alterna entre eles).

| Ação | macOS | Windows e Linux |
|---|---|---|
| Dividir à direita | ⌘D | Alt+Shift+= |
| Dividir para baixo | ⌘⇧D | Alt+Shift+- |
| Próximo / anterior painel | ⌘] / ⌘[ | pela paleta de comandos |
| Fechar o painel em foco | ⌘W | Ctrl+Shift+W |

Você também pode clicar em um painel para focá-lo. Em abas SSH, a divisão reutiliza a conexão da aba, então o novo painel abre um shell sem segundo login. Isso foi conferido em uma VM de laboratório com três painéis.

Fechar um único painel ativo em uma divisão pergunta antes, como acontece ao fechar uma aba com sessões ativas.

## Entrada múltipla

A entrada múltipla (⌘⌥I no macOS, Ctrl+Shift+I no Windows e no Linux) digita em todos os painéis da aba ao mesmo tempo: teclas, texto de métodos de entrada e colagens confirmadas. Cada painel participante ganha um contorno e o selo MULTI-INPUT, e uma faixa fixa informa quantos painéis estão incluídos e tem um botão Stop.

Os painéis de produção ficam de fora por padrão. Você os inclui com um segundo clique deliberado, e um anel separado mostra quais painéis participam, para não ser confundido com o foco do teclado ([cd56c0b](https://github.com/smodugno/MyTerm/commit/cd56c0b)). A entrada múltipla também ganhou cor própria em vez do âmbar de staging, então "digitando em vários painéis" e "isto é staging" não se parecem mais.

## Uma faixa por painel

Em 28 de novembro, a faixa de identidade de cada painel passou a começar com a própria placa e faixa de ambiente ([c281596](https://github.com/smodugno/MyTerm/commit/c281596)). Uma aba pode ter um painel de staging e um de produção lado a lado. A aba mostra o mais sensível deles, e a barra de status acompanha o painel em foco. O painel em foco é marcado com uma linha de destaque em vez de uma moldura em volta do painel inteiro ([f8488b5](https://github.com/smodugno/MyTerm/commit/f8488b5)). O painel Files e o Commander pegam o ambiente do próprio painel, não da aba ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

Durante essa verificação apareceu um bug real: com um caminho de pasta pessoal longo, o caminho reserva do socket de controle do OpenSSH na pasta temporária do macOS passava do limite de 104 bytes para caminhos de socket, e o ssh falhava com "ControlPath too long". O MyTerm agora tenta caminhos candidatos até um caber, com um `/tmp` de dono verificado por último.

## O que ainda não está pronto

Em 28 de novembro de 2026, as divisões são planas: não há árvores de divisão aninhadas, nem mudança de foco por direção, nem redimensionamento arrastando, e os layouts não são salvos e restaurados. Isso está listado em TERM-004 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
