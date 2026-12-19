---
title: Copiar y pegar en pestañas RDP, y paquetes de Linux para más sistemas
slug: rdp-clipboard-and-linux-packages
publish: 2026-11-29
kind: announcement
summary: El texto y los archivos ya pasan en ambos sentidos entre tu equipo y una pestaña RDP. Además, correcciones para los paquetes de Linux y el tema High contrast.
source: 8ee8256d808e
---

Este trabajo está en revisión y en pruebas; llegará a la próxima versión preliminar cuando terminen las revisiones. Primero lo nuevo, después lo corregido.

## Novedades

### Copiar y pegar texto en pestañas RDP

El texto ya pasa en ambos sentidos entre tu equipo y la sesión remota ([501154b](https://github.com/smodugno/MyTerm/commit/501154b)).

- Copia en tu Mac o PC, haz clic en el escritorio remoto y pega. En macOS **⌘C, ⌘X y ⌘V** también funcionan en la sesión remota; se envían como Ctrl+C/X/V, como hace el propio cliente de Microsoft para Mac.
- Copia en la sesión remota y pega en tu equipo.
- Tu texto solo se envía cuando el remoto lo pide mientras esa pestaña tiene tu teclado; hasta 1 MB, nunca recortado.
- Un remoto que copia algo por su cuenta no puede reemplazar tu portapapeles: el texto llega solo justo después de que usaste la pestaña. Si no, aparece **Copy remote text** en la franja de la pestaña.
- En hosts de producción (PROD) tu texto solo se envía al pegar, y pegar varias líneas necesita una segunda pulsación.

Probado a mano con Windows Server 2022.

### Copiar archivos a y desde pestañas RDP

Los archivos también funcionan, en ambos sentidos ([e3b3dd9](https://github.com/smodugno/MyTerm/commit/e3b3dd9), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

- **Desde tu equipo:** copia archivos en Finder o el Explorador y pulsa ⌘V o Ctrl+V en una carpeta remota. También puedes soltar archivos sobre el escritorio remoto o usar **Send files…**. Al salir de la pestaña, los archivos se quitan del portapapeles remoto.
- **Desde el remoto:** copia archivos allí, y las copias pequeñas (hasta 256 MB y 200 archivos) llegan a tu portapapeles, listas para pegar en Finder o el Explorador. Las más grandes esperan a **Copy to clipboard** o **Save remote files…**.
- Nunca se sobrescribe nada: un archivo que ya existe recibe un nombre nuevo, como «report (1).pdf». Los nombres peligrosos se omiten y se listan. Los archivos guardados se marcan como descargados, como haría un navegador.
- No para hosts PROD. Las carpetas aún no se copian.

Probado con Windows Server 2022: dos archivos en cada sentido llegaron byte a byte.

### RDP en una pestaña desde los paquetes de Linux

Los paquetes `.deb`, `.rpm` y AppImage ya incluyen el asistente de RDP, así que RDP en una pestaña funciona nada más instalar ([65b0e65](https://github.com/smodugno/MyTerm/commit/65b0e65)). En un equipo sin cliente RDP propio (sin Remmina ni FreeRDP), las sesiones RDP se abren en una pestaña de MyTerm en vez de mostrar un error ([1a71b27](https://github.com/smodugno/MyTerm/commit/1a71b27)).

## Corregido

- **Paquetes de Linux en sistemas más antiguos.** El `.rpm` no se instalaba en Rocky Linux 9, porque el programa necesitaba una biblioteca de C más nueva que la de RHEL 9, Debian 12 o Ubuntu 22.04. Ahora se compila para esos sistemas y posteriores, y la compilación lo comprueba ([388e297](https://github.com/smodugno/MyTerm/commit/388e297)). Probado en Rocky Linux 9.9: se instala y arranca.
- **El archivo portable de Linux en un escritorio Ubuntu recién instalado.** El `.tar.gz` no arrancaba porque una instalación normal de Ubuntu no trae dos pequeñas bibliotecas de teclado. Ahora el archivo y la AppImage las incluyen ([e2d7a8a](https://github.com/smodugno/MyTerm/commit/e2d7a8a)).
- **Texto blanco en el tema High contrast.** El texto del terminal en blanco puro se dibujaba negro sobre negro, así que los comandos y casi toda la salida desaparecían. Encontrado en Linux; afectaba a todos los sistemas ([c1e37f6](https://github.com/smodugno/MyTerm/commit/c1e37f6)).
- **Dos correcciones del portapapeles encontradas en las pruebas:** un aviso «files on the remote clipboard» que quedaba obsoleto, y Save rompiendo una copia al portapapeles que aún estaba en curso ([0ee3695](https://github.com/smodugno/MyTerm/commit/0ee3695), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

## Aún sin probar

Copiar archivos desde una sesión de Windows y pegarlos en Finder, copiar y pegar con servidores xrdp y GNOME, guardar en memorias USB con FAT o exFAT, y copias muy grandes.

¿Lo probaste? Cuéntanos qué funcionó en un [issue](https://github.com/smodugno/MyTerm/issues).
