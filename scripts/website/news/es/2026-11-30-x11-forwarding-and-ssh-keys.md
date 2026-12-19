---
title: Reenvío X11, una pestaña de claves SSH y descargas que arrancan en un sistema limpio
slug: x11-forwarding-and-ssh-keys
publish: 2026-11-30
kind: announcement
summary: X11 en los dos motores SSH, una pestaña de claves SSH que las genera e instala, una versión preliminar por fusión y arreglos para Windows y macOS.
source: a97b0713b782
---

Todo esto llegó a main el 30 de noviembre de 2026. Las novedades son primeras etapas, parciales. El reenvío X11, la pestaña de claves SSH y los arreglos de SFTP entran en la próxima versión preliminar; los demás arreglos ya están en la [versión preliminar](/download) del 30 de noviembre.

## Añadido

### Reenvío X11

Los ajustes Advanced de una sesión tienen **X11 forwarding** y, debajo, **Trusted X11** ([#50](https://github.com/smodugno/MyTerm/pull/50)).

- Por defecto, el modo es no confiable: los programas X remotos quedan limitados por la extensión X SECURITY y nunca pasan a confiables en silencio.
- Funciona en los dos motores SSH; el integrado comprueba una cookie aleatoria en cada conexión X antes de su servidor X.
- MyTerm encuentra su servidor X (XQuartz, Xorg, XWayland, WSLg, VcXsrv, X410). Sin él, el panel explica por qué.
- Hacer confiable una sesión PROD pide un segundo Save.

Comprobado a mano de macOS con XQuartz a Ubuntu, y en CI con ambos motores contra OpenSSH real y Xvfb. [Detalles](https://github.com/smodugno/MyTerm/blob/main/docs/user/X11_FORWARDING.md).

### Claves SSH y hosts conocidos

**Tools → SSH keys and known hosts** ([#51](https://github.com/smodugno/MyTerm/pull/51)):

- **Keys**: las claves de `~/.ssh`: tipo, huellas, caducidad de certificados y problemas, como un `.pub` que no coincide con su clave privada. La clave privada nunca se muestra ni se copia.
- **Generate**: claves nuevas Ed25519, ECDSA o RSA. Nunca sobrescribe archivos.
- **Agent**: las claves que guarda su ssh-agent o Pageant.
- **Known hosts**: filtrar y eliminar entradas. Se confirma escribiendo el final de la huella; las demás líneas no cambian.
- **Deploy…** añade una clave pública al `authorized_keys` de un host por una pestaña SSH abierta, sin otro inicio de sesión ([#52](https://github.com/smodugno/MyTerm/pull/52)). La tarjeta muestra antes la cuenta y la clave de host; el archivo nunca se reescribe. Solo pestañas del motor integrado.

### Compilaciones y proyecto

- Cada fusión en main publica una versión preliminar sin firmar, solo si los ocho paquetes pasan sus comprobaciones ([#56](https://github.com/smodugno/MyTerm/pull/56)). El actualizador de la app nunca las ofrece.
- El nombre MyTerm está reservado en Microsoft Store y su paquete se compila ([#44](https://github.com/smodugno/MyTerm/pull/44), [#45](https://github.com/smodugno/MyTerm/pull/45)). Todavía no se ha enviado.
- Un estudio de usuarios añadió 10 elementos a la lista de funciones ([#47](https://github.com/smodugno/MyTerm/pull/47)); la documentación se actualizó ([#49](https://github.com/smodugno/MyTerm/pull/49)).

## Corregido

- **Las descargas para Windows no arrancaban en un Windows limpio** («VCRUNTIME140.dll was not found»). El runtime de C vuelve a ser estático, y se comprueba ([#48](https://github.com/smodugno/MyTerm/pull/48)). Comprobado en Windows Server 2022 con `--self-check`.
- **macOS decía que las descargas estaban «dañadas».** La app ya está firmada ad hoc entera; macOS muestra su aviso habitual «no se puede verificar» ([#54](https://github.com/smodugno/MyTerm/pull/54)).
- **El dictado y la escritura sintética en pestañas RDP** llegaban como letras sueltas a consolas de Windows. Comprobado en directo contra Windows Server 2022 ([#46](https://github.com/smodugno/MyTerm/pull/46)).
- **SFTP en enlaces lentos** ya no falla con «Timeout» a mitad de transferencia, y Cancel funciona si el enlace se atasca. Las subidas con 50 ms emulados pasaron de 6,4 a 22,3 MiB/s ([#55](https://github.com/smodugno/MyTerm/pull/55)).
- El motor SSH integrado rechaza canales abiertos por el servidor sin petición de MyTerm ([#50](https://github.com/smodugno/MyTerm/pull/50)).
- La fila «..», las columnas alineadas del panel Files y el ajuste de texto de la página de inicio llegan a una descarga solo con la versión preliminar del 30 de noviembre ([80e4ddb](https://github.com/smodugno/MyTerm/commit/80e4ddb), [ef9d779](https://github.com/smodugno/MyTerm/commit/ef9d779)).
- Una prueba X11 inestable en CI ([#59](https://github.com/smodugno/MyTerm/pull/59)).

**En revisión:** enlaces en el terminal, un menú de pestaña, ajustes de registro, ZMODEM y contraseñas recordadas.

## Aún sin probar

Windows 10 y 11 de escritorio (solo Windows Server) y paquetes de Linux a mano. SFTP por un enlace WAN real o desde Windows. X11 desde clientes Windows o Linux. La pestaña de claves SSH en Windows y en pantalla. Deploy contra dispositivos de red. El aviso de macOS en pantalla. La certificación de Microsoft Store.

¿Lo ha probado? Cuéntenos qué funcionó en una [incidencia](https://github.com/smodugno/MyTerm/issues).
