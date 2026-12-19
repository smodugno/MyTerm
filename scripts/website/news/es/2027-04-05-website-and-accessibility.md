---
title: El sitio web y la accesibilidad en la aplicación y en el sitio
slug: website-and-accessibility
publish: 2027-04-05
summary: Cómo está hecho MyTerm.org (estático, CSP estricta, Google Analytics) y qué hace MyTerm hoy por el teclado y el contraste, incluido lo que falta.
image: assets/crops/hosts-theme-high-contrast.png
image_alt: Tarjetas de hosts en el tema de alto contraste con etiquetas de entorno.
image_full: assets/shots1120/hosts-high-contrast.png
image_caption: Tarjetas de hosts en el tema High contrast. Datos de demostración ficticios.
source: e8a93d3157e4
---

Este sitio se publicó el 28 de noviembre de 2026 ([b10c857](https://github.com/smodugno/MyTerm/commit/b10c857)). Sigue las mismas reglas que la aplicación: nada oculto y nada afirmado que no esté en el repositorio.

## Cómo está hecho el sitio

El sitio es HTML y CSS sencillos, servido por Cloudflare Pages, con unos pocos scripts pequeños propios: uno rellena los botones de descarga desde la API de GitHub Releases, otro abre las capturas en un visor y otro carga Google Analytics. No hay fuentes web ni frameworks. Google Tag Manager y Google Analytics cuentan las visitas en todas las páginas, con cookies, salvo que se desactive en la [página de privacidad](/privacy#analytics) o que el navegador envíe Global Privacy Control; las funciones publicitarias están desactivadas. La única otra petición a otro sitio es la lista de versiones de `api.github.com` en las páginas de descarga y de versiones. Las cabeceras de respuesta fijan una Content Security Policy estricta (`default-src 'none'`; scripts, estilos e imágenes de este sitio más los scripts de etiquetas y de analítica de Google, sin scripts en línea). La página de privacidad dice exactamente eso.

Unas pocas reglas lo mantienen honesto ([680e9db](https://github.com/smodugno/MyTerm/commit/680e9db)):

- Una sola frase describe el estado de las versiones en todas partes. El 28 de noviembre era «todavía no hay ninguna versión firmada»; desde el 3 de diciembre nombra la primera versión candidata y dice qué compilaciones están firmadas. Las versiones preliminares se etiquetan como compilaciones de prueba, nunca como descargas de una versión.
- Las tablas de funciones salen de `docs/features.toml`, y el registro de cambios de `CHANGELOG.md`.
- Las páginas llevan una línea fechada de «última actualización».
- El registro de desarrollo se genera a partir del historial de git, con un enlace a cada commit.

## Accesibilidad en el sitio

El rediseño del 28 de noviembre ([64b9ce2](https://github.com/smodugno/MyTerm/commit/64b9ce2)) hizo legibles las capturas. Las ventanas completas se muestran a 1:1 y los recortes a tamaño natural, y cada imagen se abre en un visor manejable con el teclado. Sin JavaScript es un enlace al PNG. El texto principal mide 17 px con líneas de unos 68 caracteres. Hay un enlace para saltar al contenido, el tema claro equivale al oscuro, el menú móvil es un elemento de despliegue nativo y nada se desplaza en horizontal a 375 px de ancho. Los enlaces del pie tienen áreas de 24 px, y lo que no se puede usar es texto, no botones falsos.

## Accesibilidad en la aplicación

- **Teclado primero.** Desde el 27 de noviembre, Tab y Mayús+Tab recorren botones, pestañas, tarjetas de hosts y filas de menú con un anillo de foco visible, y Enter o la barra espaciadora pulsan el control con foco ([32aad5e](https://github.com/smodugno/MyTerm/commit/32aad5e)). Los campos de texto muestran el anillo solo si el foco llegó por teclado.
- **El contraste se prueba.** Una prueba revisa cada tema: 4,5:1 para el texto, 7:1 en High contrast y 3:1 para los bordes de los controles ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Desde el 28 de noviembre la prueba cubre también las filas bajo el puntero y seleccionadas ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)).
- **Un tamaño mínimo de letra.** El texto de 10 px desapareció: las etiquetas y las teclas miden al menos 11 px (12 px en Windows), y las indicaciones y los pies 12 px ([ea245c4](https://github.com/smodugno/MyTerm/commit/ea245c4)).
- **Palabras, no solo color.** PROD, Telnet «not encrypted», LOG FAILED y «Connect to PROD» se escriben con letras, de modo que no dependen de distinguir el rojo del verde.

## Lo que falta

A 28 de noviembre de 2026, el soporte de lectores de pantalla para la salida del terminal está **previsto** (TERM-013 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) y no se ha probado con VoiceOver, NVDA ni Orca. El tratamiento del movimiento reducido y los colores de acento seleccionados también siguen pendientes. Para quien use tecnología de asistencia, contar qué falla es una de las contribuciones más útiles.
