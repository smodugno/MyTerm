---
title: Colores de entorno más sobrios y un tema Light más suave
slug: calmer-colours-and-light-theme
publish: 2027-01-18
summary: Solo producción conserva su etiqueta roja en las listas, staging y lab son más discretos y el tema Light pierde el blanco puro, con pruebas de contraste.
image: assets/crops/hero-hosts-light.png
image_alt: Detalle legible de Hosts en tema claro con búsqueda y tarjetas marcadas PROD y STG.
image_full: assets/shots1120/hosts-light.png
image_caption: La página Hosts en el tema Light. Datos de demostración ficticios.
source: 89d61db96ba7
---

Cuando cada fila de una lista lleva una etiqueta de color, ninguna destaca. El 28 de noviembre de 2026 MyTerm cambió el aspecto de los entornos en las listas y suavizó su tema Light. El color que más importa, el rojo de producción, tiene ahora menos competencia.

## Listas más discretas

El cambio llegó en [b21e3a0](https://github.com/smodugno/MyTerm/commit/b21e3a0). En la barra lateral, en las tarjetas y la vista de lista de Hosts y en la lista de túneles:

- **PROD conserva su placa tintada.** Es el único entorno que lo hace.
- **Staging y lab son un pequeño cuadrado de color más una etiqueta gris**, alineados a la derecha en una sola columna, para que queden en línea en lugar de formar un borde irregular.
- **Solo las tarjetas PROD tienen el borde rojo.** Los resúmenes de grupo muestran producción primero.
- **Una carpeta contraída que contiene producción indica «N prod»**, de modo que no se puede esconder un host de producción plegando su carpeta.
- Una sesión abierta es un pequeño anillo en lugar de un punto verde, y las tarjetas ya no repiten el icono de conexión para SSH.

Las carpetas tienen ahora un icono de carpeta pizarra relleno en la misma columna que los iconos de sesión. Las filas de la barra lateral ocupan todo el ancho, y la columna de direcciones solo aparece cuando la barra lateral mide al menos 320 px.

Donde la seguridad depende de ello, nada cambió: la franja de identidad, la pestaña, la paleta, las confirmaciones y la cabecera del editor de sesiones se ven exactamente igual que antes.

## Un tema Light más suave

El tema Light es alrededor de un 5 % más oscuro, sin superficies de blanco puro y con tarjetas sin borde ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)). El fondo claro del terminal pasó de `#FCFCFA` a `#F0EFEB`, con siete colores ANSI brillantes sustituidos para que sigan leyéndose sobre él ([2396081](https://github.com/smodugno/MyTerm/commit/2396081)).

## El contraste es una prueba, no una promesa

MyTerm tiene los temas Dark, Light, High contrast y Follow system desde el 27 de noviembre ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Los colores son roles asignados por tema en un solo lugar, y una prueba revisa cada tema: 4,5:1 para el texto (7:1 en alto contraste) y 3:1 para los bordes de los controles.

El trabajo nuevo amplió esa prueba a las filas bajo el puntero y seleccionadas, para el texto, las marcas de entorno y las placas. Falla con los colores Light antiguos: la marca de staging en una fila bajo el puntero tenía 2,89:1, por debajo del umbral de 3:1. Pasa con los nuevos. Los pocos pares de colores exentos se nombran en la prueba en lugar de omitirse en silencio. El esquema claro del terminal tiene su propia comprobación de contraste, que además fija el nuevo fondo.

## Lo que falta

A 28 de noviembre de 2026 la función de temas (APP-002 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) está en curso: los colores de acento seleccionados y la importación de esquemas de terminal siguen previstos.
