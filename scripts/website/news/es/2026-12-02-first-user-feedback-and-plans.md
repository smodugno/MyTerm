---
title: Los primeros usuarios prueban MyTerm. Esto es lo que pidieron
slug: first-user-feedback-and-plans
publish: 2026-12-02
kind: announcement
summary: Corregido: RDP integrado por defecto, copiar al seleccionar y el icono de Mac. En curso: cambiar contraseñas y etiquetas propias. Y el plan tras las pruebas RC.
source: 2c99e403bcc2
---

Personas ajenas al proyecto prueban ya las versiones preliminares y escriben en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). El 1 y el 2 de diciembre de 2026 llegaron seis hilos. Gracias. Este es el estado a 3 de diciembre.

## Qué pidieron quienes lo prueban

| Petición | Estado |
|---|---|
| Abrir sesiones RDP en un Mac sin la aplicación de Microsoft ([#89](https://github.com/smodugno/MyTerm/discussions/89)) | **Corregido** en [#93](https://github.com/smodugno/MyTerm/pull/93) |
| Copiar al seleccionar, como en PuTTY ([#90](https://github.com/smodugno/MyTerm/discussions/90)) | **Corregido** en [#95](https://github.com/smodugno/MyTerm/pull/95) |
| Icono en blanco en el Dock con el macOS más reciente ([#88](https://github.com/smodugno/MyTerm/discussions/88)) | **Corregido** en [#96](https://github.com/smodugno/MyTerm/pull/96) |
| Cambiar u olvidar una contraseña guardada ([#87](https://github.com/smodugno/MyTerm/discussions/87)) | En curso |
| Etiquetas de entorno propias junto a PROD ([#86](https://github.com/smodugno/MyTerm/discussions/86)) | En curso |
| Un plugin de Git ([#66](https://github.com/smodugno/MyTerm/discussions/66)) | Llegará con el sistema de plugins, más adelante |

Solo escribimos «corregido» con el pull request ya fusionado.

**RDP.** A alguien se le pidió instalar Windows App, aunque MyTerm tiene su propia pestaña RDP. Ahora las sesiones RDP se abren por defecto en esa pestaña. **Settings → Remote desktop → RDP client** cambia entre Built-in y System app, y cada sesión tiene su propia opción **Open in**. Quedan dos límites: una sesión a través de un túnel SSH sigue necesitando la aplicación del sistema, y VNC se abre en el visor del sistema.

**Copiar al seleccionar** es un ajuste desactivado por defecto, con pegado opcional en un botón del ratón; pegar en PROD sigue pidiendo confirmación. El **icono de Mac** ya usa el formato que esperan las versiones recientes de macOS; no hemos visto el icono en blanco en nuestro macOS 26, así que quien lo informó confirmará la corrección. Las tres correcciones entran en la próxima versión preliminar.

**En curso.** **Change password** y **Forget password** llegan al editor de sesiones y a la ventana Credentials. Las etiquetas propias (DEV, QA, un cliente) tendrán un color y una marca opcional «como producción». Mientras no haya plugins, `git`, `lazygit` y `tig` funcionan en cualquier pestaña.

## Qué encontraron las pruebas de la versión candidata

Pruebas manuales independientes de la primera compilación candidata en macOS, Windows y Linux hallaron problemas reales, y RC1 no saldrá con ellos:

- En macOS, guardar una credencial podía bloquear la aplicación. **Corregido** en [#99](https://github.com/smodugno/MyTerm/pull/99).
- **Remember password** no siempre funcionaba. En curso.
- Una vía de pegado en una sesión PROD se saltaba la protección de pegado. En curso.
- Los paquetes portables de Linux fallaban al arrancar. **Corregido** en [#107](https://github.com/smodugno/MyTerm/pull/107).
- Una pestaña RDP no siempre se redibujaba tras cambiar de tamaño. En curso.
- Los diálogos de PROD no se podían usar por completo con el teclado. **Corregido** en [#104](https://github.com/smodugno/MyTerm/pull/104).

## Descargas firmadas para Mac: en curso

MyTerm tiene ya cuenta de Apple Developer y un certificado Developer ID. La firma y la notarización en la CI están fusionadas ([#98](https://github.com/smodugno/MyTerm/pull/98)), pero todavía no se ha comprobado ninguna compilación firmada. A partir de la próxima compilación, las descargas para Mac estarán firmadas con Developer ID y notarizadas por Apple, y se abrirán sin el aviso de «dañada» o de «desarrollador no identificado». No usaremos la Mac App Store: su sandbox bloquea los shells, ssh-agent, los puertos serie y `~/.ssh`. En su lugar, está previsto Homebrew.

## Qué viene y cuándo

Todo esto está **previsto**. Las fechas son aproximadas y pueden cambiar.

| Cuándo (aproximado) | Qué |
|---|---|
| Diciembre de 2026 | **RC1**, tras las correcciones pendientes de arriba. |
| Diciembre de 2026 o enero de 2027 | **RC2**, para probar dentro de la aplicación los avisos de actualización firmados. Las claves de firma del propietario ya están integradas ([#94](https://github.com/smodugno/MyTerm/pull/94)), así que RC1 podrá enterarse de que existe RC2. |
| Primer trimestre de 2027 | La Microsoft Store; Homebrew para macOS. |
| 2027 | El sistema de plugins (y Git con él), una pantalla para la bóveda, VNC integrado. |

La [hoja de ruta](/roadmap) recoge el mismo plan.

## Cuéntenos qué falta

¿Ha probado una versión preliminar? Cuéntenos qué falló o qué falta en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). En las capturas, conviene ocultar nombres de host y direcciones.
