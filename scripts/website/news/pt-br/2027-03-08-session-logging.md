---
title: Log de sessão que falha de forma visível
slug: session-logging
publish: 2027-03-08
summary: Logs por painel em modo simples ou bruto, carimbos de hora, nomes seguros e rotação, a placa LOG na faixa e bloqueio opcional da entrada se a gravação falhar.
source: d3131f33174b
---

Um log de sessão só serve se você puder confiar que ele está completo. O pior log é aquele que parou em silêncio há uma hora. O log de sessão do MyTerm chegou em 28 de novembro de 2026 ([8084000](https://github.com/smodugno/MyTerm/commit/8084000) para o motor de log, [9d4ab3d](https://github.com/smodugno/MyTerm/commit/9d4ab3d) para o app), e foi construído em torno da ideia de não falhar em silêncio.

## Como ativar

Pane > "Start or stop logging" (também na paleta de comandos) registra um painel. Settings > Logging ativa para todo painel novo. Vem desligado por padrão. O log funciona para shells locais no macOS e no Linux, e para sessões SSH, Telnet e serial.

As configurações:

- **Pasta:** por padrão, a pasta `logs` dentro da pasta de dados do MyTerm.
- **Modelo de nome de arquivo:** `{folder}/{session}_{date}_{time}.log`, também com `{host}`, `{user}` e `{pid}`. Caracteres que o sistema não aceita viram `_`, nomes reservados do Windows são substituídos, caracteres não ASCII são mantidos, e nenhum modelo pode apontar para fora da pasta de logs ([f36583c](https://github.com/smodugno/MyTerm/commit/f36583c) endureceu essa regra para o Windows).
- **Plain ou Raw.** Plain é o texto como você o viu, sem sequências de escape e com retornos de carro e backspaces aplicados. Raw é cada byte.
- **Carimbos de hora** por linha em ISO 8601, no horário local ou em UTC.
- **Rotação** para um novo arquivo após 10 MB, 100 MB ou 1 GB, sempre no fim de uma linha, nunca no meio.

## O que é registrado e o que não é

Só o que o painel **recebe** é registrado. Não existe nenhum caminho para a entrada, então uma senha digitada em um prompt sem eco nunca chega ao log. Um teste verifica exatamente isso, com uma senha digitada em um prompt `stty -echo`. Os arquivos de log são criados privados (0600, pastas 0700) e nunca são gravados através de um link simbólico. O modo de demonstração nunca registra log.

## Falhar de forma visível

Durante o registro, a faixa de identidade mostra **LOG**. Se a gravação falhar porque o disco encheu, a permissão foi negada, a pasta foi removida ou o disco não dá conta, a faixa muda para **LOG FAILED** com Retry e Stop, e aparece um aviso que permanece até você dispensá-lo.

Para trabalho auditado existe "Lock input if logging fails". Com essa opção ligada, nada do que você digita ou cola chega à sessão até o log voltar a funcionar ou você pará-lo, então você não consegue continuar trabalhando em um host enquanto o log tem uma lacuna.

O terminal nunca espera pelo disco. A sessão entrega a saída a uma fila limitada de 8 MiB, e uma thread separada faz a gravação. Se o disco travar a ponto de a fila encher, isso também é relatado como falha. Um teste com alocador contador verifica que, depois de iniciado, o log não faz nenhuma alocação por bloco.

## O que ainda não está pronto

Em 28 de novembro de 2026, shells locais no Windows ainda não podem ser registrados; o comando avisa isso. O log não foi conferido em execução no Windows nem no Linux, um disco realmente cheio não foi testado (só um erro injetado), e ainda não há benchmark de desempenho com saída pesada. Obrigar o log nos painéis de produção existe no código, mas ainda não existe um arquivo de políticas para ativar isso. Status: TERM-014 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
