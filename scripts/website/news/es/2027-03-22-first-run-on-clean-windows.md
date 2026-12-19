---
title: Primer arranque en un Windows Server limpio y los dos fallos que encontró
slug: first-run-on-clean-windows
publish: 2027-03-22
summary: La primera compilación de MyTerm en un Windows Server 2022 limpio no arrancaba. Por qué la CI no lo vio, cómo se corrigió y qué se ha comprobado después.
source: bfd76180a56d
---

MyTerm se compila para Windows en cada ejecución de la CI. Pero compilar no es lo mismo que ejecutarse en una máquina que nadie ha preparado para desarrollar. El 28 de noviembre de 2026 se copió una versión preliminar sin firmar de la CI a una máquina virtual con un Windows Server 2022 limpio en el laboratorio. Encontró dos fallos de inmediato.

## Fallo 1: «VCRUNTIME140.dll was not found»

La aplicación no arrancaba en absoluto. El ejecutable estaba enlazado con el runtime de C de Microsoft como DLL aparte, y un Windows Server limpio no tiene instalado ese paquete redistribuible.

¿Por qué no lo detectó la CI? La CI ya hacía una comprobación de arranque, `MyTerm --version`, en Windows. Pero los runners de Windows de GitHub traen preinstalado el redistribuible de Visual C++, así que la comprobación pasaba en una máquina que nunca iba a mostrar el problema.

## Fallo 2: una ventana de consola

El segundo fallo era estético, pero molesto. Junto a la aplicación se abría una ventana de consola negra, porque el ejecutable se compilaba como programa de consola.

## La corrección

Ambos se corrigieron el mismo día en [ae3070e](https://github.com/smodugno/MyTerm/commit/ae3070e):

- El runtime de C se enlaza ahora de forma estática en Windows, configurado en `.cargo/config.toml`. Los trabajos de CI y de versión pasan el mismo flag de forma explícita, porque definir `RUSTFLAGS` en un trabajo reemplaza los flags del archivo de configuración.
- Las compilaciones de tipo versión usan el subsistema GUI de Windows, así que no se abre ninguna consola.
- El trabajo de CI de escritorio ahora **falla si `MyTerm.exe` sigue importando `VCRUNTIME140.dll`**. Es una comprobación que no depende de lo que el runner tenga instalado por casualidad.

La versión preliminar defectuosa sigue en GitHub Releases, marcada como rota en un Windows limpio. La corregida es [preview-ae3070e](https://github.com/smodugno/MyTerm/releases/tag/preview-ae3070e), que indica claramente que es una compilación de prueba sin firmar y no una versión.

## Qué se comprobó después

La versión preliminar corregida se ejecutó en la misma máquina virtual ([f8e6b01](https://github.com/smodugno/MyTerm/commit/f8e6b01) recoge el resultado). Windows SmartScreen avisó de un editor desconocido, algo esperable en una compilación sin firmar. MyTerm arrancó en la página Hosts del primer inicio. Una pestaña local de PowerShell funcionó sobre ConPTY, con prompt y entrada operativa.

Eso es todo lo que se verificó en esa máquina. A 28 de noviembre de 2026, SSH y RDP desde la compilación para Windows, el instalador MSI y una máquina Linux limpia **no** se han comprobado a mano. Figuran como pendientes en APP-102 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).

## Convenciones de Windows ya presentes

Parte del trabajo para Windows llegó antes, el 27 de noviembre ([c850b28](https://github.com/smodugno/MyTerm/commit/c850b28)). Los atajos de la aplicación usan Ctrl+Shift para que Ctrl+letra quede para el shell, Alt+1 a 9 cambia de pestaña, y Shift+Insert y Ctrl+Insert pegan y copian. El shell local es PowerShell, y el OpenSSH del sistema se toma de System32. Una prueba analiza cada atajo, después de que un atajo mal definido hiciera fallar la aplicación al arrancar. El selector de shell local también muestra PowerShell 7 y 5, cmd, Git Bash, MSYS2, Cygwin y las distribuciones de WSL ([5c7f4b9](https://github.com/smodugno/MyTerm/commit/5c7f4b9)). En Windows, las sesiones SSH nuevas usan por defecto el motor integrado, porque el OpenSSH incluido no puede compartir una conexión entre paneles.

La lección es sencilla: una comprobación de arranque en la CI demuestra que el binario se ejecuta en un runner de CI, y nada más. La comprobación de verdad es una máquina limpia.
