---
title: En qué punto está MyTerm y cómo ayudar
slug: roadmap-and-contributing
publish: 2027-04-12
summary: La última publicación de la primera serie: qué dice el seguimiento de funciones, cómo es la hoja de ruta hacia la 1.0 y qué contribuciones ayudan más ahora.
source: fd4c57dcd3d4
---

Esta es la vigésima publicación semanal. La serie empezó con la página Hosts y recorrió SSH, archivos, túneles, consolas, registro de sesiones y versiones. Cada publicación describió lo que existía cuando se escribió, el 28 de noviembre de 2026, con los commits que había detrás. Esta da un paso atrás.

## Contar con honestidad

MyTerm sigue cada función prevista en un único archivo legible por máquina, [docs/features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml), que también alimenta las tablas de funciones de este sitio. El 28 de noviembre de 2026 enumeraba 200 funciones:

- 53 parciales: funcionan, pero no se cumplen o no se han verificado todos los criterios de aceptación;
- 1 en curso;
- 146 previstas;
- **ninguna marcada todavía como implementada o verificada.**

Esa última línea es intencionada. En ese archivo, `implemented` significa que la función cumple sus criterios de aceptación, y `verified` exige además pruebas superadas en todas las plataformas a las que se aplica ([ENGINEERING_RULES.md](https://github.com/smodugno/MyTerm/blob/main/docs/ENGINEERING_RULES.md)). La mayor parte de lo que mostraron estas publicaciones es real y utilizable, y sigue siendo parcial según esa medida. No se publica ningún porcentaje de avance más allá de estas cifras.

## El camino hacia la 1.0

La [hoja de ruta](https://github.com/smodugno/MyTerm/blob/main/ROADMAP.md) resume en una línea el alcance de la 1.0. Abarca un terminal rápido sobre GPU y shells locales, SSH con hosts de salto, agente y MFA, seguridad de la identidad del host y SFTP con transferencias verificadas. Después, túneles, consolas serie, 10 000 sesiones con importación desde MobaXterm, PuTTY y OpenSSH, espacios de trabajo, registro de sesiones, resaltado, la paleta de comandos y comprobaciones de actualización firmadas, en macOS, Windows y Linux. Telnet y mosh vienen después, luego RDP integrado, VNC, X11 y FTP/FTPS en la aplicación, y más adelante las herramientas de red y funciones empresariales como un archivo de políticas y una CLI de automatización. La hoja de ruta no promete fechas, y todos los niveles son gratuitos.

Las carencias que nombraron las publicaciones anteriores, como las divisiones anidadas, los archivos de reglas para el coloreado de la salida, el inicio de sesión con gestores de contraseñas, la sesión FTP en la aplicación, el registro de shells de Windows y la firma de código, entran en esos hitos.

## Cómo ayudar

MyTerm es Apache-2.0 y seguirá siendo gratuito: sin edición de pago, sin cuentas y sin telemetría. La [guía para contribuir](https://github.com/smodugno/MyTerm/blob/main/CONTRIBUTING.md) explica qué ayuda más en esta fase:

1. **Informes de fallos y flujos de trabajo reales.** Cómo se trabaja de verdad con 50 pestañas y unos miles de hosts vale más que un deseo de función. Para ello están [GitHub Issues](https://github.com/smodugno/MyTerm/issues) y [Discussions](https://github.com/smodugno/MyTerm/discussions).
2. **Pruebas en Windows y Linux.** La mayoría de las líneas «sin verificar» de estas publicaciones se refieren a esos dos sistemas. Ejecutar una versión preliminar en una máquina limpia y contarlo por escrito cierra carencias reales.
3. **Leer los documentos de diseño** de `docs/` y señalar lo que esté mal.
4. **Código**, firmado bajo el [Developer Certificate of Origin](https://developercertificate.org/), en un pull request con commits convencionales y la CI en verde en los tres sistemas.

Dos reglas importan en cada contribución. Nunca incluir nombres de host, direcciones, credenciales ni salidas de clientes reales: hay que usar datos ficticios, como en todas las capturas de estas publicaciones. Y no afirmar resultados de pruebas, plataformas o benchmarks que no se hayan ejecutado. Para compilar MyTerm por cuenta propia está la [guía de compilación](https://github.com/smodugno/MyTerm/blob/main/docs/BUILD_GUIDE.md). Los problemas de seguridad van por la [política de seguridad](https://github.com/smodugno/MyTerm/blob/main/SECURITY.md), no por una incidencia pública.

Gracias por leer. Las noticias continúan en el [feed Atom](/news.xml), y el registro de desarrollo completo está en la [página de noticias](/news).
