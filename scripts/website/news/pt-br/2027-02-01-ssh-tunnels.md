---
title: Túneis SSH que limpam a própria bagunça
slug: ssh-tunnels
publish: 2027-02-01
summary: Encaminhamentos locais, remotos e SOCKS salvos com estado ao vivo, loopback por padrão, sem host de transporte pré-selecionado e sem processos ssh órfãos.
source: aee7f01e4189
---

Túneis são aquele recurso que você configura uma vez e esquece, até que uma porta aparece ocupada de repente ou um `ssh -N` antigo continua rodando desde a semana passada. O gerenciador de túneis do MyTerm chegou em 27 de novembro de 2026, primeiro como motor ([387de43](https://github.com/smodugno/MyTerm/commit/387de43)) e depois como aba ([d2030d9](https://github.com/smodugno/MyTerm/commit/d2030d9)).

## O que você pode configurar

Abra a aba Tunnels pela barra de comandos ou pela paleta de comandos. Um túnel é um encaminhamento salvo, local (`-L`), remoto (`-R`) ou SOCKS dinâmico (`-D`), através de um servidor SSH. Você escolhe o servidor buscando entre as sessões salvas, que mostram o ambiente de cada uma, ou digitando `user@host`. Nada vem pré-selecionado, então um túnel nunca passa discretamente por um host de produção ([737b696](https://github.com/smodugno/MyTerm/commit/737b696)). Os túneis podem ser organizados em grupos.

Cada túnel mostra o estado ao vivo: ativo, reconectando ou com falha e o motivo. Destinos web ganham um botão "Open in browser". Os túneis continuam rodando quando você fecha a aba, porque o executor não pertence à aba.

## Padrões que protegem você

- **Loopback por padrão.** Vincular um listener à LAN exige consentimento explícito e é apontado como risco.
- **Conflitos são encontrados antes de iniciar.** Endereços de escuta duplicados são sinalizados, e uma porta local ocupada falha na hora com uma mensagem simples como "port 8080 on 127.0.0.1 is already in use".
- **O início automático nunca usa um host de transporte PROD.**
- **Nenhum segredo no arquivo.** O `tunnels.toml` não guarda senhas e é gravado de forma atômica, com uma cópia de segurança.

## Como ele roda

O motor executa o `ssh -N` do seu sistema com argumentos estruturados (nunca uma string de shell), com `ExitOnForwardFailure`, `BatchMode` e keepalives. Se a conexão cair, ele reconecta com espera crescente limitada a no máximo 60 segundos. Parar um túnel para o ssh junto com todo o grupo de processos. Cada túnel também tem um socket de controle privado, então, se o próprio MyTerm travar, os processos ssh que sobrarem ainda podem ser encontrados e encerrados por ele.

A aba foi conferida em uma VM de laboratório em 27 de novembro: o encaminhamento subiu, o banner SSH remoto foi lido através dele e, depois de Stop, nenhum processo ssh ficou para trás.

## Correções vindas de um servidor real

Um teste de laboratório contra um servidor real revelou três arestas, corrigidas em 28 de novembro ([f567c48](https://github.com/smodugno/MyTerm/commit/f567c48)). Digitar `user@host` como host de transporte agora funciona sem um clique extra. Os rótulos dos tipos de túnel não estouram mais o formulário. E o erro para uma chave de host não confiável agora diz o que fazer.

## Limites

Em 28 de novembro de 2026, os túneis fazem login só com chaves ou com o agente. Um túnel que precise de senha ainda não é suportado. No Windows, o executor funciona sem o socket de controle, e esse caminho não foi verificado em uma máquina real. As sessões RDP e VNC já podem usar este motor na opção "via SSH", assunto de uma publicação futura. O projeto está registrado no [ADR-0005](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0005-tunnels-openssh-runner.md), e o status é TUN-001 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
