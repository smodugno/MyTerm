---
title: MyTerm 0.1.0-rc.2: etiquetas de entorno propias y cambio de contraseñas
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: RC2 trae etiquetas de entorno propias, Change y Forget para contraseñas guardadas, pegado más estricto en PROD y arreglos de RDP. Firmada y notarizada en macOS.
source: 83979e32926c
---

[MyTerm v0.1.0-rc.2](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) se publicó en GitHub el 4 de diciembre de 2026, unos segundos antes que RC3. Es RC1 ([noticia](/news/release-candidate-1)) más todo lo fusionado el 3 de diciembre, que nuestra publicación [Desde RC1](/news/since-rc1-labels-and-password-changes) describe en detalle. Sigue siendo una versión preliminar: aún no hay versión estable. Si va a instalar hoy, conviene elegir [RC3](/news/release-candidate-3), que corrige los problemas conocidos que se indican abajo.

## Descarga y comprobación

La [página de la versión](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) tiene un `.dmg` y un `.zip` para los Mac con Apple silicon, un `.msi` y un `.zip` portable para Windows x64, y `.deb`, `.rpm`, AppImage y `.tar.gz` para Linux x64. La aplicación para Mac está firmada con nuestro Developer ID y notarizada por Apple. Los archivos de Windows y Linux todavía no tienen firma de código, así que Windows SmartScreen muestra un aviso antes del primer arranque. Conviene comprobar cada archivo con `SHA256SUMS`, por ejemplo con `shasum -a 256 -c SHA256SUMS --ignore-missing`; aquí se explica [cómo comprobar una descarga](/articles/is-MyTerm-safe-to-install).

## Novedades

### Etiquetas de entorno propias

No todos los equipos de trabajo llaman igual a sus entornos: DEV, QA, UAT, el nombre de un cliente. **Settings → Hosts → Environment labels** admite ahora etiquetas propias, cada una con un color y un interruptor **production-like**. Una etiqueta marcada como producción recibe todas las salvaguardas de PROD: la protección de pegado, sin reconexión automática y la franja de PROD, de modo que la red en producción de un cliente queda protegida igual que la producción propia ([#105](https://github.com/smodugno/MyTerm/pull/105)). El [modelo de seguridad](/docs/security) explica cómo funciona el marcado de PROD.

### Change y Forget para una contraseña guardada

Las contraseñas se renuevan. **Change password…** y **Forget password**, en el editor de sesiones, actualizan o eliminan la contraseña en el llavero del sistema operativo sin borrar la sesión ([#101](https://github.com/smodugno/MyTerm/pull/101)).

### Option as Meta y Alt as Meta

Para Emacs y para moverse por palabras en el shell: la tecla Option izquierda, la derecha o ambas en macOS, y Alt en Windows y Linux; desactivado por defecto ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Corregido

- **Protección de pegado en PROD:** un solo comando terminado en un salto de línea se ejecutaba al instante en PROD. Ahora cualquier pegado con un salto de línea pregunta antes ([#102](https://github.com/smodugno/MyTerm/pull/102)).
- **Remember this password** funciona tras un error al escribir ([#101](https://github.com/smodugno/MyTerm/pull/101)).
- **RDP:** el escritorio ya no se queda en negro tras cambiar de tamaño ([#97](https://github.com/smodugno/MyTerm/pull/97)), los archivos grandes del portapapeles llegan con indicador de progreso ([#103](https://github.com/smodugno/MyTerm/pull/103)) y los nombres de usuario con espacios funcionan ([#117](https://github.com/smodugno/MyTerm/pull/117)).
- **Shift+F10** llega al programa del terminal ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Mejorado

- **Cmd-clic** en una dirección web sin enlace pregunta antes de abrirla; **Enter** abre el único host que queda en un filtro, salvo que sea PROD; **Move Tab Left** y **Right** en el menú Window de macOS ([#106](https://github.com/smodugno/MyTerm/pull/106)).
- La ventana About muestra el nuevo icono ([#110](https://github.com/smodugno/MyTerm/pull/110)).

## Problemas conocidos, corregidos en RC3

- Al cerrar una pestaña de shell local, en algunos shells podía omitirse la pregunta aunque hubiera un programa en ejecución ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- En PROD, una sola pulsación de Reconnect volvía a conectar tras una conexión caída ([#124](https://github.com/smodugno/MyTerm/pull/124)).
- En una sesión nueva, Tab se saltaba los campos de nombre de usuario y puerto ([#128](https://github.com/smodugno/MyTerm/pull/128)).

## Sin probar todavía

- RC1 y RC2 se probaron a mano en macOS; esas pruebas encontraron los problemas de arriba. En Windows, la CI instala y arranca los archivos; nadie ha probado RC2 allí a mano.
- Los paquetes de Linux de RC2, a mano en un escritorio.
- Archivos grandes por el portapapeles RDP con un servidor Windows.
- Un aviso de actualización de RC1 a RC2.

¿Preguntas o problemas? Cuéntenoslo en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
