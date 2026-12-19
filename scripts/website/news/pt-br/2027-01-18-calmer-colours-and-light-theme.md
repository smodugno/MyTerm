---
title: Cores de ambiente mais calmas e um tema Light mais suave
slug: calmer-colours-and-light-theme
publish: 2027-01-18
summary: Só a produção mantém a marca vermelha nas listas, staging e lab ficaram mais discretos e o tema Light perdeu o branco puro, com testes de contraste no hover.
image: assets/crops/hero-hosts-light.png
image_alt: Detalhe legível da página Hosts no tema claro, com busca e cartões marcados PROD e STG.
image_full: assets/shots1120/hosts-light.png
image_caption: A página Hosts no tema Light. Dados de demonstração sintéticos.
source: 89d61db96ba7
---

Quando todas as linhas de uma lista têm uma marca colorida, nenhuma se destaca. Em 28 de novembro de 2026 o MyTerm mudou a forma como os ambientes aparecem nas listas e suavizou o tema Light. A cor que mais importa, o vermelho da produção, agora tem menos concorrência.

## Listas mais discretas

A mudança chegou em [b21e3a0](https://github.com/smodugno/MyTerm/commit/b21e3a0). Na barra lateral, nos cartões e na lista da página Hosts e na lista de túneis:

- **PROD mantém a placa colorida.** É o único ambiente que a mantém.
- **Staging e lab viraram um pequeno quadrado colorido mais um rótulo cinza**, alinhados à direita em uma coluna, para ficarem enfileirados em vez de formarem uma borda irregular.
- **Só os cartões PROD têm a borda vermelha.** Os resumos dos grupos listam a produção primeiro.
- **Uma pasta recolhida que contém produção diz "N prod"**, então você não consegue esconder um host de produção dobrando a pasta.
- Uma sessão aberta é um pequeno anel em vez de um ponto verde, e os cartões não repetem mais o ícone de conexão para SSH.

As pastas ganharam um ícone de pasta cinza-ardósia preenchido, na mesma coluna dos ícones de sessão. As linhas da barra lateral agora ocupam a largura toda, e a coluna de endereço só aparece quando a barra lateral tem pelo menos 320 px.

Onde a segurança depende disso, nada mudou: a faixa de identidade, a aba, a paleta, as confirmações e o cabeçalho do editor de sessões estão exatamente como antes.

## Um tema Light mais suave

O tema Light ficou cerca de 5 % mais escuro, sem superfícies em branco puro e com cartões sem borda ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)). O fundo do terminal claro passou de `#FCFCFA` para `#F0EFEB`, com sete cores ANSI brilhantes substituídas para continuarem legíveis sobre ele ([2396081](https://github.com/smodugno/MyTerm/commit/2396081)).

## Contraste é um teste, não uma promessa

O MyTerm tem os temas Dark, Light, High contrast e Follow system desde 27 de novembro ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). As cores são papéis mapeados por tema em um único lugar, e um teste verifica todos os temas: 4,5:1 para texto (7:1 no alto contraste) e 3:1 para bordas de controles.

O trabalho novo estendeu esse teste às linhas com hover e selecionadas, para texto, marcas de ambiente e placas. Ele falha com as cores Light antigas: a marca de staging em uma linha com hover tinha 2,89:1, abaixo da linha de 3:1. E passa com as novas. Os poucos pares de cores isentos são nomeados no teste em vez de pulados em silêncio. O esquema claro do terminal tem sua própria verificação de contraste, que também fixa o novo fundo.

## O que ainda não está pronto

Em 28 de novembro de 2026, o recurso de temas (APP-002 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) está em andamento: cores de destaque selecionadas e a importação de esquemas de terminal ainda estão planejadas.
