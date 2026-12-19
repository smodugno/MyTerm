---
title: MyTerm para Mac ya está firmado y notarizado por Apple; la Microsoft Store llega con RC1
slug: mac-signed-and-notarized
publish: 2026-12-03
kind: announcement
summary: Las compilaciones para Mac ya están firmadas con Developer ID y notarizadas por Apple; macOS las abre sin avisos. La Microsoft Store y Homebrew llegan con RC1.
source: 52271690d222
---

Hasta hoy, todas las descargas de MyTerm para Mac estaban sin firmar, y macOS lo decía: «desarrollador no identificado», o incluso «dañada». Eso cambia ahora. Todo lo que sigue es el estado a 3 de diciembre de 2026.

## Novedades

### Firmado y notarizado en macOS

Las compilaciones para Mac de la rama principal ya están firmadas con el Developer ID de Apple del proyecto, **Developer ID Application: Pavel Stegnii**, y notarizadas por Apple ([#98](https://github.com/smodugno/MyTerm/pull/98)). Comprobamos la primera, la compilación 0bbbf8d, en el registro de compilación: `spctl` indica `source=Notarized Developer ID` tanto para la aplicación como para el .dmg, y el ticket de notarización está grapado (stapled) a ambos. Eso significa que el Mac puede comprobar el ticket sin consultar antes a Apple.

En la práctica, un doble clic abre MyTerm. La primera vez, macOS pregunta una sola vez si se quiere abrir una aplicación descargada de internet, como con cualquier aplicación de fuera de la App Store. Ya no hace falta ir a **Privacidad y seguridad** y pulsar **Abrir igualmente**, ni usar el comando `xattr`. Nuestro artículo [¿Es seguro instalar MyTerm?](/articles/is-MyTerm-safe-to-install) explica cómo comprobar la firma uno mismo en Terminal.

El nuevo icono **Trail** también está en la aplicación: el Dock y el Finder ya lo muestran ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)). La ventana About todavía muestra el icono antiguo; esa corrección está en revisión.

### Homebrew, con RC1

Hay un tap de Homebrew preparado. Cuando se publique v0.1.0-rc.1, este comando instalará las versiones candidatas:

```
brew install --cask smodugno/tap/MyTerm@rc
```

Todavía no funciona: el tap recibe su primer cask con RC1.

### Microsoft Store, con RC1

La cuenta de desarrollador y el nombre en la Store ya están configurados. El trabajo que envía cada versión a la Store desde el pipeline de publicación está en revisión. La primera versión irá a Microsoft junto con RC1. La revisión de Microsoft suele tardar de uno a tres días hábiles. Tras la aprobación, la página en la Store será apps.microsoft.com/detail/9P17PJMVCL8P. Todavía no está publicada, y hoy MyTerm no está en la Store.

Por qué importa la Store: Microsoft firma lo que distribuye, así que una instalación desde la Store no muestra ningún aviso de SmartScreen. Los archivos .msi y .zip de GitHub siguen sin firmar por ahora, así que Windows puede mostrar un aviso con ellos.

## Corregido

- Los mensajes «dañada» y «desarrollador no identificado» en macOS, para las compilaciones a partir de 0bbbf8d.
- El icono en blanco en el Dock con el macOS más reciente ([#88](https://github.com/smodugno/MyTerm/discussions/88)).

## Sin probar todavía

- La firma se comprobó en el registro de compilación, todavía no descargando una versión preliminar en un Mac recién instalado y abriéndola.
- Las compilaciones para Mac son solo para Apple silicon. Todavía no hay compilación para Intel.
- El comando de Homebrew y la página de la Store solo se podrán probar cuando exista RC1.

Cada descarga sigue incluyendo un archivo `SHA256SUMS`, y MyTerm sigue siendo gratuito, sin cuenta y sin telemetría. ¿Alguna pregunta, o todavía aparece un aviso? Cuéntenoslo en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
