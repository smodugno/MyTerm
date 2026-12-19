---
title: O painel Files e o Commander de dois painéis
slug: files-and-commander
publish: 2026-12-21
summary: SFTP pela conexão do terminal, transferências verificadas antes de contarem como concluídas e um Commander de dois painéis com teclas do Total Commander.
source: f5ae291d08c0
---

Quando você abre uma aba SSH no MyTerm, o painel Files ao lado funciona pela mesma conexão: sem segundo login e sem uma segunda pergunta sobre a chave de host. Esta publicação mostra como isso funciona e o que "concluído" significa para uma transferência.

## Files na própria conexão da aba

A primeira versão chegou em 27 de novembro de 2026 e usava o socket de controle do OpenSSH do sistema ([6001002](https://github.com/smodugno/MyTerm/commit/6001002)). Em 28 de novembro passou a funcionar também com o motor SSH integrado, em que o SFTP abre como um novo canal na conexão da aba ([588d0bf](https://github.com/smodugno/MyTerm/commit/588d0bf)). Se esse canal falhar, só o Files avisa e oferece Reconnect. O terminal continua funcionando.

O Files agora também abre sozinho. Quando o shell de uma aba SSH está pronto, o MyTerm tenta o SFTP discretamente. Em um servidor Linux ou Unix, o painel abre na sua pasta pessoal. Em um switch, roteador ou firewall sem SFTP, ele continua fechado, sem erro. Se você abri-lo à mão nesse caso, ele diz "This device has no SFTP". View > "Open Files automatically" desliga esse comportamento.

O painel fica vinculado a um host e uma identidade explícitos. Ele nunca adivinha onde você está pelo texto do prompt.

## O que significa uma transferência concluída

Uma transferência só é dada como concluída depois de verificada ([b58a6f4](https://github.com/smodugno/MyTerm/commit/b58a6f4), [f7290fc](https://github.com/smodugno/MyTerm/commit/f7290fc)):

1. Os dados vão para um arquivo temporário novo, aleatório e oculto ao lado do destino. Um arquivo existente nunca é escrito diretamente.
2. Tamanho e data de modificação são conferidos. A verificação SHA-256 vem ligada por padrão: ela executa `sha256sum` ou `shasum` pela mesma conexão, com o caminho no stdin e nunca na linha de comando.
3. Só então o arquivo vai para o lugar. Um nome novo não pode sobrescrever um arquivo que apareceu nesse meio-tempo, e uma substituição mantém as permissões do arquivo antigo.

Se o destino já existe, um cartão mostra o host e o caminho completo, com tamanho e data dos dois lados. Ele oferece Skip, Rename, Newer only e Overwrite, com "apply to all" para o lote ([101c56d](https://github.com/smodugno/MyTerm/commit/101c56d)). Pastas são copiadas com tudo o que há dentro, links nunca são seguidos, e a varredura para em 100.000 itens ou 64 níveis e avisa ([170bbf8](https://github.com/smodugno/MyTerm/commit/170bbf8)).

## O Commander

Em 28 de novembro chegou Tools > "Open in Commander" ([f6e63d2](https://github.com/smodugno/MyTerm/commit/f6e63d2)). Ele abre uma aba com este computador à esquerda e o servidor à direita, pela conexão já existente da aba SSH. As teclas são as do Total Commander: Tab troca de painel, F5 copia, F6 move, F7 cria pasta, F8 exclui e F2 renomeia. Também dá para arrastar arquivos entre os painéis.

Cada cópia, movimentação e exclusão mostra um cartão com os dois lados, e em produção exige um segundo clique. Uma movimentação só remove cada original depois que a cópia correspondente foi verificada. Uma exclusão local vai para a Lixeira no macOS 15 ou mais recente, e no Linux quando o `gio` está instalado. Nos outros casos, o cartão avisa que a exclusão é definitiva. Files e Commander compartilham uma fila de transferências, e cada um pega o ambiente do próprio painel ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

## Limites

Em 28 de novembro de 2026, o SFTP no Windows exige o motor integrado, e ninguém conferiu o Commander visualmente no Windows nem no Linux ainda. Os recursos de transferência estão marcados como parciais (SFTP-001, SFTP-005 e XFER-002 em [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)).
