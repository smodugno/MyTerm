---
title: RDP en una pestaña: la primera compilación experimental
slug: rdp-in-a-tab
publish: 2026-11-28
kind: announcement
summary: MyTerm ya puede mostrar un escritorio de Windows en su propia pestaña, junto a las sesiones SSH. Experimental y desactivado por defecto: cómo funciona.
source: e29a2f39fafd
---

Hasta ahora una sesión RDP se abría en el cliente del sistema (Windows App en macOS, `mstsc` en Windows, FreeRDP o Remmina en Linux), y eso sigue siendo lo predeterminado. Ahora el escritorio remoto también puede abrirse **dentro de una pestaña de MyTerm**, con la misma franja de identidad y las mismas reglas de teclado que un panel SSH.

Es experimental. Se activa en **Settings → Remote desktop → "Open RDP sessions in a tab"**, o por sesión con **"Open in: MyTerm tab"** en el editor de sesiones.

## Cómo funciona

El protocolo lo gestiona [IronRDP](https://github.com/Devolutions/IronRDP), una implementación de código abierto en Rust, en un **proceso auxiliar independiente para cada pestaña** ([9c6d93e](https://github.com/smodugno/MyTerm/commit/9c6d93e), [13243c1](https://github.com/smodugno/MyTerm/commit/13243c1)). Si un servidor hace fallar ese proceso, solo se pierde esa pestaña. Todo lo que informa el proceso se trata como no confiable, y este termina al cerrarse MyTerm.

Solo se redibujan las partes que cambian, nada mientras la pestaña está oculta, y el escritorio sigue el tamaño de la ventana si el servidor lo permite. Un clic le da el teclado; ⌘; (macOS) o Ctrl+Shift+Space lo devuelven. **Ctrl+Alt+Del** y **Disconnect** están en la franja.

## Primero el certificado, después la contraseña

- MyTerm comprueba él mismo el certificado del servidor, con el verificador del cliente FTPS. En la primera conexión se ven el certificado, su huella SHA-256 y por qué no es de confianza, y **todavía no se ha enviado nada**. Se confía en él para ese host y puerto, y queda fijado. Si después cambia, la conexión se detiene sin excepciones, aunque el nuevo lo firme una autoridad de confianza.
- **La contraseña solo se lee tras aceptar el certificado**, una vez por conexión y solo dentro de Network Level Authentication (NLA).
- NLA es obligatoria por defecto. Una sesión puede permitir explícitamente TLS sin NLA, y entonces **no se envía ninguna contraseña**: se inicia sesión en la pantalla de Windows. El antiguo modo «Standard RDP Security» no se ofrece nunca.
- **"Remember this password in the keychain"** está desactivado por defecto. Si se marca, la contraseña se guarda tras un inicio de sesión NLA correcto, como credencial solo para ese host. Si el servidor rechaza luego una contraseña guardada, MyTerm vuelve a preguntar; nunca reintenta solo, así que una contraseña caducada no bloquea una cuenta.
- En producción, Connect requiere una segunda pulsación.

Antes hubo dos rondas de correcciones de seguridad ([a958f58](https://github.com/smodugno/MyTerm/commit/a958f58), [7794d4e](https://github.com/smodugno/MyTerm/commit/7794d4e)): se rechazan los bytes enviados en claro antes del cifrado, y una contraseña solo puede llegar a la conexión que la pidió.

## Qué se probó

- En la CI con cada cambio: contra un servidor **xrdp** real en Linux y contra servidores falsos que intentan rebajar la seguridad.
- A mano el 28 de noviembre de 2026: desde macOS a **Windows Server 2022** con NLA. Funcionaron la tarjeta del certificado, el escritorio, el ratón, el teclado, el cambio de tamaño, Ctrl+Alt+Del y Disconnect. Aparecieron dos fallos de teclado que se están corrigiendo: el texto escrito sin tecla física (dictado, algunas herramientas de escritura automática) llegaba como otra letra, y se perdía una tecla en ráfagas rápidas.
- Sin probar: la pestaña en Windows y Linux, y el coste por fotograma con mucha actividad.

## Lo que aún falta

Portapapeles, unidades e impresoras compartidas, audio, varios monitores, RD Gateway, reconexión automática y RDP por túnel SSH en la pestaña (una sesión tunelizada se abre de momento en el cliente del sistema). Los paquetes `.deb`, `.rpm`, AppImage y `.msi` recibirán el proceso auxiliar después; hasta entonces ofrecen el cliente del sistema.

¿Ya se ha probado? Cuéntenos qué funcionó en una [incidencia](https://github.com/smodugno/MyTerm/issues).
