---
title: Un registro de sesión que avisa cuando falla
slug: session-logging
publish: 2027-03-08
summary: Registros por panel en texto o en bruto, marcas de tiempo, nombres seguros y rotación, una placa LOG en la franja y bloqueo de entrada opcional si falla.
source: d3131f33174b
---

Un registro de sesión solo sirve si uno puede fiarse de que está completo. El peor registro es el que dejó de escribirse en silencio hace una hora. El registro de sesiones de MyTerm llegó el 28 de noviembre de 2026 ([8084000](https://github.com/smodugno/MyTerm/commit/8084000) para el motor de registro, [9d4ab3d](https://github.com/smodugno/MyTerm/commit/9d4ab3d) para la aplicación), y está pensado para no fallar en silencio.

## Activarlo

Pane > «Start or stop logging» (también en la paleta de comandos) registra un panel. Settings > Logging lo activa para cada panel nuevo. Está desactivado por defecto. El registro funciona con shells locales en macOS y Linux, y con sesiones SSH, Telnet y serie.

Los ajustes:

- **Carpeta:** por defecto, la carpeta `logs` dentro de la carpeta de datos de MyTerm.
- **Plantilla del nombre de archivo:** `{folder}/{session}_{date}_{time}.log`, también con `{host}`, `{user}` y `{pid}`. Los caracteres que el sistema operativo no admite pasan a ser `_`, los nombres reservados de Windows se sustituyen, lo que no es ASCII se conserva y ninguna plantilla puede apuntar fuera de la carpeta de registros ([f36583c](https://github.com/smodugno/MyTerm/commit/f36583c) endureció esa regla para Windows).
- **Plain o Raw.** Plain es el texto tal como se vio, con las secuencias de escape eliminadas y los retornos de carro y retrocesos aplicados. Raw es cada byte.
- **Marcas de tiempo** por línea en ISO 8601, en hora local o UTC.
- **Rotación** a un archivo nuevo a partir de 10 MB, 100 MB o 1 GB, siempre al final de una línea, nunca en medio.

## Qué se registra y qué no

Solo se registra lo que el panel **recibe**. No existe ninguna ruta para la entrada, así que una contraseña escrita en un prompt que no la muestra nunca llega al registro. Una prueba comprueba exactamente eso con una contraseña escrita en un prompt `stty -echo`. Los archivos de registro se crean privados (0600, las carpetas 0700) y nunca se escriben a través de un enlace simbólico. El modo demo nunca registra.

## Avisar cuando falla

Mientras se registra, la franja de identidad muestra **LOG**. Si la escritura falla porque el disco está lleno, se deniega el permiso, se eliminó la carpeta o el disco no da abasto, la franja pasa a **LOG FAILED** con Retry y Stop, y aparece una advertencia que permanece hasta que se descarta.

Para el trabajo auditado existe «Lock input if logging fails». Con esta opción activada, nada de lo que se escriba o pegue llega a la sesión hasta que el registro vuelve a funcionar o se detiene, así que no se puede seguir trabajando en un host mientras el registro tiene un hueco.

El terminal nunca espera al disco. La sesión entrega la salida a una cola limitada de 8 MiB, y un hilo aparte la escribe. Si el disco se bloquea tanto que la cola se llena, eso también se notifica como fallo. Una prueba con un asignador que cuenta comprueba que, una vez en marcha, el registro no asigna memoria por cada fragmento.

## Lo que falta

A 28 de noviembre de 2026, los shells locales en Windows todavía no se pueden registrar; el comando lo indica. El registro no se ha comprobado en ejecución en Windows ni en Linux, no se probó un disco lleno real (solo un error inyectado) y todavía no hay un benchmark de rendimiento con salida intensa. Forzar el registro en los paneles de producción existe en el código, pero todavía no hay ningún archivo de políticas que lo active. Estado: TERM-014 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
