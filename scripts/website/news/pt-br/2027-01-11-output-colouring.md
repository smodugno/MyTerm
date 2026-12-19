---
title: Cores na saída: Standard, Rich e uma proteção de contraste
slug: output-colouring
publish: 2027-01-11
summary: O MyTerm colore erros, avisos e mudanças de estado na saída do terminal. Dois perfis, severidades de syslog de rede e cores que precisam ficar legíveis.
image: assets/crops/highlight-detail.png
image_alt: Log de terminal local com erros, avisos e mudanças de estado destacados.
image_full: assets/shots1120/terminal-highlight-dark.png
image_caption: Cores na saída de um terminal local. Dados de demonstração sintéticos.
source: fc376a57b5eb
---

Muito do que engenheiros de rede e de sistemas leem o dia inteiro é texto sem cor: syslog, comandos `show`, logs de serviços. O MyTerm pode colorir essa saída pelo significado. A primeira parte chegou em 28 de novembro de 2026 ([d0bad0f](https://github.com/smodugno/MyTerm/commit/d0bad0f), sobre o motor de regras em [5391e01](https://github.com/smodugno/MyTerm/commit/5391e01)), e os perfis vieram na mesma tarde.

## O que é colorido e o que não é

A opção fica em Settings > Terminal > Highlight output, ligada por padrão. Três regras evitam que ela atrapalhe:

- Só o texto que o servidor deixou na cor padrão é tocado. Se um programa colore a própria saída, as cores dele prevalecem.
- Nada é desenhado em programas de tela cheia (a tela alternativa), então `vim`, `htop` e `less` aparecem como sempre.
- É só uma decoração na tela. O texto copiado e os logs de sessão não mudam.

## Dois perfis

A primeira versão marcava demais. Em um corpus de 101 linhas de exemplo, ela desenhava cerca de 160 trechos coloridos a cada 100 linhas. Isso transforma tudo em alarme. Em 28 de novembro as regras foram divididas em perfis ([5662d75](https://github.com/smodugno/MyTerm/commit/5662d75), [27d72c6](https://github.com/smodugno/MyTerm/commit/27d72c6)):

- **Standard** (o padrão): erros, avisos, mudanças de estado para up ou established, e carimbos de hora discretos. 59 trechos a cada 100 linhas no mesmo corpus.
- **Rich** (Settings > Terminal > Rich colouring): acrescenta endereços IPv4 e IPv6, endereços MAC, nomes de interface como `Gi0/1`, `eth0` ou `ae1.100`, URLs e palavras genéricas de sucesso. 150 trechos a cada 100 linhas.

Palavras rotineiras deixaram de ser alarmes: `idle`, `notice`, `blocked`, `drop`, um `down` isolado e `0 errors` não são mais pintados de vermelho.

Para equipamentos de rede, as marcas de syslog da Cisco e da Arista no formato `%FACILITY-SEVERITY-MNEMONIC` são lidas pela severidade: 0 a 3 são erros, 4 é aviso, 5 a 7 ficam sem cor ([90ccea3](https://github.com/smodugno/MyTerm/commit/90ccea3)). O gatilho foi um `%LINK-3-UPDOWN` aparecendo sem cor na tela.

## A proteção de contraste

As cores não são fixas. Cada significado (erro, aviso, sucesso, endereço, interface, URL) corresponde a uma das cores ANSI do próprio esquema do terminal, então um esquema personalizado continua coerente. Antes de ser usada, uma cor precisa atingir contraste de 4,5:1 com o fundo. Se não atingir, as variantes normal e brilhante são trocadas, e se nenhuma passar, nada é desenhado. Texto discreto, como carimbos de hora, é derivado do primeiro plano e do fundo com 5:1 ou mais, em vez de usar a cor ANSI 8, que costuma ser escura demais. As cores resolvidas ficam em cache por paleta, então um quadro não calcula nada novo.

## O que ainda não está pronto

Em 28 de novembro de 2026: carregar no app o seu próprio arquivo de regras, uma opção por sessão ou por pasta, conjuntos de regras para Junos, FortiOS, PAN-OS e Check Point, e um benchmark de tempo de quadro. Todos são itens em aberto em TERM-015 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
