---
title: MyTerm 0.1.0-rc.3: reconexiones más seguras en PROD y un editor de sesiones solo con teclado
slug: release-candidate-3
publish: 2026-12-04
kind: announcement
summary: RC3: reconectar en PROD exige dos pulsaciones, Tab llega a cada campo del editor de sesiones, tarjetas de conflicto más claras y colores con más contraste.
source: 232b734bf2ec
---

[MyTerm v0.1.0-rc.3](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3) se publicó en GitHub el 4 de diciembre de 2026, justo después de [RC2](/news/release-candidate-2). Corrige lo que encontraron las pruebas manuales de RC1 y RC2 en macOS, sobre todo en los puntos donde un descuido sale más caro: las sesiones de producción y el teclado. Sigue siendo una versión preliminar, y es la versión candidata más reciente.

## Descarga y comprobación

En la [página de la versión](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3): `.dmg` y `.zip` para los Mac con Apple silicon, `.msi` y `.zip` portable para Windows x64, `.deb`, `.rpm`, AppImage y `.tar.gz` para Linux x64. La aplicación para Mac está firmada y notarizada por Apple; los archivos de Windows y Linux todavía no tienen firma de código. Conviene comprobar cada archivo con `SHA256SUMS` ([cómo](/articles/is-MyTerm-safe-to-install)).

## Corregido

### Reconectar en PROD exige dos pulsaciones

Tras una conexión caída, una sola pulsación de **R** o un solo clic en **Reconnect** volvía a conectar una sesión PROD. Ahora la primera pulsación arma la reconexión y la barra indica «PROD: press R again or click Reconnect». **Enter** por sí solo nunca reconecta PROD, y **Esc** la desarma. Las demás sesiones siguen reconectando con una sola pulsación ([#124](https://github.com/smodugno/MyTerm/pull/124)). Una pestaña PROD en frío de un espacio de trabajo ahora solo alterna con **Tab** entre su tarjeta y **Connect**.

### Tab llega a cada campo del editor de sesiones

En **New session**, Tab se saltaba el nombre de usuario y el puerto y después daba vueltas por los chips de entorno, así que no se podía crear una sesión sin el ratón. Ahora Tab sigue el orden de la pantalla, y las flechas eligen dentro de un grupo de chips ([#128](https://github.com/smodugno/MyTerm/pull/128)).

### Las tarjetas de conflicto de archivos dicen dónde, y Esc funciona

Cuando una descarga o una subida se encuentra con un archivo existente, la tarjeta nombra `user@host:port`, muestra el nombre de archivo completo y solo acorta la carpeta. **Esc** responde con el botón seguro (Skip, o Cancel al borrar). Los caracteres de control y bidireccionales de los nombres remotos se muestran, no se interpretan, así que un nombre manipulado no puede disfrazarse ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Quitar la marca PROD pide una confirmación visible

El segundo Save era intencionado, pero fácil de pasar por alto. Los botones dicen ahora **Confirm save** y **Confirm & connect** ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Cerrar un shell local ocupado vuelve a preguntar

RC2 podía cerrar sin preguntar un shell que estaba ejecutando un programa. Corregido ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Novedades

- **Reopen closed tab** en el menú de la pestaña, para las diez últimas pestañas, y un resumen antes de que una importación escriba nada ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Mejorado

- **Alto contraste:** todos los colores del terminal alcanzan al menos 7:1; **renombrar con F2** se puede deshacer ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- Las comprobaciones de publicación de los paquetes ya no pueden darse por buenas por accidente ([#121](https://github.com/smodugno/MyTerm/pull/121)).

## Problemas conocidos en RC3

- **Open all** en una carpeta iniciaba todas las conexiones a la vez en lugar de cuatro en cuatro, y una contraseña agotada no ponía en pausa el resto ([#130](https://github.com/smodugno/MyTerm/pull/130)).
- Con unas 47 pestañas abiertas en macOS, una pestaña nueva podía fallar con «Too many open files» ([#129](https://github.com/smodugno/MyTerm/pull/129)).

Ambas correcciones están fusionadas y en las [versiones preliminares](https://github.com/smodugno/MyTerm/releases), y estarán en la próxima versión candidata.

## Probado y sin probar todavía

- Probado a mano: RC3 en macOS (esa prueba encontró los problemas conocidos) y el `.deb` de RC3 en Ubuntu 26.04 con X11: terminal, portapapeles, escritura en cirílico, escalado 2×, tema oscuro.
- Las correcciones de arriba tienen pruebas automatizadas; la tarjeta de conflicto todavía no se ha probado con un servidor SFTP real.
- Sin probar a mano: Windows (solo CI), Wayland, Mac con Intel.

¿Gestiona muchas sesiones SSH? Nuestra [guía](/docs/guides/manage-many-ssh-sessions) trata las carpetas y los entornos. Cuéntenos lo que encuentre en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
