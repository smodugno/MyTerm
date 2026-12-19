---
title: Ya está disponible MyTerm 0.1.0, versión candidata 1
slug: release-candidate-1
publish: 2026-12-03
kind: announcement
summary: Primera versión candidata, v0.1.0-rc.1: aplicación para Mac firmada y notarizada, paquetes para Windows y Linux, y todo lo llegado desde el 1 de diciembre.
source: c9dbda3c0002
---

[MyTerm v0.1.0-rc.1](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.1) se publicó en GitHub el 3 de diciembre de 2026. Una versión candidata es una compilación que publicaríamos como 0.1.0 si las pruebas no encuentran nada grave. Sigue siendo una versión preliminar: aún no hay versión estable.

## Descargas

| Sistema | Archivos |
|---|---|
| macOS (Apple silicon) | `.dmg`, `.zip`, o `brew install --cask smodugno/tap/MyTerm@rc` |
| Windows (x64) | `.msi`, `.zip` portable |
| Linux (x64) | `.deb`, `.rpm`, AppImage, `.tar.gz` |

La aplicación para Mac está firmada con nuestro Developer ID y notarizada por Apple ([noticia](/news/mac-signed-and-notarized)). Los archivos de Windows y Linux todavía no tienen firma de código, así que Windows SmartScreen muestra un aviso: **Más información** (More info) y después **Ejecutar de todas formas** (Run anyway). Conviene comprobar cada archivo con `SHA256SUMS`. La versión incluye también un paquete (`.msix`) para el envío a la Microsoft Store; MyTerm aún no está en la Store. Las sesiones guardadas, los ajustes y las entradas del llavero se conservan desde las versiones preliminares anteriores.

## Novedades desde nuestras últimas publicaciones

- **Espacios de trabajo:** guardar pestañas, divisiones y títulos con un nombre y volver a abrirlos como pestañas en frío que solo se conectan cuando se pide. Opcional: restaurar la última sesión al arrancar y abrir una carpeta entera o una selección de una vez ([#70](https://github.com/smodugno/MyTerm/pull/70)).
- **RDP en una pestaña:** integrado y activo por defecto, así que un Mac no necesita ninguna aplicación de Microsoft ([#93](https://github.com/smodugno/MyTerm/pull/93)); servidores sin NLA como xrdp, y el pipeline gráfico de GNOME ([#28](https://github.com/smodugno/MyTerm/pull/28)); copiar y pegar texto y archivos ([#74](https://github.com/smodugno/MyTerm/pull/74)).
- **Copiar al seleccionar** y pegar con un botón del ratón, ambos desactivados por defecto ([#95](https://github.com/smodugno/MyTerm/pull/95)).
- **Informes de fallos** que se quedan en el equipo, con un aviso en el siguiente arranque. No se envía nada ([#83](https://github.com/smodugno/MyTerm/pull/83)).
- **Avisos de actualización firmados:** las claves de firma de actualizaciones están integradas y los metadatos de actualización de RC1 están firmados, así que a RC1 se le puede avisar de la siguiente versión ([#94](https://github.com/smodugno/MyTerm/pull/94)).
- El icono **Trail** en el Dock, el Finder, el menú Inicio y los lanzadores de Linux ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)).
- **Entre bastidores:** un modelo de amenazas para toda la aplicación ([#92](https://github.com/smodugno/MyTerm/pull/92)) y fuzzing de los analizadores del terminal y de ZMODEM en cada ejecución de CI, que encontró un fallo con nombres de archivo ([#85](https://github.com/smodugno/MyTerm/pull/85), [#91](https://github.com/smodugno/MyTerm/pull/91)).

## Corregido

- **Control de flujo SSH.** El motor integrado cerraba un canal cuando un servidor rápido iba más deprisa que una pestaña ocupada. Ahora es el servidor el que espera ([#80](https://github.com/smodugno/MyTerm/pull/80)). Las comprobaciones de frases de contraseña ya no bloquean otras pestañas ([#75](https://github.com/smodugno/MyTerm/pull/75)).
- **Los archivos guardados sobreviven a un fallo en mitad de un guardado**, y un archivo de ajustes dañado se aparta en lugar de perderse ([#73](https://github.com/smodugno/MyTerm/pull/73)).
- Guardar una credencial podía bloquear la ventana en macOS ([#99](https://github.com/smodugno/MyTerm/pull/99)).
- Los diálogos de PROD se pueden usar por completo con el teclado ([#104](https://github.com/smodugno/MyTerm/pull/104)).
- Los paquetes portables de Linux fallaban al arrancar ([#107](https://github.com/smodugno/MyTerm/pull/107)).
- Dos sesiones RDP al mismo host en puertos distintos abren ahora pestañas separadas ([#100](https://github.com/smodugno/MyTerm/pull/100)).

## Problemas conocidos en RC1

Las etiquetas de entorno propias, cambiar u olvidar una contraseña guardada y las correcciones de la protección de pegado en PROD, del cambio de tamaño en RDP, de los archivos grandes por el portapapeles RDP y de los nombres de usuario RDP con espacios llegaron después de RC1. Están en las versiones preliminares más recientes y estarán en RC2. La [siguiente publicación](/news/since-rc1-labels-and-password-changes) los recoge.

## Sin probar todavía

- Los archivos de RC1 en Windows y Linux a mano: de momento la CI los instala y los arranca; la ronda de pruebas manuales se hizo con la compilación anterior a RC1.
- El comando `brew install` en un Mac recién instalado.
- Un aviso de actualización de RC1 a una versión más reciente: hace falta RC2.

¿Algún problema? Cuéntenoslo en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
