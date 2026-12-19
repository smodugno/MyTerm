---
title: Paneles divididos, entrada múltiple y una franja de identidad por panel
slug: split-panes-and-identity-strips
publish: 2026-12-28
summary: Hasta nueve paneles por pestaña sobre una conexión SSH, escribir en todos a la vez sin tocar producción por accidente y una franja en cada panel.
image: assets/crops/split-detail.png
image_alt: Dos paneles zsh locales uno junto a otro, cada uno con su franja de identidad.
image_full: assets/shots1120/terminal-split-dark.png
image_caption: Dos paneles en una pestaña, cada uno con su franja de identidad. Datos de demostración ficticios.
source: 68c0f76f7f5e
---

Los paneles divididos llegaron a MyTerm el 27 de noviembre de 2026 ([05543fd](https://github.com/smodugno/MyTerm/commit/05543fd)), y la forma en que cada panel muestra su identidad se rehízo el 28 de noviembre.

## Dividir

Una pestaña admite hasta nueve paneles, dispuestos en columnas, filas o cuadrícula (Change Split Layout alterna entre ellas).

| Acción | macOS | Windows y Linux |
|---|---|---|
| Dividir a la derecha | ⌘D | Alt+Shift+= |
| Dividir hacia abajo | ⌘⇧D | Alt+Shift+- |
| Panel siguiente / anterior | ⌘] / ⌘[ | desde la paleta de comandos |
| Cerrar el panel con foco | ⌘W | Ctrl+Shift+W |

También se puede hacer clic en un panel para darle el foco. En las pestañas SSH, una división reutiliza la conexión de la pestaña, así que el panel nuevo abre un shell sin un segundo inicio de sesión. Se comprobó contra una máquina virtual de laboratorio con tres paneles.

Cerrar un solo panel activo de una división pide confirmación, igual que cerrar una pestaña con sesiones activas.

## Entrada múltiple

La entrada múltiple (⌘⌥I en macOS, Ctrl+Shift+I en Windows y Linux) escribe a la vez en todos los paneles de la pestaña: teclas, texto del método de entrada y pegados confirmados. Cada panel participante recibe un contorno y una insignia MULTI-INPUT, y una franja permanente indica cuántos paneles participan y tiene un botón Stop.

Los paneles de producción quedan fuera por defecto. Se incluyen con un segundo clic deliberado, y un anillo aparte muestra qué paneles participan, para que no se confunda con el foco del teclado ([cd56c0b](https://github.com/smodugno/MyTerm/commit/cd56c0b)). La entrada múltiple tiene ahora además su propio color en lugar del ámbar de staging, de modo que «escribir en muchos paneles» y «esto es staging» ya no se parecen.

## Una franja por panel

El 28 de noviembre la franja de identidad de cada panel empezó a mostrar su propia placa y banda de entorno ([c281596](https://github.com/smodugno/MyTerm/commit/c281596)). Una pestaña puede tener un panel de staging y otro de producción uno junto a otro. La pestaña muestra el más crítico, y la barra de estado sigue al panel con foco. El panel con foco se marca con una línea de acento en lugar de un recuadro alrededor de todo el panel ([f8488b5](https://github.com/smodugno/MyTerm/commit/f8488b5)). El panel Files y el Commander toman el entorno de su propio panel, no de la pestaña ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

Al comprobarlo apareció un fallo real: con una ruta de carpeta personal larga, la ruta alternativa del socket de control de OpenSSH en la carpeta temporal de macOS superaba el límite de 104 bytes para rutas de socket, y ssh fallaba con «ControlPath too long». Ahora MyTerm prueba rutas candidatas hasta que una cabe, con un `/tmp` de propiedad verificada como último recurso.

## Lo que falta

A 28 de noviembre de 2026 las divisiones son planas: no hay árboles de divisiones anidadas, ni movimiento del foco por dirección, ni cambio de tamaño arrastrando, y las disposiciones no se guardan ni se restauran. Figuran en TERM-004 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
