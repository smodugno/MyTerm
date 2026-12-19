---
title: Os primeiros usuários estão testando o MyTerm. Veja o que eles pediram
slug: first-user-feedback-and-plans
publish: 2026-12-02
kind: announcement
summary: Corrigido: RDP integrado por padrão, copiar ao selecionar e o ícone do Mac. Em andamento: troca de senha e rótulos próprios. E o plano após os testes do RC.
source: 2c99e403bcc2
---

Pessoas de fora do projeto já usam os builds de prévia e escrevem para nós no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). Seis threads chegaram em 1 e 2 de dezembro de 2026. Obrigado. Este é o estado em 3 de dezembro.

## O que os testadores pediram

| Pedido | Status |
|---|---|
| Abrir sessões RDP no Mac sem o app da Microsoft ([#89](https://github.com/smodugno/MyTerm/discussions/89)) | **Corrigido** no [#93](https://github.com/smodugno/MyTerm/pull/93) |
| Copiar ao selecionar, como no PuTTY ([#90](https://github.com/smodugno/MyTerm/discussions/90)) | **Corrigido** no [#95](https://github.com/smodugno/MyTerm/pull/95) |
| Ícone em branco no Dock no macOS mais recente ([#88](https://github.com/smodugno/MyTerm/discussions/88)) | **Corrigido** no [#96](https://github.com/smodugno/MyTerm/pull/96) |
| Trocar ou esquecer uma senha salva ([#87](https://github.com/smodugno/MyTerm/discussions/87)) | Em andamento |
| Rótulos de ambiente próprios ao lado de PROD ([#86](https://github.com/smodugno/MyTerm/discussions/86)) | Em andamento |
| Um plugin de Git ([#66](https://github.com/smodugno/MyTerm/discussions/66)) | Vem com o sistema de plugins, mais tarde |

Só escrevemos «corrigido» quando o pull request foi mesclado.

**RDP.** Um testador ouviu que precisava instalar o Windows App, embora o MyTerm tenha a própria aba RDP. Agora as sessões RDP abrem nessa aba por padrão. **Settings → Remote desktop → RDP client** alterna entre Built-in e System app, e cada sessão tem a própria opção **Open in**. Restam dois limites: uma sessão por túnel SSH ainda precisa do app do sistema, e o VNC continua abrindo no visualizador do sistema.

**Copiar ao selecionar** é uma configuração desativada por padrão, com colagem opcional em um botão do mouse; colar em PROD continua pedindo confirmação. O **ícone do Mac** agora usa o formato que as versões mais novas do macOS esperam; não vimos o ícone em branco no nosso macOS 26, então quem relatou vai confirmar a correção. As três correções entram no próximo build de prévia.

**Em andamento.** **Change password** e **Forget password** chegam ao editor de sessões e à janela Credentials. Rótulos próprios (DEV, QA, um cliente) ganham uma cor e uma marcação opcional «tipo produção». Enquanto não houver plugins, `git`, `lazygit` e `tig` funcionam em qualquer aba.

## O que o teste do release candidate encontrou

Testes manuais independentes do primeiro build de release candidate no macOS, Windows e Linux acharam problemas reais, e o RC1 não sai com eles:

- No macOS, salvar uma credencial podia travar o app. **Corrigido** no [#99](https://github.com/smodugno/MyTerm/pull/99).
- **Remember password** nem sempre funcionava. Em andamento.
- Um caminho de colagem em uma sessão PROD pulava a proteção de colagem. Em andamento.
- Os pacotes portáteis para Linux fechavam com erro ao iniciar. **Corrigido** no [#107](https://github.com/smodugno/MyTerm/pull/107).
- Uma aba RDP nem sempre se redesenhava depois de um redimensionamento. Em andamento.
- Os diálogos de PROD não podiam ser usados totalmente pelo teclado. **Corrigido** no [#104](https://github.com/smodugno/MyTerm/pull/104).

## Downloads assinados para Mac: em andamento

O MyTerm já tem conta Apple Developer e um certificado Developer ID. A assinatura e a notarização na CI foram mescladas ([#98](https://github.com/smodugno/MyTerm/pull/98)), mas nenhum build assinado foi verificado ainda. A partir do próximo build, os downloads para Mac serão assinados com Developer ID e notarizados pela Apple, então vão abrir sem o aviso de «danificado» ou de «desenvolvedor não identificado». Não vamos usar a Mac App Store: o sandbox dela bloqueia shells, ssh-agent, portas seriais e `~/.ssh`. No lugar dela, planejamos o Homebrew.

## O que vem a seguir e quando

Tudo isto está **planejado**. As datas são aproximadas e podem mudar.

| Quando (aprox.) | O quê |
|---|---|
| Dezembro de 2026 | **RC1**, depois das correções restantes acima. |
| Dezembro de 2026 ou janeiro de 2027 | **RC2**, para testar dentro do app os avisos de atualização assinados. As chaves de assinatura do dono já estão embutidas ([#94](https://github.com/smodugno/MyTerm/pull/94)), então o RC1 poderá saber que o RC2 existe. |
| 1º trimestre de 2027 | A Microsoft Store; Homebrew para macOS. |
| 2027 | O sistema de plugins (e o Git junto), uma tela para o cofre, VNC integrado. |

O [roadmap](/roadmap) traz o mesmo plano.

## Conte o que está faltando

Testou um build de prévia? Conte o que quebrou ou o que está faltando no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). Nas capturas de tela, apague nomes de host e endereços.
