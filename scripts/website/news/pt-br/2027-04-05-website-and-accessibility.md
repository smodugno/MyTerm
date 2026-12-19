---
title: O site e a acessibilidade no app e no site
slug: website-and-accessibility
publish: 2027-04-05
summary: Como o MyTerm.org é feito (estático, CSP rígida, Google Analytics) e o que o MyTerm já faz por quem usa o teclado e pelo contraste, incluindo o que falta.
image: assets/crops/hosts-theme-high-contrast.png
image_alt: Cartões de hosts no tema de alto contraste com marcas de ambiente.
image_full: assets/shots1120/hosts-high-contrast.png
image_caption: Cartões de hosts no tema High contrast. Dados de demonstração sintéticos.
source: e8a93d3157e4
---

Este site entrou no ar em 28 de novembro de 2026 ([b10c857](https://github.com/smodugno/MyTerm/commit/b10c857)). Ele segue as regras do app: nada escondido, nada afirmado que não esteja no repositório.

## Como o site é feito

O site é HTML e CSS simples no Cloudflare Pages, com alguns scripts pequenos nossos: um preenche os botões de download a partir da API do GitHub Releases, outro abre as capturas de tela em um visualizador, e um terceiro carrega o Google Analytics. Não há fontes web nem frameworks. O Google Tag Manager e o Google Analytics contam as visitas em todas as páginas, com cookies, a menos que você desative na [página de privacidade](/privacy#analytics) ou que o seu navegador envie Global Privacy Control; os recursos de publicidade ficam desligados. A única outra requisição a outro site é a lista de releases de `api.github.com` nas páginas de download e de releases. Os cabeçalhos de resposta definem uma Content Security Policy rígida (`default-src 'none'`; scripts, estilos e imagens deste site mais os scripts de tags e de análise do Google, sem scripts inline). A página de privacidade diz exatamente isso.

Algumas regras mantêm o site honesto ([680e9db](https://github.com/smodugno/MyTerm/commit/680e9db)):

- Uma única frase descreve o estado dos releases em todo lugar. Em 28 de novembro ela era "ainda não há release assinado"; desde 3 de dezembro ela cita o primeiro release candidate e diz quais builds são assinados. Os builds de prévia são identificados como builds de teste, nunca como downloads de um release.
- As tabelas de recursos vêm do `docs/features.toml`, e o changelog do `CHANGELOG.md`.
- As páginas trazem uma linha "Última atualização" com data.
- O registro de desenvolvimento é gerado a partir do histórico do git, com link para cada commit.

## Acessibilidade no site

O redesenho de 28 de novembro ([64b9ce2](https://github.com/smodugno/MyTerm/commit/64b9ce2)) deixou as capturas de tela legíveis. As janelas inteiras aparecem em 1:1 e os recortes de detalhe em tamanho natural, e toda imagem abre em um visualizador que funciona pelo teclado. Sem JavaScript, é um link simples para o PNG. O texto do corpo tem 17 px, com linhas de cerca de 68 caracteres. Há um link para pular ao conteúdo, o tema claro acompanha o escuro, o menu móvel é um elemento nativo de revelação, e nada rola para o lado com 375 px de largura. Os links do rodapé têm áreas de toque de 24 px, e o que não pode ser usado é texto, não botão falso.

## Acessibilidade no app

- **Teclado primeiro.** Desde 27 de novembro, Tab e Shift+Tab percorrem botões, abas, cartões de host e linhas de menu, com um anel de foco visível, e Enter ou Espaço acionam o controle em foco ([32aad5e](https://github.com/smodugno/MyTerm/commit/32aad5e)). Os campos de texto só mostram o anel quando o foco chegou pelo teclado, então um clique não deixa um anel perdido.
- **O contraste é testado.** Todo tema é verificado por um teste: 4,5:1 para texto, 7:1 no High contrast e 3:1 para bordas de controles ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Desde 28 de novembro, o teste também cobre linhas com hover e selecionadas ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)).
- **Um tamanho mínimo de texto.** O texto de 10 px acabou: marcas e teclas desenhadas têm pelo menos 11 px (12 px no Windows), e dicas e legendas 12 px ([ea245c4](https://github.com/smodugno/MyTerm/commit/ea245c4)).
- **Palavras, não só cores.** PROD, Telnet "not encrypted", LOG FAILED e "Connect to PROD" aparecem por extenso, então não dependem de distinguir vermelho de verde.

## O que ainda não está pronto

Em 28 de novembro de 2026, o suporte a leitores de tela para a saída do terminal está **planejado** (TERM-013 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) e não foi testado com VoiceOver, NVDA ou Orca. O tratamento de movimento reduzido e as cores de destaque selecionadas também estão em aberto. Se você depende de tecnologia assistiva, relatar o que falha é uma das contribuições mais úteis.
