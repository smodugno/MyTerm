---
title: MyTerm 0.1.0-rc.5: atalhos com Shift no Windows e no Linux, comandos inteiros nos logs de sessão e uma verificação de atualizações que encontra o próximo RC
slug: release-candidate-5
publish: 2026-12-04
kind: announcement
summary: O RC5 corrige atalhos com Shift no Windows e no Linux, comandos longos em logs de texto e a busca de atualizações. RC1 a RC4 não veem o RC5: baixe uma vez.
source: 45a379546f85
---

O [MyTerm v0.1.0-rc.5](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5) foi publicado no GitHub em 4 de dezembro de 2026. Ele corrige o que os testes do [RC4](/news/release-candidate-4) no Linux encontraram: atalhos de teclado, logs de sessão em texto e a verificação de atualizações. Continua sendo uma versão prévia; ainda não há versão estável.

## Está no RC1 a RC4? Pegue o RC5 uma vez à mão

Com as configurações padrão, RC1 a RC4 não ficam sabendo que o RC5 existe: todas as versões do MyTerm até agora são prévias, e essas versões só as procuram com **Include preview builds** ligado, e por padrão ele estava desligado. Baixe o RC5 uma vez na [página de download](/download), ou abra **Help › Updates…**, ligue **Include preview builds** e clique em **Check now**. A partir do RC5, versões candidatas encontram sozinhas as mais novas.

## Download e verificação

Na [página da versão](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5): `.dmg` e `.zip` para Macs com Apple silicon, `.msi` e `.zip` portátil para Windows x64, `.deb`, `.rpm`, AppImage e `.tar.gz` para Linux x64. O app para Mac é assinado e notarizado pela Apple; os arquivos para Windows e Linux ainda não têm assinatura de código, por isso o Windows SmartScreen avisa. Confira cada arquivo com o `SHA256SUMS` ([como](/articles/is-MyTerm-safe-to-install)). No Mac, `brew install --cask smodugno/tap/MyTerm@rc` também instala o RC5.

## Corrigido

### Atalhos com Shift no Windows e no Linux

**Ctrl+Shift+,** digitava `<` no shell em vez de abrir as configurações, e **Alt+Shift+=** e **Alt+Shift+-** não dividiam o painel. O Windows e o Linux informam Shift com uma tecla de pontuação como o caractere já transformado, sem Shift, então esses atalhos nunca batiam. Agora eles batem também com essa forma, e o shell não recebe mais o caractere. O macOS não muda ([#133](https://github.com/smodugno/MyTerm/pull/133)).

### Comandos longos nos logs de sessão em texto

Um comando mais largo que o painel era gravado embaralhado, com o final escrito por cima do prompt: o log não conhecia a largura do painel. Agora o log acompanha a largura a cada redimensionamento e reproduz a edição da linha como a tela mostra: um comando quebrado em várias linhas da tela é uma só linha no log. Testado com sessões gravadas de bash e zsh ([#135](https://github.com/smodugno/MyTerm/pull/135)).

### A verificação de atualizações

- Uma versão candidata agora procura, por padrão, versões candidatas mais novas. Versões estáveis continuam recebendo só versões estáveis; a sua própria escolha e a política do administrador continuam valendo primeiro.
- Entre as versões assinadas, é escolhida a mais alta, não a primeira que o GitHub lista.
- No Linux, uma cópia do `.tar.gz` num computador que também tem o `.deb` instalado não é mais tomada pela instalação do `.deb` ([#136](https://github.com/smodugno/MyTerm/pull/136)).

## Melhorado

- Logs de texto no modo **New file** agora recebem as linhas de cabeçalho e rodapé com a sessão, o host e a hora. **Settings › Logging › Header and footer lines** vem ligado por padrão, inclusive em configurações já salvas. Logs Raw não mudam ([#135](https://github.com/smodugno/MyTerm/pull/135)).

## Problemas conhecidos

- Onde Alt+Shift troca o layout do teclado, atalhos com Alt e Shift não podem ser digitados: o sistema os captura antes. Use o menu da aba, o menu **Pane** ou a paleta de comandos (BUG-048, aberto).
- As novas formas usam os caracteres do layout americano; num layout alemão, por exemplo, Ctrl+Shift+, continua sem abrir as configurações.

## Ainda não testado

- Windows 11 à mão: a máquina do laboratório ainda está sendo preparada. No Windows estas correções são verificadas só no CI; a correção das atualizações foi verificada ao vivo no Linux.
- Instalar uma atualização de dentro do app.
- Layouts de teclado diferentes do americano, e Wayland: os atalhos no Linux foram verificados no X11 com teclas simuladas.
- Logs de uma sessão SSH real e um novo teste à mão destas correções no macOS.

Encontrou algo? Conte para nós no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
