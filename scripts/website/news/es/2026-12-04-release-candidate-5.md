---
title: MyTerm 0.1.0-rc.5: atajos con Shift en Windows y Linux, comandos enteros en los registros de sesión y una comprobación de actualizaciones que encuentra el siguiente RC
slug: release-candidate-5
publish: 2026-12-04
kind: announcement
summary: RC5 corrige los atajos con Shift en Windows y Linux, los comandos largos en registros de texto y las actualizaciones. RC1 a RC4 no ven RC5: descárguelo.
source: 45a379546f85
---

[MyTerm v0.1.0-rc.5](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5) se publicó en GitHub el 4 de diciembre de 2026. Corrige lo que encontraron las pruebas de [RC4](/news/release-candidate-4) en Linux: atajos de teclado, registros de sesión en texto y la comprobación de actualizaciones. Sigue siendo una versión preliminar; todavía no hay versión estable.

## ¿Usa RC1 a RC4? Consiga RC5 una vez a mano

Con la configuración predeterminada, RC1 a RC4 no se enteran de que existe RC5: todas las versiones de MyTerm hasta ahora son preliminares, y estas solo las buscan si **Include preview builds** está activado, y por defecto no lo estaba. Descargue RC5 una vez desde la [página de descarga](/download), o abra **Help › Updates…**, active **Include preview builds** y pulse **Check now**. A partir de RC5, las versiones candidatas encuentran por sí mismas las más nuevas.

## Descarga y comprobación

En la [página de la versión](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5): `.dmg` y `.zip` para Mac con Apple silicon, `.msi` y `.zip` portátil para Windows x64, `.deb`, `.rpm`, AppImage y `.tar.gz` para Linux x64. La app de Mac está firmada y notarizada por Apple; los archivos de Windows y Linux aún no tienen firma de código, por eso Windows SmartScreen avisa. Compruebe cada archivo con `SHA256SUMS` ([cómo](/articles/is-MyTerm-safe-to-install)). En Mac, `brew install --cask smodugno/tap/MyTerm@rc` también instala RC5.

## Corregido

### Atajos con Shift en Windows y Linux

**Ctrl+Shift+,** escribía `<` en la shell en lugar de abrir los ajustes, y **Alt+Shift+=** y **Alt+Shift+-** no dividían el panel. Windows y Linux informan de Shift con una tecla de puntuación como el carácter ya transformado y sin Shift, así que estos atajos nunca coincidían. Ahora coinciden también con esa forma, y la shell ya no recibe el carácter. macOS no cambia ([#133](https://github.com/smodugno/MyTerm/pull/133)).

### Comandos largos en los registros de sesión en texto

Un comando más ancho que el panel se guardaba desordenado, con su final escrito sobre el prompt: el registro no conocía el ancho del panel. Ahora el registro sigue el ancho en cada cambio de tamaño y reproduce la edición de la línea como la muestra la pantalla: un comando partido en varias filas es una sola línea en el registro. Probado con sesiones grabadas de bash y zsh ([#135](https://github.com/smodugno/MyTerm/pull/135)).

### La comprobación de actualizaciones

- Una versión candidata busca ahora por defecto versiones candidatas más nuevas. Las versiones estables siguen recibiendo solo versiones estables; su propia elección y la política del administrador siguen mandando.
- Entre las versiones firmadas se elige la más alta, no la primera que lista GitHub.
- En Linux, una copia del `.tar.gz` en un equipo que también tiene el `.deb` instalado ya no se toma por la instalación del `.deb` ([#136](https://github.com/smodugno/MyTerm/pull/136)).

## Mejorado

- Los registros de texto en modo **New file** reciben ahora las líneas de cabecera y pie con la sesión, el host y la hora. **Settings › Logging › Header and footer lines** viene activado por defecto, también en los ajustes ya guardados. Los registros Raw no cambian ([#135](https://github.com/smodugno/MyTerm/pull/135)).

## Problemas conocidos

- Donde Alt+Shift cambia la distribución del teclado, los atajos con Alt y Shift no se pueden teclear: el sistema los captura antes. Use el menú de la pestaña, el menú **Pane** o la paleta de comandos (BUG-048, abierto).
- Las nuevas formas usan los caracteres de la distribución de EE. UU.; en una distribución alemana, por ejemplo, Ctrl+Shift+, sigue sin abrir los ajustes.

## Sin probar todavía

- Windows 11 a mano: la máquina del laboratorio aún se está preparando. En Windows estas correcciones solo se comprueban en CI; la corrección de actualizaciones se comprobó en vivo en Linux.
- Instalar una actualización desde la propia app.
- Distribuciones de teclado distintas de la de EE. UU., y Wayland: los atajos de Linux se comprobaron bajo X11 con teclas simuladas.
- Registros de una sesión SSH real y una nueva prueba a mano de estas correcciones en macOS.

¿Ha encontrado algo? Cuéntenoslo en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
