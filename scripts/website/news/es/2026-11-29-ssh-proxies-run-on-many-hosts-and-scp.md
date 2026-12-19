---
title: Proxies SSH, un comando en muchos hosts y SCP para equipos de red
slug: ssh-proxies-run-on-many-hosts-and-scp
publish: 2026-11-29
kind: announcement
summary: SSH a través de SOCKS5, HTTP y comandos proxy, un comando en muchos hosts con un canario primero y SCP para equipos sin SFTP. Primeras versiones.
source: c0b711fb87a6
---

Todo lo que sigue está fusionado en la rama principal y llega en la próxima versión preliminar, salvo que se indique otra cosa. Las funciones nuevas son primeras partes, marcadas como parciales.

## Novedades

### SSH a través de un proxy

Una sesión SSH guardada puede pasar por un proxy SOCKS5, un proxy HTTP CONNECT o un comando proxy, como el gestor de sesiones de un proveedor de nube (`aws ssm start-session --target %h`). Se configura en el editor de sesiones, en **Network → Proxy** ([#38](https://github.com/smodugno/MyTerm/pull/38)).

- También funciona delante de hosts de salto.
- Un comando proxy es una lista de argumentos, nunca una línea de shell.
- La contraseña de un proxy sale solo de una credencial de contraseña con nombre cuya lista de hosts incluye el proxy, y necesita el motor SSH integrado.
- Una sesión con ajustes de proxy no válidos no se abre; nunca recurre a una conexión directa.
- Con el motor de OpenSSH del sistema, los comandos proxy se rechazan en Windows por ahora.

### Ejecutar un comando en muchos hosts

**Tools → Run command on hosts…** toma los hosts seleccionados en la barra lateral ([#40](https://github.com/smodugno/MyTerm/pull/40)).

- **Preview** muestra cada host con su entorno, su dirección, su cadena de saltos y cómo va a iniciar sesión.
- Primero se ejecuta un host canario; lees su resultado y pulsas Continue.
- Los hosts PROD y los que no tienen entorno necesitan cada uno una marca y su propio canario.
- Antes de enviar nada se escribe un registro de auditoría.
- Los resultados se agrupan por salida idéntica y se exportan como TSV o JSON.

Solo con el motor integrado; todavía sin comandos de varias líneas.

### SCP cuando un equipo no tiene SFTP

Routers, switches y appliances suelen rechazar SFTP. El panel Files ahora pasa a **SCP mode**: escribes una ruta y pulsas **Download** o **Upload files…**, sobre la propia conexión del terminal ([#41](https://github.com/smodugno/MyTerm/pull/41)).

- Con las sumas de comprobación activadas, ambos sentidos se comprueban con SHA-256.
- Sustituir un archivo existente pregunta antes: SCP no puede escribir con un nombre temporal.
- Solo archivos sueltos; todavía no carpetas.

### Novedades menores

- tmux, vim y neovim pueden copiar a tu portapapeles (OSC 52), solo justo después de que hayas escrito en ese panel y hasta 1 MB. ⌘-clic (Ctrl-clic en Windows y Linux) abre direcciones web ([#34](https://github.com/smodugno/MyTerm/pull/34)).
- El motor SSH integrado ofrece primero el intercambio de claves poscuántico ML-KEM ([#37](https://github.com/smodugno/MyTerm/pull/37)).
- El sitio tiene una página de [hoja de ruta](/roadmap) ([#42](https://github.com/smodugno/MyTerm/pull/42)).

## Corregido

- El cuadro Connect acepta direcciones `rdp://` y `vnc://`; al cerrar una pestaña con RDP activo se nombra la sesión en lugar de «0 live sessions» ([#32](https://github.com/smodugno/MyTerm/pull/32)).
- La corrección del texto blanco invisible en el tema High contrast está fusionada ([#30](https://github.com/smodugno/MyTerm/pull/30)).
- Actualización de biblioteca por un aviso de seguridad en curve25519-dalek; nuestras compilaciones no usaban ese código ([#36](https://github.com/smodugno/MyTerm/pull/36)).
- La página de [privacidad](/privacy) ahora menciona Cloudflare Web Analytics, que no usa cookies ([#35](https://github.com/smodugno/MyTerm/pull/35), [#39](https://github.com/smodugno/MyTerm/pull/39)).
- **Vista previa de copiar y pegar en RDP (aún en revisión, sin fusionar):** al copiar varios archivos en la sesión remota, solo el primero llegaba al portapapeles del Mac, así que Finder pegaba un archivo. Ahora van todos, y una escritura incompleta se informa como error. Encontrado en una prueba real con Windows Server 2022 ([a0cfb84](https://github.com/smodugno/MyTerm/commit/a0cfb84)).

## Aún sin probar

Las pruebas de macOS y Windows en GitHub se omiten por ahora; estos cambios solo pasaron la de Linux. Los proxies, SCP y Run on hosts no se han probado a mano en Windows ni en Linux, y sus pantallas nuevas no se han revisado en la aplicación. SCP aún no se ha usado con un equipo de red real, ni se ha probado de principio a fin a través del motor de OpenSSH del sistema.

¿Lo has probado? Cuéntanos qué funcionó en un [issue](https://github.com/smodugno/MyTerm/issues).
