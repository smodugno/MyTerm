---
title: Copiar e colar em abas RDP, e pacotes Linux para mais sistemas
slug: rdp-clipboard-and-linux-packages
publish: 2026-11-29
kind: announcement
summary: Texto e arquivos agora passam nos dois sentidos entre seu computador e uma aba RDP. Além de correções para os pacotes Linux e o tema High contrast.
source: 8ee8256d808e
---

Este trabalho está em revisão e em testes; ele chega à próxima versão de prévia quando as revisões terminarem. Primeiro o que é novo, depois o que foi corrigido.

## Novidades

### Copiar e colar texto em abas RDP

O texto agora passa nos dois sentidos entre seu computador e a sessão remota ([501154b](https://github.com/smodugno/MyTerm/commit/501154b)).

- Copie no seu Mac ou PC, clique na área de trabalho remota e cole. No macOS, **⌘C, ⌘X e ⌘V** também funcionam na sessão remota; são enviados como Ctrl+C/X/V, como faz o próprio cliente da Microsoft para Mac.
- Copie na sessão remota e cole no seu computador.
- Seu texto só vai quando o remoto pede, enquanto aquela aba tem o seu teclado; até 1 MB, nunca cortado.
- Um remoto que copia algo por conta própria não consegue substituir sua área de transferência: o texto só chega logo depois de você usar a aba. Caso contrário, **Copy remote text** aparece na faixa da aba.
- Em hosts de produção (PROD), seu texto só vai quando você cola, e colar várias linhas exige um segundo toque.

Testado manualmente com o Windows Server 2022.

### Copiar arquivos para e de abas RDP

Arquivos também funcionam, nos dois sentidos ([e3b3dd9](https://github.com/smodugno/MyTerm/commit/e3b3dd9), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

- **Do seu computador:** copie arquivos no Finder ou no Explorer e pressione ⌘V ou Ctrl+V numa pasta remota. Você também pode soltar arquivos na área de trabalho remota ou usar **Send files…**. Quando você sai da aba, os arquivos são retirados da área de transferência remota.
- **Do remoto:** copie arquivos lá, e cópias pequenas (até 256 MB e 200 arquivos) chegam à sua área de transferência, prontas para colar no Finder ou no Explorer. As maiores esperam por **Copy to clipboard** ou **Save remote files…**.
- Nada é sobrescrito: um arquivo que já existe recebe um nome novo, como "report (1).pdf". Nomes perigosos são pulados e listados. Os arquivos salvos são marcados como baixados, como faria um navegador.
- Não para hosts PROD. Pastas ainda não são copiadas.

Testado com o Windows Server 2022: dois arquivos em cada sentido chegaram byte a byte.

### RDP em aba a partir dos pacotes Linux

Os pacotes `.deb`, `.rpm` e AppImage agora incluem o auxiliar de RDP, então o RDP em aba funciona logo após a instalação ([65b0e65](https://github.com/smodugno/MyTerm/commit/65b0e65)). Num computador sem cliente RDP próprio (sem Remmina nem FreeRDP), as sessões RDP abrem numa aba do MyTerm em vez de mostrar um erro ([1a71b27](https://github.com/smodugno/MyTerm/commit/1a71b27)).

## Corrigido

- **Pacotes Linux em sistemas mais antigos.** O `.rpm` não instalava no Rocky Linux 9, porque o programa precisava de uma biblioteca C mais nova que a do RHEL 9, Debian 12 ou Ubuntu 22.04. Agora ele é compilado para esses sistemas e mais novos, e a compilação verifica isso ([388e297](https://github.com/smodugno/MyTerm/commit/388e297)). Testado no Rocky Linux 9.9: instala e abre.
- **O arquivo portátil para Linux numa área de trabalho Ubuntu recém-instalada.** O `.tar.gz` não abria porque uma instalação normal do Ubuntu não tem duas pequenas bibliotecas de teclado. Agora o arquivo e o AppImage as trazem junto ([e2d7a8a](https://github.com/smodugno/MyTerm/commit/e2d7a8a)).
- **Texto branco no tema High contrast.** O texto do terminal em branco puro era desenhado preto sobre preto, então os comandos e quase toda a saída sumiam. Encontrado no Linux; afetava todos os sistemas ([c1e37f6](https://github.com/smodugno/MyTerm/commit/c1e37f6)).
- **Duas correções da área de transferência encontradas nos testes:** um aviso "files on the remote clipboard" que ficava desatualizado, e o Save quebrando uma cópia para a área de transferência ainda em andamento ([0ee3695](https://github.com/smodugno/MyTerm/commit/0ee3695), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

## Ainda não testado

Copiar arquivos de uma sessão Windows e colar no Finder, copiar e colar com servidores xrdp e GNOME, salvar em pendrives com FAT ou exFAT, e cópias muito grandes.

Experimentou? Conte o que funcionou numa [issue](https://github.com/smodugno/MyTerm/issues).
