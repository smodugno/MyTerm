---
title: As credenciais ficam no chaveiro do sistema e em nenhum outro lugar
slug: credentials-and-keychain
publish: 2027-01-25
summary: Credenciais nomeadas só no Keychain, no Gerenciador de Credenciais ou no Secret Service, regras rígidas para enviar senhas salvas e CLIs de cofres.
source: ee3c5684a803
---

Um terminal que salva senhas precisa responder a duas perguntas: onde elas ficam e quando podem sair. As respostas do MyTerm chegaram em 27 de novembro de 2026.

## Onde: o armazenamento de segredos do sistema, sem alternativa

O crate do cofre ([033d0b0](https://github.com/smodugno/MyTerm/commit/033d0b0)) guarda segredos no Keychain do macOS (como itens que não sincronizam), no Gerenciador de Credenciais do Windows ou no Secret Service do Linux. Não há alternativa em arquivo em nenhum sistema. Se nenhum serviço de segredos estiver rodando em uma área de trabalho Linux, o MyTerm diz que o armazenamento não está disponível e não guarda nada, em vez de gravar um arquivo. Na memória, um segredo é zerado quando descartado e ocultado na saída de depuração. A decisão está registrada no [ADR-0003](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0003-vault-keychain.md).

Uma credencial tem um nome, um login e um **escopo de hosts**: os hosts em que ela pode ser usada. O escopo fica dentro do próprio registro no chaveiro; o arquivo de configurações em texto guarda só um índice de nomes. A aba Credentials adiciona, altera e exclui credenciais e conta quantas sessões usam cada uma. Os segredos são digitados em campos mascarados, que são limpos logo após o uso e nunca mais exibidos ([7285d3c](https://github.com/smodugno/MyTerm/commit/7285d3c)). No editor de sessões, "Sign in with" escolhe chaves SSH e agente ou uma credencial nomeada.

## Quando: senhas salvas no login

Em abas que usam o motor SSH integrado, uma senha salva só é enviada por você se todas estas condições valerem ([c767083](https://github.com/smodugno/MyTerm/commit/c767083)):

- é o pedido de senha do próprio host de destino, nunca o de um jump host e nunca uma pergunta keyboard-interactive;
- host, porta e usuário correspondem ao escopo da credencial;
- a chave de host já é conhecida, então a primeira conexão a uma chave nova nunca recebe uma senha salva;
- ela ainda não foi enviada nesta conexão.

Se o servidor a recusar, a credencial é marcada como recusada e nunca mais é enviada. Você recebe o cartão de senha normal com um aviso de que a senha salva daquela credencial foi recusada. Credenciais marcadas com "Confirm before use" perguntam antes, dentro do painel.

## Gerenciadores de senhas

Uma credencial também pode apontar para o 1Password (uma referência `op://`), o Bitwarden (um id de item, com uma sessão `bw unlock` já existente) ou o KeePassXC (um arquivo `.kdbx` e uma entrada). O MyTerm nunca pede a senha mestra de um gerenciador de senhas. A senha do banco do KeePassXC vai apenas para o `keepassxc-cli`, pela entrada padrão ([b6ad532](https://github.com/smodugno/MyTerm/commit/b6ad532)).

A CLI do fornecedor é tratada como algo que poderia ser trocado sem você perceber ([b823ba1](https://github.com/smodugno/MyTerm/commit/b823ba1)). O arquivo e as pastas dela precisam pertencer a você ou ao root e não podem ser graváveis por outros. A identidade dela é fixada e mostrada a você uma vez para confirmação, e qualquer mudança bloqueia a próxima execução. Ela roda com um ambiente mínimo, fora da thread da interface, com tempo limite. Os segredos só são buscados quando necessários, nunca ficam em cache, e uma falha nunca recorre a outro segredo. O botão Test diz apenas "OK, a secret was received".

## Status honesto

Em 28 de novembro de 2026: credenciais de gerenciadores de senhas ainda não são usadas no login, e o app avisa isso. Elas não foram testadas com as CLIs reais e estão desligadas no Windows. Os armazenamentos de segredos do Windows e do Linux são compilados no CI, mas ainda não foram conferidos em uma área de trabalho real. Veja VAULT-001, VAULT-101 e VAULT-102 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
