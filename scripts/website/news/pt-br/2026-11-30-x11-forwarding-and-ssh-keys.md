---
title: Encaminhamento X11, uma aba de chaves SSH e downloads que iniciam num sistema limpo
slug: x11-forwarding-and-ssh-keys
publish: 2026-11-30
kind: announcement
summary: X11 nos dois motores SSH, uma aba de chaves SSH que gera e instala chaves, uma prévia a cada merge e correções nos downloads para Windows e macOS.
source: a97b0713b782
---

Tudo isto chegou à main em 30 de novembro de 2026. As novidades são primeiras etapas, parciais. O encaminhamento X11, a aba de chaves SSH e as correções de SFTP entram no próximo build de prévia; as demais correções já estão no [build de prévia](/download) de 30 de novembro.

## Adicionado

### Encaminhamento X11

As configurações Advanced de uma sessão têm **X11 forwarding** e, abaixo, **Trusted X11** ([#50](https://github.com/smodugno/MyTerm/pull/50)).

- Por padrão, o modo é não confiável: programas X remotos ficam limitados pela extensão X SECURITY e nunca viram confiáveis em silêncio.
- Funciona nos dois motores SSH; o integrado confere um cookie aleatório em cada conexão X antes de chegar ao seu servidor X.
- O MyTerm encontra seu servidor X (XQuartz, Xorg, XWayland, WSLg, VcXsrv, X410). Sem ele, o painel diz por quê.
- Tornar confiável uma sessão PROD pede um segundo Save.

Verificado à mão do macOS com XQuartz para Ubuntu, e na CI com os dois motores contra OpenSSH real e Xvfb. [Detalhes](https://github.com/smodugno/MyTerm/blob/main/docs/user/X11_FORWARDING.md).

### Chaves SSH e hosts conhecidos

**Tools → SSH keys and known hosts** ([#51](https://github.com/smodugno/MyTerm/pull/51)):

- **Keys**: as chaves em `~/.ssh` com tipo, impressões digitais, a validade dos certificados e problemas, como um `.pub` que não bate com a chave privada. A chave privada nunca é mostrada nem copiada.
- **Generate**: novas chaves Ed25519, ECDSA ou RSA. Arquivos existentes nunca são sobrescritos.
- **Agent**: as chaves que seu ssh-agent ou Pageant guarda.
- **Known hosts**: filtrar e remover entradas. Confirma-se digitando o final da impressão digital; as outras linhas não mudam.
- **Deploy…** adiciona uma chave pública ao `authorized_keys` de um host por uma aba SSH aberta, sem novo login ([#52](https://github.com/smodugno/MyTerm/pull/52)). O cartão mostra antes a conta e a chave de host; o arquivo nunca é reescrito. Só abas do motor integrado.

### Builds e projeto

- Cada merge na main publica um build de prévia não assinado, só se os oito pacotes passam nas verificações ([#56](https://github.com/smodugno/MyTerm/pull/56)). O atualizador do app nunca oferece prévias.
- O nome MyTerm está reservado na Microsoft Store e o pacote da loja é gerado ([#44](https://github.com/smodugno/MyTerm/pull/44), [#45](https://github.com/smodugno/MyTerm/pull/45)). Ainda não foi enviado.
- Uma pesquisa com usuários somou 10 itens à lista de recursos ([#47](https://github.com/smodugno/MyTerm/pull/47)); a documentação foi atualizada ([#49](https://github.com/smodugno/MyTerm/pull/49)).

## Corrigido

- **Os downloads para Windows não iniciavam num Windows limpo** ("VCRUNTIME140.dll was not found"). O runtime C voltou a ser estático, e o build confere ([#48](https://github.com/smodugno/MyTerm/pull/48)). Verificado no Windows Server 2022 com `--self-check`.
- **O macOS dizia que os downloads estavam "danificados".** O app agora é assinado ad hoc por inteiro, então o macOS mostra o aviso habitual de que "não pode ser verificado" ([#54](https://github.com/smodugno/MyTerm/pull/54)).
- **Ditado e digitação sintética em abas RDP** chegavam como letras soltas aos consoles do Windows. Verificado ao vivo contra o Windows Server 2022 ([#46](https://github.com/smodugno/MyTerm/pull/46)).
- **SFTP em links lentos** não falha mais com "Timeout" no meio da transferência, e o Cancel funciona num link travado. Uploads com 50 ms emulados foram de 6,4 para 22,3 MiB/s ([#55](https://github.com/smodugno/MyTerm/pull/55)).
- O motor SSH integrado recusa canais abertos pelo servidor sem pedido do MyTerm ([#50](https://github.com/smodugno/MyTerm/pull/50)).
- A linha "..", as colunas alinhadas do painel Files e a quebra de texto da página inicial só chegaram a um download no build de prévia de 30 de novembro ([80e4ddb](https://github.com/smodugno/MyTerm/commit/80e4ddb), [ef9d779](https://github.com/smodugno/MyTerm/commit/ef9d779)).
- Um teste X11 instável na CI ([#59](https://github.com/smodugno/MyTerm/pull/59)).

**Em revisão:** links no terminal, um menu de aba, configurações de log, ZMODEM e senhas lembradas.

## Ainda não testado

Windows 10 e 11 de desktop (só o Windows Server) e os pacotes Linux à mão. SFTP num link WAN real ou a partir do Windows. X11 a partir de clientes Windows ou Linux. A aba de chaves SSH no Windows e na tela. Deploy contra dispositivos de rede. O aviso do macOS na tela. A certificação da Microsoft Store.

Experimentou? Conte o que funcionou numa [issue](https://github.com/smodugno/MyTerm/issues).
