---
title: Las credenciales viven en el llavero del sistema operativo, en ningún otro sitio
slug: credentials-and-keychain
publish: 2027-01-25
summary: Credenciales con nombre guardadas solo en Llavero, Administrador de credenciales o Secret Service, reglas estrictas de envío y CLI de gestores de contraseñas.
source: ee3c5684a803
---

Un terminal que guarda contraseñas debe responder dos preguntas: dónde las guarda y cuándo pueden salir. Las respuestas de MyTerm llegaron el 27 de noviembre de 2026.

## Dónde: el almacén de secretos del sistema, sin alternativa

El crate del vault ([033d0b0](https://github.com/smodugno/MyTerm/commit/033d0b0)) guarda los secretos en el Llavero de macOS (como elementos que no se sincronizan), en el Administrador de credenciales de Windows o en el Secret Service de Linux. No hay alternativa en archivo en ningún sistema operativo. Si en un escritorio Linux no hay servicio de secretos, MyTerm indica que el almacén no está disponible y no guarda nada. En memoria, un secreto se pone a cero al liberarse y se oculta en la salida de depuración. La decisión está documentada en [ADR-0003](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0003-vault-keychain.md).

Una credencial tiene un nombre, un usuario y un **ámbito de hosts**: los hosts para los que se puede usar. El ámbito se guarda dentro del propio registro del llavero; el archivo de ajustes en texto plano solo conserva un índice de nombres. La pestaña Credentials añade, modifica y elimina credenciales y cuenta cuántas sesiones usa cada una. Los secretos se escriben en campos enmascarados que se vacían tras usarse y no vuelven a mostrarse ([7285d3c](https://github.com/smodugno/MyTerm/commit/7285d3c)). En el editor de sesiones, «Sign in with» elige claves SSH y agente o una credencial con nombre.

## Cuándo: contraseñas guardadas al iniciar sesión

En las pestañas que usan el motor SSH integrado, una contraseña guardada solo se envía automáticamente si se cumple todo esto ([c767083](https://github.com/smodugno/MyTerm/commit/c767083)):

- es la petición de contraseña del propio host de destino, nunca la de un host de salto ni una pregunta keyboard-interactive;
- el host, el puerto y el usuario coinciden con el ámbito de la credencial;
- la clave de host ya es conocida, de modo que la primera conexión a una clave nueva nunca recibe una contraseña guardada;
- todavía no se ha enviado en esta conexión.

Si el servidor la rechaza, la credencial se marca como rechazada y no se vuelve a enviar. Aparece la tarjeta de contraseña normal con una nota de que la contraseña guardada fue rechazada. Las credenciales marcadas «Confirm before use» preguntan antes dentro del panel.

## Gestores de contraseñas

Una credencial también puede apuntar a 1Password (una referencia `op://`), Bitwarden (un id de elemento, con una sesión `bw unlock` existente) o KeePassXC (un archivo `.kdbx` y una entrada). MyTerm nunca pide la contraseña maestra de un gestor de contraseñas. La contraseña de la base de datos de KeePassXC solo llega a `keepassxc-cli` por su entrada estándar ([b6ad532](https://github.com/smodugno/MyTerm/commit/b6ad532)).

La CLI del fabricante se trata como algo que podría cambiarse a escondidas ([b823ba1](https://github.com/smodugno/MyTerm/commit/b823ba1)). Su archivo y sus carpetas deben pertenecer al usuario o a root y no deben poder ser escritos por otros. Su identidad se fija y se muestra una vez para confirmarla, y cualquier cambio bloquea la siguiente ejecución. Se ejecuta con un entorno mínimo, fuera del hilo de la interfaz y con un tiempo límite. Los secretos se obtienen solo cuando hacen falta, nunca se guardan en caché, y un fallo nunca recurre a otro secreto. El botón Test dice únicamente «OK, a secret was received».

## Estado real

A 28 de noviembre de 2026: las credenciales de gestores de contraseñas todavía no se usan al iniciar sesión, y la aplicación lo dice. No se han probado contra las CLI reales y están desactivadas en Windows. Los almacenes de secretos de Windows y Linux se compilan en la CI, pero aún no se han comprobado en un escritorio real. Véanse VAULT-001, VAULT-101 y VAULT-102 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
