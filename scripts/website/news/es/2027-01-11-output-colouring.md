---
title: Coloreado de la salida: Standard, Rich y un control de contraste
slug: output-colouring
publish: 2027-01-11
summary: MyTerm colorea errores, advertencias y cambios de estado en la salida de texto del terminal. Dos perfiles, severidades syslog de red y colores legibles.
image: assets/crops/highlight-detail.png
image_alt: Registro de un terminal local con errores, advertencias y cambios de estado resaltados.
image_full: assets/shots1120/terminal-highlight-dark.png
image_caption: Coloreado de la salida en un terminal local. Datos de demostración ficticios.
source: fc376a57b5eb
---

Buena parte de lo que leen a diario los ingenieros de redes y de sistemas es texto sin color: syslog, comandos `show`, registros de servicios. MyTerm puede colorear esa salida según su significado. La primera parte llegó el 28 de noviembre de 2026 ([d0bad0f](https://github.com/smodugno/MyTerm/commit/d0bad0f), sobre el motor de reglas de [5391e01](https://github.com/smodugno/MyTerm/commit/5391e01)), y los perfiles llegaron esa misma tarde.

## Qué se colorea y qué no

El interruptor es Settings > Terminal > Highlight output, activado por defecto. Tres reglas evitan que estorbe:

- Solo se toca el texto que el servidor dejó en el color por defecto. Si un programa colorea su propia salida, mandan sus colores.
- No se dibuja nada en programas de pantalla completa (la pantalla alternativa), así que `vim`, `htop` y `less` se ven como siempre.
- Es solo una decoración en pantalla. El texto copiado y los registros de sesión no cambian.

## Dos perfiles

La primera versión marcaba demasiado. Sobre un corpus de 101 líneas de muestra dibujaba unos 160 tramos coloreados por cada 100 líneas. Eso convierte todo en una alarma. El 28 de noviembre las reglas se dividieron en perfiles ([5662d75](https://github.com/smodugno/MyTerm/commit/5662d75), [27d72c6](https://github.com/smodugno/MyTerm/commit/27d72c6)):

- **Standard** (el predeterminado): errores, advertencias, cambios de estado a up o established y marcas de tiempo discretas. 59 tramos por cada 100 líneas sobre el mismo corpus.
- **Rich** (Settings > Terminal > Rich colouring): añade direcciones IPv4 e IPv6, direcciones MAC, nombres de interfaz como `Gi0/1`, `eth0` o `ae1.100`, URL y palabras genéricas de éxito. 150 tramos por cada 100 líneas.

Las palabras rutinarias dejaron de ser alarmas: `idle`, `notice`, `blocked`, `drop`, un `down` suelto y `0 errors` ya no se pintan de rojo.

Para el equipamiento de red, las etiquetas syslog de Cisco y Arista con la forma `%FACILITY-SEVERITY-MNEMONIC` se leen por su severidad: de 0 a 3 son errores, 4 es una advertencia y de 5 a 7 quedan sin color ([90ccea3](https://github.com/smodugno/MyTerm/commit/90ccea3)). El detonante fue ver `%LINK-3-UPDOWN` sin colorear en pantalla.

## El control de contraste

Los colores no son fijos. Cada significado (error, advertencia, éxito, dirección, interfaz, URL) corresponde a uno de los colores ANSI del propio esquema del terminal, de modo que un esquema personalizado sigue siendo coherente. Antes de usar un color, este debe alcanzar un contraste de 4,5:1 con el fondo. Si no lo alcanza, se intercambian las variantes normal y brillante, y si ninguna lo consigue, no se dibuja nada. El texto atenuado, como las marcas de tiempo, se deriva del primer plano y del fondo con 5:1 o más, en lugar de usar el color ANSI 8, que suele ser demasiado oscuro. Los colores resueltos se guardan en caché por paleta, así que un fotograma no calcula nada nuevo.

## Lo que falta

A 28 de noviembre de 2026: cargar un archivo de reglas propio en la aplicación, un interruptor por sesión o por carpeta, conjuntos de reglas para Junos, FortiOS, PAN-OS y Check Point, y un benchmark del tiempo de fotograma. Todo figura como pendiente en TERM-015 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
