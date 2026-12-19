---
title: Instale o MyTerm no Windows com o Scoop
slug: windows-scoop-install
publish: 2026-12-04
kind: announcement
summary: O MyTerm tem seu próprio bucket do Scoop: dois comandos instalam o release candidate no Windows, o download é conferido e seus dados são mantidos.
source: e53cd93dee50
---

Desde 4 de dezembro de 2026 o MyTerm tem seu próprio bucket do [Scoop](https://scoop.sh/), [smodugno/scoop-bucket](https://github.com/smodugno/scoop-bucket). Se você já usa o Scoop no Windows, dois comandos no PowerShell instalam o release candidate atual:

```
scoop bucket add MyTerm https://github.com/smodugno/scoop-bucket
scoop install MyTerm/MyTerm-rc
```

## Adicionado

- **O pacote `MyTerm-rc`.** É o `.zip` portátil do [GitHub Releases](https://github.com/smodugno/MyTerm/releases), descompactado pelo Scoop, com um atalho no menu Iniciar. Não precisa de direitos de administrador. Os release candidates ainda não têm assinatura de código.
- **Download conferido.** O Scoop compara o arquivo com o SHA-256 publicado junto com o release e o recusa se forem diferentes.
- **Dados que sobrevivem às atualizações.** Configurações, sessões, logs e hosts SSH confiáveis ficam na pasta persist do Scoop, `~\scoop\persist\MyTerm-rc\data`, e por isso continuam lá depois de atualizar ou reinstalar. `scoop uninstall --purge MyTerm-rc` remove esses dados também. As senhas salvas ficam, como sempre, no Gerenciador de Credenciais do Windows.
- **Releases novos sem esforço.** O bucket consulta o GitHub Releases a cada quatro horas e passa a oferecer cada novo release candidate sem ninguém precisar mexer.
- **O MyTerm sabe que veio do Scoop.** A partir do próximo release candidate, uma cópia instalada assim não substitui mais os próprios arquivos quando a verificação de atualizações encontra uma versão nova. A página Updates mostra o comando no lugar: `scoop update MyTerm-rc`. Assim a versão que o Scoop tem registrada continua correta. Até lá, no 0.1.0-rc.5, atualize com esse comando, e não por dentro do aplicativo.

Os detalhes estão na [página de download para Windows](/download-windows) e em [Onde o MyTerm guarda seus dados](https://github.com/smodugno/MyTerm/blob/main/docs/user/DATA_LOCATIONS.md) (em inglês).

## Corrigido

Nada neste post.

## Não testado

- A instalação passa num runner `windows-latest` do GitHub Actions, nas [verificações](https://github.com/smodugno/scoop-bucket/actions) do próprio bucket. Ninguém ainda a experimentou à mão num desktop com Windows 10 ou 11.
- A forma como o MyTerm reconhece uma instalação do Scoop é coberta por testes automáticos da estrutura de pastas, mas ainda não por uma execução dentro de uma instalação real do Scoop.

Se você experimentar, conte como foi no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
