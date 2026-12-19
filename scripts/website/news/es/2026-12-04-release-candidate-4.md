---
title: MyTerm 0.1.0-rc.4: decenas de pestañas sin «Too many open files» y Open all de cuatro en cuatro
slug: release-candidate-4
publish: 2026-12-04
kind: announcement
summary: RC4 sube el límite de archivos abiertos: decenas de pestañas ya no fallan con «Too many open files» y Open all inicia sesión de verdad en cuatro hosts a la vez.
source: 9892a38e69b1
---

[MyTerm v0.1.0-rc.4](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4) se publicó en GitHub el 4 de diciembre de 2026. Corrige los dos problemas conocidos de [RC3](/news/release-candidate-3), ambos encontrados en las pruebas manuales de RC3 en macOS, y no cambia nada más. Sigue siendo una versión preliminar: todavía no hay ninguna versión estable.

## Descarga y comprobación

En la [página de la versión](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4): `.dmg` y `.zip` para los Mac con Apple silicon, `.msi` y `.zip` portable para Windows x64, `.deb`, `.rpm`, AppImage y `.tar.gz` para Linux x64. La aplicación para Mac está firmada y notarizada por Apple; los archivos de Windows y Linux todavía no tienen firma de código, así que Windows SmartScreen muestra una advertencia. Conviene comprobar cada archivo con `SHA256SUMS` ([cómo](/articles/is-MyTerm-safe-to-install)).

## Corregido

### Decenas de pestañas sin «Too many open files»

Con 47 pestañas abiertas (30 sesiones SSH de **Open all** y 17 shells locales), el siguiente shell local fallaba con «Too many open files (os error 24)», y volvía a fallar al reintentarlo. Una aplicación de Mac iniciada desde el Finder o el Dock recibe un límite flexible (soft limit) de 256 archivos abiertos, y MyTerm nunca lo elevaba, mientras que cada pestaña de terminal ocupa unos cuantos descriptores de archivo. Ahora MyTerm eleva su propio límite flexible al arrancar, hasta el límite estricto (hard limit) pero como máximo a 10 240, en macOS y Linux. Nunca reduce el límite, y el arranque nunca falla por su causa. Windows no tiene un límite así ([#129](https://github.com/smodugno/MyTerm/pull/129)).

### Open all inicia sesión en cuatro hosts a la vez

**Open all** en una carpeta de 12 hosts indicaba cuatro conectando y ocho en espera, pero el servidor veía las 12 conexiones antes de que se escribiera ninguna contraseña. Cuando una contraseña fallaba una y otra vez, nada se detenía. Ir de cuatro en cuatro importa en las redes reales: OpenSSH empieza a rechazar las conexiones sin autenticar que superan su ajuste `MaxStartups`, y una contraseña incorrecta probada en muchos hosts puede bloquear una cuenta. Ahora una pestaña conserva su plaza hasta que termina su inicio de sesión: con éxito, fallido, sin intentos restantes, desconectada o cerrada. Una solicitud de contraseña que sigue abierta también conserva la plaza. Un inicio de sesión fallido pone en pausa el resto, con **Resume** y **Cancel the rest**, aunque se haya cerrado esa barra. Las sesiones PROD nunca entran en la cola ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Mejorado

- Cada pestaña de terminal usa un descriptor de archivo menos: 4 en lugar de 5 en macOS, medido con una prueba ([#129](https://github.com/smodugno/MyTerm/pull/129)).
- Si aun así se alcanza el límite, el mensaje lo indica junto con el número de terminales abiertos y sugiere cerrar pestañas.
- Un **Open all** en pausa sin nada en curso detiene su temporizador, así que una ventana inactiva no hace ningún trabajo ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Novedades

- `MyTerm_DEBUG_FDS=1` muestra el límite de archivos abiertos antes y después de elevarlo, para los informes de errores.

## Sin probar todavía

- Ambas correcciones tienen pruebas de regresión: una baja el límite a 256 y luego abre 70 sesiones de terminal locales; la otra cuenta las conexiones aceptadas en un laboratorio simulado y, con el código antiguo, falla con 12 en lugar de 4.
- Aún no se ha repetido a mano: la aplicación firmada iniciada desde el Finder con 47 pestañas reales o más, y **Open all** contra un servidor SSH real con una contraseña incorrecta.
- Windows y Linux: solo CI para estas correcciones.

¿Trabaja con inventarios grandes? Consulte nuestra guía para [gestionar muchas sesiones SSH](/docs/guides/manage-many-ssh-sessions) y cuéntenos lo que encuentre en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
