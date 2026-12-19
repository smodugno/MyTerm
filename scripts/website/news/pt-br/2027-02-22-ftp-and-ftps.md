---
title: Um cliente FTP e FTPS que nunca rebaixa a segurança
slug: ftp-and-ftps
publish: 2027-02-22
summary: O motor FTP/FTPS próprio do MyTerm: TLS obrigatório salvo pedido de FTP simples, sem injeção de comandos por nomes de arquivo e níveis de verificação honestos.
source: c8ddc840591a
---

O FTP é antigo, mas muitos appliances, painéis de hospedagem e pontos de entrega de arquivos ainda falam esse protocolo. Em 28 de novembro de 2026 o MyTerm ganhou seu próprio cliente FTP e FTPS, escrito sobre tokio e rustls em vez de uma biblioteca FTP existente. Os motivos estão no [ADR-0007](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0007-ftp-own-client.md).

Primeiro, o status. **Em 28 de novembro de 2026, isto é um motor, não um recurso em que você possa clicar.** Ele fica atrás do mesmo motor de transferência do SFTP, mas ainda não existe uma sessão FTP no app.

## O núcleo do protocolo

O núcleo chegou em [d51e6f4](https://github.com/smodugno/MyTerm/commit/d51e6f4), com 33 testes unitários e 16 testes contra um servidor FTP/FTPS simulado em processo.

- **FTPS explícito, sem rebaixamento.** AUTH TLS, depois PBSZ 0 e PROT P, são obrigatórios. Se o servidor recusar TLS, a conexão fecha antes de a senha ser enviada. O FTP simples existe só como um modo "unencrypted" explícito.
- **Certificados verificados pelo sistema.** Um certificado autoassinado aparece com assunto, nomes, validade e SHA-256, para que você possa confiar nele para aquele host e porta. Um certificado alterado bloqueia a conexão. As conexões de dados reutilizam a sessão TLS da conexão de controle e precisam apresentar o mesmo certificado.
- **Sem injeção por nomes.** Um nome de arquivo com quebra de linha é recusado em vez de virar um segundo comando, e o LIST nunca recebe um caminho como argumento.
- **Sem confiar no endereço do servidor.** O EPSV vem primeiro. Em uma resposta PASV, o endereço é ignorado em favor do servidor ao qual você de fato se conectou.
- As senhas nunca aparecem em erros nem em logs, e nomes de arquivo que não são UTF-8 são preservados byte a byte.

## Verificação honesta

O back end FTP ([0f61028](https://github.com/smodugno/MyTerm/commit/0f61028)) usa os mesmos arquivos temporários, perguntas de conflito e cópia de pastas do SFTP. O FTP pode prometer menos que o SFTP, e o motor diz isso em vez de fingir:

- um envio é "checked by name", porque o FTP não tem handles de arquivo abertos para conferir;
- ele só é "SHA-256 verified" em servidores que oferecem `HASH SHA-256` ou `XSHA256`, nunca MD5 ou CRC; caso contrário, é "size verified";
- em um servidor que não consegue renomear arquivos, um envio para antes de gravar qualquer coisa e pergunta antes de gravar o arquivo no próprio lugar. Ele nunca faz isso sozinho.

## Servidores públicos

No mesmo dia, uma sonda só de leitura fez login anônimo, listagem, SIZE, MDTM e um pequeno download em espelhos públicos ([925704f](https://github.com/smodugno/MyTerm/commit/925704f); resultados em [FTP_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/FTP_INTEROP_2026-11-28.md)). O FTPS explícito funcionou de ponta a ponta em um servidor, com TLS 1.3 nas duas conexões. O FTP simples funcionou em quatro servidores, com listagens MLSD e no estilo antigo de LIST. Servidores sem TLS foram abandonados antes da senha. Um servidor envia falha de handshake para qualquer cliente; a mensagem de erro agora diz que o servidor encerrou o handshake e que nenhuma senha foi enviada.

Um ponto levantado nessa execução virou correção ([3d75aac](https://github.com/smodugno/MyTerm/commit/3d75aac)). Um primeiro endereço morto, como um IPv6 que descarta pacotes em silêncio, custava o tempo limite inteiro de 15 segundos. As tentativas de conexão agora começam com 250 ms de intervalo, no estilo da RFC 8305, e a primeira que conectar vence.

## O que ainda não está pronto

Ainda em aberto: a sessão FTP no app, envios testados em servidores reais (os espelhos públicos são só de leitura, então contêineres de teste estão planejados) e verificações no Windows e no Linux. Status: PROTO-006 no [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
