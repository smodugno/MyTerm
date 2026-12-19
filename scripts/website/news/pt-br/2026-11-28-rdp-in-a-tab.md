---
title: RDP em uma aba: o primeiro build experimental
slug: rdp-in-a-tab
publish: 2026-11-28
kind: announcement
summary: O MyTerm agora mostra uma área de trabalho Windows na própria aba, ao lado das sessões SSH. Experimental e desligado por padrão: como funciona e o que falta.
source: e29a2f39fafd
---

Até agora, uma sessão RDP abria o cliente do sistema (Windows App no macOS, `mstsc` no Windows, FreeRDP ou Remmina no Linux). Esse continua sendo o padrão. A novidade é um segundo caminho: a área de trabalho remota abre **dentro de uma aba do MyTerm**, com a faixa de identidade e as regras de teclado de um painel SSH.

É experimental. Ative-o em **Settings → Remote desktop → "Open RDP sessions in a tab"** ou, por sessão, com **"Open in: MyTerm tab"** no editor de sessões.

## Como funciona

O protocolo RDP é tratado pelo [IronRDP](https://github.com/Devolutions/IronRDP), uma implementação de código aberto em Rust, rodando em um **processo auxiliar separado para cada aba** ([9c6d93e](https://github.com/smodugno/MyTerm/commit/9c6d93e), [13243c1](https://github.com/smodugno/MyTerm/commit/13243c1)). Um servidor que derrube o processo auxiliar custa só aquela aba. O app trata tudo o que o processo auxiliar informa como não confiável, e ele encerra junto com o MyTerm.

Só as partes que mudaram são redesenhadas, nada é desenhado com a aba oculta, e a área de trabalho acompanha o tamanho da janela quando o servidor permite. Clique nela para lhe dar o teclado; ⌘; (macOS) ou Ctrl+Shift+Space o devolve. **Ctrl+Alt+Del** e **Disconnect** ficam na faixa.

## Primeiro o certificado, depois a senha

É a parte mais importante.

- O próprio MyTerm verifica o certificado do servidor, com o mesmo verificador do cliente FTPS. Na primeira conexão você vê o certificado, a impressão digital SHA-256 e por que ele não é confiável, e **nada foi enviado ainda**. Você confia nele para aquele host e porta, e ele fica fixado. Se o certificado mudar depois, a conexão é bloqueada, mesmo com o novo assinado por uma autoridade confiável.
- **A senha só é lida depois que o certificado é aceito**, uma vez por conexão e apenas dentro do Network Level Authentication (NLA).
- O NLA é obrigatório por padrão. Uma sessão pode permitir explicitamente TLS sem NLA, e aí **nenhuma senha é enviada**: você entra pela tela de logon do Windows. O antigo "Standard RDP Security" nunca é oferecido.
- **"Remember this password in the keychain"** vem desligado. Marcada a opção, a senha só é guardada após um login NLA bem-sucedido, como credencial nomeada só daquele host. Se o servidor recusar uma senha salva, o MyTerm pergunta de novo e nunca tenta sozinho, então uma senha antiga não bloqueia a conta.
- Produção exige um segundo clique em Connect.

Duas rodadas de correções de segurança vieram antes ([a958f58](https://github.com/smodugno/MyTerm/commit/a958f58), [7794d4e](https://github.com/smodugno/MyTerm/commit/7794d4e)): bytes em texto puro antes da criptografia são recusados, e uma senha só chega à conexão que a pediu.

## O que foi testado

- No CI a cada mudança: contra um servidor **xrdp** real no Linux e servidores falsos que tentam rebaixar a segurança.
- À mão em 28 de novembro de 2026: do macOS para uma máquina **Windows Server 2022** via NLA. Cartão do certificado, área de trabalho, mouse, teclado, redimensionamento, Ctrl+Alt+Del e Disconnect funcionaram. Apareceram dois bugs de teclado, em correção: texto digitado sem tecla física (ditado, algumas ferramentas de digitação automática) chegava como letra errada, e uma tecla de uma sequência rápida se perdia.
- Ainda não testado: a aba em áreas de trabalho Windows e Linux, e o custo por quadro em uma área de trabalho movimentada.

## O que ainda falta

Área de transferência, compartilhamento de unidades e impressoras, áudio, vários monitores, RD Gateway, reconexão automática e RDP por túnel SSH na aba (uma sessão tunelada abre no cliente do sistema por enquanto). Os pacotes `.deb`, `.rpm`, AppImage e `.msi` recebem o processo auxiliar em seguida; até lá, usam o cliente do sistema.

Testou? Conte o resultado em uma [issue](https://github.com/smodugno/MyTerm/issues).
