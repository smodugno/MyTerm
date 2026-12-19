---
title: Primeira execução em um Windows Server limpo e os dois bugs encontrados
slug: first-run-on-clean-windows
publish: 2027-03-22
summary: O primeiro build do MyTerm em um Windows Server 2022 novo não abriu. Por que o CI não via, como foi corrigido e o que foi conferido no Windows desde então.
source: bfd76180a56d
---

O MyTerm é compilado para Windows a cada execução do CI. Mas compilar não é o mesmo que rodar em uma máquina que ninguém preparou para desenvolvimento. Em 28 de novembro de 2026, uma prévia não assinada do CI foi copiada para uma máquina virtual Windows Server 2022 limpa no laboratório. Ela encontrou dois bugs de cara.

## Bug 1: "VCRUNTIME140.dll was not found"

O app simplesmente não iniciava. O executável estava vinculado ao runtime C da Microsoft como uma DLL separada, e um Windows Server limpo não tem esse pacote redistribuível instalado.

Por que o CI não pegou? O CI já fazia uma verificação de inicialização, `MyTerm --version`, no Windows. Mas os runners Windows do GitHub vêm com o redistribuível do Visual C++ pré-instalado, então a verificação passava em uma máquina que nunca iria mostrar o problema.

## Bug 2: uma janela de console

O segundo bug era cosmético, mas incômodo. Uma janela de console preta abria ao lado do app, porque o executável era compilado como programa de console.

## A correção

Os dois foram corrigidos no mesmo dia em [ae3070e](https://github.com/smodugno/MyTerm/commit/ae3070e):

- O runtime C agora é vinculado estaticamente no Windows, configurado em `.cargo/config.toml`. Os jobs de CI e de release passam a mesma flag explicitamente, porque definir `RUSTFLAGS` em um job substitui as flags do arquivo de configuração.
- Builds no estilo release usam o subsistema GUI do Windows, então nenhum console abre.
- O job de CI de desktop agora **falha se o `MyTerm.exe` ainda importar `VCRUNTIME140.dll`**. É uma verificação que não depende do que por acaso esteja instalado no runner.

A prévia quebrada continua no GitHub Releases, identificada como quebrada em um Windows limpo. A corrigida é a [preview-ae3070e](https://github.com/smodugno/MyTerm/releases/tag/preview-ae3070e), que diz claramente que é um build de teste não assinado e não um release.

## O que foi conferido depois

A prévia corrigida foi executada na mesma VM ([f8e6b01](https://github.com/smodugno/MyTerm/commit/f8e6b01) registra o resultado). O Windows SmartScreen alertou sobre um editor desconhecido, o que é esperado para um build não assinado. O MyTerm abriu na página Hosts de primeira execução. Uma aba local de PowerShell funcionou via ConPTY, com prompt e entrada funcionando.

Isso é tudo o que foi verificado naquela máquina. Em 28 de novembro de 2026, SSH e RDP no build para Windows, o instalador MSI e uma máquina Linux limpa **não** foram conferidos à mão. Eles estão listados como pendentes em APP-102 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).

## Convenções do Windows que já existem

Parte do trabalho para Windows chegou antes, em 27 de novembro ([c850b28](https://github.com/smodugno/MyTerm/commit/c850b28)). Os atalhos do app usam Ctrl+Shift para que o Ctrl+letra simples fique com o shell, Alt+1 a 9 troca de aba, e Shift+Insert e Ctrl+Insert colam e copiam. O shell local é o PowerShell, e o OpenSSH do sistema vem do System32. Um teste interpreta todos os atalhos, depois que um atalho mal definido já derrubou o app na inicialização. O seletor de shell local também lista PowerShell 7 e 5, cmd, Git Bash, MSYS2, Cygwin e distribuições WSL ([5c7f4b9](https://github.com/smodugno/MyTerm/commit/5c7f4b9)). No Windows, novas sessões SSH usam por padrão o motor integrado, porque o OpenSSH que vem com o sistema não consegue compartilhar uma conexão entre painéis.

A lição é simples: uma verificação de inicialização no CI prova que o binário roda em um runner de CI, e nada mais. A verificação de verdade é uma máquina limpa.
