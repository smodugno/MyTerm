---
title: RDP e VNC: uma aba RDP integrada por padrão, o cliente do sistema se você quiser
slug: rdp-and-vnc
publish: 2027-03-15
summary: Sessões RDP abrem por padrão em uma aba integrada do MyTerm, com área de transferência e certificado fixado. VNC, e RDP se preferir, no cliente do sistema.
source: 48e5c561b919
---

Quem administra servidores raramente administra só Linux. O MyTerm guarda sessões RDP e VNC ao lado das SSH. Desde 2 de dezembro de 2026, uma sessão RDP abre por padrão **dentro de uma aba do MyTerm**, então um Mac não precisa de nenhum app da Microsoft ([#93](https://github.com/smodugno/MyTerm/pull/93)). O cliente do próprio sistema continua a uma configuração de distância. Esta publicação descreve o estado no RC1, em 3 de dezembro de 2026, mais as correções que vieram depois.

## RDP em uma aba, o padrão

A aba mostra a área de trabalho remota com a mesma faixa de identidade e as mesmas regras de teclado de um painel SSH ([primeira publicação](/news/rdp-in-a-tab)).

- O protocolo é tratado pelo [IronRDP](https://github.com/Devolutions/IronRDP) em um processo auxiliar separado por aba, então um servidor problemático custa só uma aba.
- O próprio MyTerm verifica o certificado do servidor. Na primeira conexão você vê o certificado e a impressão digital SHA-256 antes de qualquer coisa ser enviada; depois ele é fixado, e um certificado alterado bloqueia a conexão.
- O Windows faz login com Network Level Authentication (NLA). Servidores sem NLA, como o xrdp, também funcionam: na primeira vez, um cartão pergunta antes de uma senha ser enviada só por TLS. O antigo Standard RDP Security nunca é oferecido ([#28](https://github.com/smodugno/MyTerm/pull/28)).
- O pipeline gráfico usado pelos servidores Windows e GNOME mais novos é suportado, com fallback para os gráficos bitmap legados. O H.264 não entra no build.
- Texto e arquivos vão nos dois sentidos pela área de transferência ([#74](https://github.com/smodugno/MyTerm/pull/74)); desde o RC1, arquivos grandes mostram o progresso ou dizem por que falharam ([#103](https://github.com/smodugno/MyTerm/pull/103)).
- Duas sessões para o mesmo host em portas diferentes ganham abas separadas ([#100](https://github.com/smodugno/MyTerm/pull/100)). Depois do RC1, a área de trabalho também se redesenha após um redimensionamento ([#97](https://github.com/smodugno/MyTerm/pull/97)), e nomes de usuário com espaços funcionam ([#117](https://github.com/smodugno/MyTerm/pull/117)).

Testado à mão do macOS para o Windows Server 2022, e no CI contra o xrdp, incluindo redimensionamentos. Ainda não existe: compartilhamento de unidades e impressoras, áudio, vários monitores, RD Gateway e reconexão automática.

## O cliente do sistema, quando você escolhe

**Settings → Remote desktop → RDP client** alterna entre Built-in e System app, e cada sessão tem a própria opção **Open in**. Uma sessão através de um túnel SSH sempre usa o cliente do sistema, porque a aba ainda não consegue usar um túnel. O VNC sempre abre no visualizador do sistema; ainda não há VNC integrado.

| | RDP | VNC |
|---|---|---|
| macOS | Windows App por meio de um arquivo `.rdp` temporário; FreeRDP do Homebrew se nenhum app da Microsoft estiver instalado | Compartilhamento de Tela (`vnc://`) |
| Windows | `mstsc.exe` | TigerVNC, RealVNC, TightVNC ou UltraVNC |
| Linux | Remmina ou FreeRDP | `vncviewer` ou Remmina |

Se o app do sistema estiver escolhido mas nenhum estiver instalado, uma sessão RDP direta abre na aba, com um aviso.

**Nenhuma senha é gravada ou passada ao cliente.** O arquivo `.rdp` guarda só o endereço, o nome de usuário e o modo de tela. Ele fica em uma pasta privada (0700, o arquivo 0600) e é apagado depois da abertura ([86c81bb](https://github.com/smodugno/MyTerm/commit/86c81bb)). Sessões de produção exigem uma segunda abertura. As aberturas no Windows e no Linux estão cobertas por testes unitários dos argumentos gerados, ainda sem conferência em máquinas reais.

Conte para nós o que funciona com os seus servidores no [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
