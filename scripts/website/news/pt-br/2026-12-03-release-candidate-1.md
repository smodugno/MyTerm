---
title: Saiu o release candidate 1 do MyTerm 0.1.0
slug: release-candidate-1
publish: 2026-12-03
kind: announcement
summary: O primeiro release candidate, v0.1.0-rc.1: um app para Mac assinado e notarizado, pacotes para Windows e Linux e tudo o que chegou desde 1º de dezembro.
source: c9dbda3c0002
---

O [MyTerm v0.1.0-rc.1](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.1) foi publicado no GitHub em 3 de dezembro de 2026. Um release candidate é um build que lançaríamos como 0.1.0 se os testes não encontrarem nada grave. Ele ainda é um pre-release: ainda não existe versão estável.

## Downloads

| Sistema | Arquivos |
|---|---|
| macOS (Apple silicon) | `.dmg`, `.zip` ou `brew install --cask smodugno/tap/MyTerm@rc` |
| Windows (x64) | `.msi`, `.zip` portátil |
| Linux (x64) | `.deb`, `.rpm`, AppImage, `.tar.gz` |

O app para Mac é assinado com o nosso Developer ID e notarizado pela Apple ([notícia](/news/mac-signed-and-notarized)). Os arquivos para Windows e Linux ainda não têm assinatura de código, então o Windows SmartScreen avisa: clique em **Mais informações** e depois em **Executar assim mesmo**. Confira cada arquivo com o `SHA256SUMS`. O release também traz um pacote para a Microsoft Store (`.msix`) para o envio à Store; o MyTerm ainda não está na Store. Sessões salvas, configurações e entradas do chaveiro continuam valendo desde as prévias anteriores.

## Novidades desde as últimas publicações

- **Workspaces:** salve abas, divisões e títulos com um nome e abra tudo de novo como abas frias, que só conectam quando você pede. Opcional: restaurar a última sessão ao iniciar e abrir uma pasta inteira ou uma seleção de uma vez ([#70](https://github.com/smodugno/MyTerm/pull/70)).
- **RDP em uma aba:** integrado e ativo por padrão, então um Mac não precisa de nenhum app da Microsoft ([#93](https://github.com/smodugno/MyTerm/pull/93)); servidores sem NLA, como o xrdp, e o pipeline gráfico do GNOME ([#28](https://github.com/smodugno/MyTerm/pull/28)); copiar e colar texto e arquivos ([#74](https://github.com/smodugno/MyTerm/pull/74)).
- **Copiar ao selecionar** e colar com um botão do mouse, ambos desativados por padrão ([#95](https://github.com/smodugno/MyTerm/pull/95)).
- **Relatórios de falha** que ficam no seu computador, com um aviso na próxima inicialização. Nada é enviado para lugar nenhum ([#83](https://github.com/smodugno/MyTerm/pull/83)).
- **Avisos de atualização assinados:** as chaves de assinatura de atualizações estão embutidas e os metadados de atualização do RC1 são assinados, então o RC1 pode ser avisado do próximo release ([#94](https://github.com/smodugno/MyTerm/pull/94)).
- O ícone **Trail** no Dock, no Finder, no menu Iniciar e nos lançadores do Linux ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)).
- **Nos bastidores:** um modelo de ameaças para o app inteiro ([#92](https://github.com/smodugno/MyTerm/pull/92)) e fuzzing dos parsers do terminal e do ZMODEM em cada execução do CI, que encontrou um bug com nomes de arquivo ([#85](https://github.com/smodugno/MyTerm/pull/85), [#91](https://github.com/smodugno/MyTerm/pull/91)).

## Corrigido

- **Controle de fluxo SSH.** O motor integrado fechava um canal quando um servidor rápido ia mais depressa que uma aba ocupada. Agora o servidor espera ([#80](https://github.com/smodugno/MyTerm/pull/80)). A verificação de frases-senha não trava mais as outras abas ([#75](https://github.com/smodugno/MyTerm/pull/75)).
- **Arquivos salvos sobrevivem a uma falha no meio do salvamento**, e um arquivo de configuração danificado é guardado à parte em vez de ser perdido ([#73](https://github.com/smodugno/MyTerm/pull/73)).
- Salvar uma credencial podia travar a janela no macOS ([#99](https://github.com/smodugno/MyTerm/pull/99)).
- Os diálogos de PROD podem ser usados totalmente pelo teclado ([#104](https://github.com/smodugno/MyTerm/pull/104)).
- Os pacotes portáteis para Linux fechavam com erro ao iniciar ([#107](https://github.com/smodugno/MyTerm/pull/107)).
- Duas sessões RDP para o mesmo host em portas diferentes agora abrem abas separadas ([#100](https://github.com/smodugno/MyTerm/pull/100)).

## Problemas conhecidos no RC1

Rótulos de ambiente próprios, trocar ou esquecer uma senha salva e as correções da proteção de colagem em PROD, do redimensionamento no RDP, de arquivos grandes pela área de transferência do RDP e de nomes de usuário RDP com espaços chegaram depois do RC1. Eles estão nos builds de prévia mais recentes e vão estar no RC2. A [próxima publicação](/news/since-rc1-labels-and-password-changes) traz os detalhes.

## Ainda não testado

- Os arquivos do RC1 no Windows e no Linux, à mão: por enquanto o CI os instala e inicia; a rodada de testes manuais foi feita no build anterior ao RC1.
- O comando `brew install` em um Mac recém-instalado.
- Um aviso de atualização do RC1 para um release mais novo: isso precisa do RC2.

Encontrou um problema? Conte para nós no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
