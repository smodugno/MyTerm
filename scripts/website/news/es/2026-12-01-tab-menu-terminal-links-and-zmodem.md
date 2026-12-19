---
title: Un menú de pestaña, enlaces en el terminal, ZMODEM y registro por sesión
slug: tab-menu-terminal-links-and-zmodem
publish: 2026-12-01
kind: announcement
summary: Un menú de pestaña con Disconnect, enlaces que muestran su dirección real, ZMODEM, registro por sesión, contraseñas SSH recordadas y un arreglo de known_hosts.
source: c2866611fc79
---

Todo esto llegó a main el 1 de diciembre de 2026. Las novedades son primeras etapas, parciales. Todo está en la [versión preliminar f1fe4e2 del 1 de diciembre](https://github.com/smodugno/MyTerm/releases/tag/preview-f1fe4e2).

## Añadido

### Un menú en cada pestaña

Haga clic derecho en una pestaña o pulse Shift+F10 sobre ella ([#57](https://github.com/smodugno/MyTerm/pull/57)):

- **Duplicate**, **Rename** (⌘⇧R en macOS, Ctrl+Shift+F2 en los demás), **Edit session**, **Open Files**, **Split right**, **Copy SSH command**.
- **Disconnect** cierra la conexión pero conserva la pestaña y su salida. Solo R o el botón Reconnect vuelven a conectar.
- **Close other tabs**, o las de la izquierda o la derecha. Los hosts PROD siempre se nombran.
- Arrastre las pestañas para reordenarlas, o use Move tab left y right.

### Enlaces en el terminal y marcas de comandos

Los enlaces OSC 8 (`ls --hyperlink`, `gcc`, `git`) muestran su dirección real antes de abrir nada ([#53](https://github.com/smodugno/MyTerm/pull/53)). Los enlaces web se abren con ⌘-clic o Ctrl-clic; los de ssh, mailto y rdp preguntan antes; los de javascript y data nunca se abren. Con las marcas OSC 133 del shell tiene saltos entre prompts, un marcador en los comandos fallidos y **Copy last command output** ([configuración del shell](https://github.com/smodugno/MyTerm/blob/main/docs/user/LINKS_AND_PROMPTS.md)).

### Registro, ZMODEM y contraseñas

- El editor de sesiones tiene una pestaña **Logging**: registrar automáticamente o nunca, carpeta, nombre de archivo con vista previa en vivo, añadir o crear un archivo nuevo, texto plano o bytes sin procesar, marcas de tiempo. Lo que se escribe nunca se registra. **Edit → Save output to file** o **as HTML** guarda el historial de desplazamiento ([#58](https://github.com/smodugno/MyTerm/pull/58)).
- Ejecute `sz` o `rz` en un servidor, switch o consola serie, y el panel ofrece recibir o enviar archivos a través del propio terminal ([#60](https://github.com/smodugno/MyTerm/pull/60)). Los archivos recibidos nunca sustituyen a los existentes.
- Con el ssh del sistema, el predeterminado en macOS y Linux, una pregunta de contraseña muestra una tarjeta con **Remember this password**, nunca marcada por defecto ([#25](https://github.com/smodugno/MyTerm/pull/25)). Como en MobaXterm, la sesión guardada inicia sesión sola después, pero solo en un host que ya está en known_hosts.

### X11 y el sitio web

- X11 usa un XQuartz en marcha justo después de instalarlo, sin cerrar sesión, y ofrece **Start XQuartz**. Las notas del panel ya no tapan el terminal ([#62](https://github.com/smodugno/MyTerm/pull/62)).
- El sitio tiene [Artículos](/articles/), guías dentro de [Docs](/docs/guides/) y una página [Comparar](/alternatives) con 12 herramientas, entre ellas mRemoteNG, Remmina, WindTerm y electerm ([#64](https://github.com/smodugno/MyTerm/pull/64), [#68](https://github.com/smodugno/MyTerm/pull/68)). El nombre del menú de idioma ya contiene su texto visible, algo que Lighthouse había señalado ([#65](https://github.com/smodugno/MyTerm/pull/65)).

## Corregido

- **Windows: una conexión abierta mientras MyTerm guardaba known_hosts podía fallar.** Ahora las escrituras bloquean un archivo aparte y cambian known_hosts por uno nuevo en un solo paso, y un known_hosts ilegible detiene la conexión en vez de contar como «ningún host conocido» ([#67](https://github.com/smodugno/MyTerm/pull/67)). Lo detectó la CI de Windows.
- El editor de sesiones vuelve a desplazarse, los campos de texto aceptan un clic en cualquier punto de su caja y «Edit selected session» de la paleta funciona ([#57](https://github.com/smodugno/MyTerm/pull/57)).
- La salida guardada nunca contiene las marcas de comandos ocultas ([03be1dc](https://github.com/smodugno/MyTerm/commit/03be1dc)).

## Aún sin probar

Visto en pantalla en macOS: los enlaces del terminal, el menú de pestaña, Rename y Disconnect desde él, y cerrar las pestañas de la izquierda o la derecha. Aún no visto en pantalla: arrastrar pestañas, ⌘⇧R, la pestaña Logging, Save output, la barra de notas de X11, la tarjeta de ZMODEM y la de recordar contraseña. Sin probar: escritorios Windows y Linux, ZMODEM por Telnet real, Disconnect contra un host real y contraseñas recordadas con el ssh del sistema en Windows (sin cambios: sigue preguntando en el terminal).

¿Lo ha probado? Cuéntenos qué funcionó en una [incidencia](https://github.com/smodugno/MyTerm/issues).
