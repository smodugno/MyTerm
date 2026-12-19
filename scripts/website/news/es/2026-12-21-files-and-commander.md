---
title: Files y el Commander de dos paneles
slug: files-and-commander
publish: 2026-12-21
summary: SFTP por la propia conexión del terminal, transferencias verificadas antes de darse por terminadas y un Commander de dos paneles con teclas de Total Commander.
source: f5ae291d08c0
---

Al abrir una pestaña SSH en MyTerm, el panel Files que la acompaña funciona sobre la misma conexión: sin un segundo inicio de sesión y sin una segunda pregunta sobre la clave de host. Esta publicación explica cómo funciona y qué significa «terminada» para una transferencia.

## Files sobre la conexión de la pestaña

La primera versión llegó el 27 de noviembre de 2026 y usaba el socket de control del OpenSSH del sistema ([6001002](https://github.com/smodugno/MyTerm/commit/6001002)). El 28 de noviembre se sumó el motor SSH integrado, donde SFTP se abre como un canal nuevo en la conexión de la pestaña ([588d0bf](https://github.com/smodugno/MyTerm/commit/588d0bf)). Si ese canal falla, solo Files lo indica y ofrece Reconnect. El terminal sigue funcionando.

Ahora Files también se abre solo. En cuanto el shell de una pestaña SSH está listo, MyTerm prueba SFTP sin hacer ruido. En un servidor Linux o Unix, el panel se abre en la carpeta personal. En un conmutador, un router o un cortafuegos sin SFTP permanece cerrado y sin error. Si se abre a mano en ese caso, indica «This device has no SFTP». View > «Open Files automatically» desactiva este comportamiento.

El panel está ligado a un host y a una identidad explícitos. Nunca deduce dónde se está a partir del texto del prompt.

## Qué significa una transferencia terminada

Una transferencia solo se da por terminada después de comprobarla ([b58a6f4](https://github.com/smodugno/MyTerm/commit/b58a6f4), [f7290fc](https://github.com/smodugno/MyTerm/commit/f7290fc)):

1. Los datos van a un archivo temporal nuevo, aleatorio y oculto junto al destino. Nunca se escribe en un archivo existente.
2. Se comprueban el tamaño y la fecha de modificación. La verificación SHA-256 está activada por defecto: ejecuta `sha256sum` o `shasum` por la misma conexión, con la ruta en stdin y nunca en la línea de comandos.
3. Solo entonces el archivo pasa a su sitio. Un nombre nuevo no puede sobrescribir un archivo que haya aparecido entretanto, y un reemplazo conserva los permisos del archivo anterior.

Si el destino existe, una tarjeta nombra el host y la ruta completa con el tamaño y la fecha de ambos lados. Ofrece Skip, Rename, Newer only y Overwrite, con «apply to all» para el lote ([101c56d](https://github.com/smodugno/MyTerm/commit/101c56d)). Las carpetas se copian con todo su contenido, los enlaces nunca se siguen y el recorrido se detiene en 100 000 elementos o 64 niveles, y lo dice ([170bbf8](https://github.com/smodugno/MyTerm/commit/170bbf8)).

## El Commander

El 28 de noviembre llegó Tools > «Open in Commander» ([f6e63d2](https://github.com/smodugno/MyTerm/commit/f6e63d2)). Abre una pestaña con este equipo a la izquierda y el servidor a la derecha, sobre la conexión existente de la pestaña SSH. Las teclas son las de Total Commander: Tab cambia de panel, F5 copia, F6 mueve, F7 crea una carpeta, F8 borra y F2 renombra. También se pueden arrastrar archivos entre paneles.

Cada copia, movimiento y borrado muestra una tarjeta que nombra ambos lados, y en producción exige una segunda pulsación. Un movimiento elimina cada original solo después de verificar su copia. Un borrado local va a la Papelera en macOS 15 y posteriores, y en Linux cuando `gio` está instalado. En los demás casos la tarjeta advierte de que el borrado es permanente. Files y el Commander comparten una cola de transferencias, y cada uno toma el entorno de su propio panel ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

## Límites

A 28 de noviembre de 2026, SFTP en Windows necesita el motor integrado, y nadie ha revisado todavía el Commander a simple vista en Windows ni en Linux. Las funciones de transferencia figuran como parciales (SFTP-001, SFTP-005 y XFER-002 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)).
