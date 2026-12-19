---
title: MyTerm vai para a Microsoft Store, e o RC5 encontra o Windows 11
slug: store-submission-and-windows-11
publish: 2026-12-04
kind: announcement
summary: O MyTerm 0.1.0-rc.5 foi enviado à Microsoft Store e aguarda a análise. Também testamos o RC5 à mão no Windows 11: o que funciona e o que vamos corrigir.
source: debced16e6dc
---

Em 4 de dezembro de 2026 enviamos o [MyTerm 0.1.0-rc.5](/news/release-candidate-5) para a Microsoft Store. A análise da Microsoft (certificação) costuma levar de um a três dias úteis; avisaremos quando a página na loja estiver no ar. Até lá, use o `.msi` ou o `.zip` portátil da [página de download](/download).

## Por que uma versão na Store

- **Sem aviso do SmartScreen.** Nossos arquivos para Windows ainda não são assinados, e o Windows avisa sobre o `.msi`; a Microsoft assina os pacotes da Store na entrega.
- **Atualizações pelo Windows.** O Windows instala e atualiza o MyTerm como qualquer app da Store, e a verificação de atualizações do próprio MyTerm fica desligada. Como todo build do MyTerm, ela é gratuita e não exige conta.
- **O mesmo app.** Compilado pelo mesmo CI, a partir do mesmo commit da release no GitHub.

As capturas da página vêm do build real para Windows, com hosts inventados e endereços de documentação:

![A página Hosts no Windows](/assets/news/store-windows/hosts.png)
![Dois painéis do PowerShell lado a lado](/assets/news/store-windows/split.png)
![A paleta de comandos](/assets/news/store-windows/palette.png)
![O tema Light](/assets/news/store-windows/light.png)

## RC5 no Windows 11, testado à mão

O RC5 passou por duas rodadas de testes manuais na nossa nova máquina com Windows 11 Enterprise 24H2.

### O que funciona

- **Instalação.** O `.msi` baixado no Edge confere com o `SHA256SUMS`. O Edge e o SmartScreen avisam que o arquivo "isn't commonly downloaded" (é pouco baixado) e o editor é desconhecido, o esperado sem assinatura; o Smart App Control não o bloqueou. **About** mostra 0.1.0-rc.5.
- **Shells locais.** PowerShell e cmd em abas, cores, busca no histórico de rolagem, Ctrl+Shift+C / Ctrl+Shift+V. Colar com o botão direito funciona se ligado (**Settings › Terminal › Paste with the mouse**; desligado por padrão).
- **Abas e painéis.** Renomear, duplicar, reordenar, dividir, **Close other tabs**, Ctrl+Shift+T e a paleta de comandos com Ctrl+Shift+P.
- **SSH, SFTP e túneis.** Login por chave, verificação da chave de host na primeira conexão (sem perguntas depois), download, upload com as opções de "o arquivo já existe", encaminhamento de porta local e proxy SOCKS.
- **Área de transferência pela Área de Trabalho Remota.** Texto em cirílico vai e volta intacto entre Mac e Windows.
- **Temas.** Dark, Light e High contrast; maximizar, restaurar e os layouts de ajuste do Windows 11 (Win+Z).
- **Exportação.** Saída do terminal salva como texto e como HTML.
- **Memória.** O próprio MyTerm usou cerca de 15 MB sem abas e 149 MB com 30 abas do PowerShell, com 0% de CPU em repouso; o diálogo de saída contou as 30 sessões.
- **Desinstalação.** **Settings › Apps** remove o programa e mantém suas sessões salvas.

O cliente RDP embutido também entrou no Windows 11 com autenticação no nível da rede (NLA) pela primeira vez.

### O que encontramos e vamos corrigir no RC6

- **Cartão de login do RDP:** Tab não ia do campo de usuário ao de senha; se o servidor exige NLA e nenhuma senha foi digitada, os campos sumiam; uma credencial salva podia se chamar "RDP RDP …". Corrigido ([#138](https://github.com/smodugno/MyTerm/pull/138)).
- **SSH:** se o arquivo de chave de uma sessão não existe, o MyTerm pede uma senha em silêncio, em vez de avisar que o arquivo falta.
- **Painel de arquivos:** ao renomear um arquivo, Ctrl+A não seleciona o nome antigo, então o novo é acrescentado a ele.
- **Barra de título:** no Windows ela segue o modo claro ou escuro do Windows, não o tema do MyTerm.

### Ainda não testado

- Atualizar de dentro do app no Windows e a primeira execução com um perfil vazio: em andamento.
- Escala de exibição de 125% e 150%: não dá para mudá-la via RDP.
- O Narrador além do básico, e 60 abas (a máquina de testes tem 4 GB de memória).
- Encaminhamento X11 e RDP para outro computador a partir do Windows.

Encontrou algo? Conte para nós no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
