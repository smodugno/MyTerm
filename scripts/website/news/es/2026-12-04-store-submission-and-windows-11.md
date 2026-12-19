---
title: MyTerm llega a Microsoft Store y RC5 se estrena en Windows 11
slug: store-submission-and-windows-11
publish: 2026-12-04
kind: announcement
summary: MyTerm 0.1.0-rc.5 se envió a Microsoft Store y espera la revisión. Además probamos RC5 a mano en Windows 11: qué funciona y qué estamos corrigiendo.
source: debced16e6dc
---

El 4 de diciembre de 2026 enviamos [MyTerm 0.1.0-rc.5](/news/release-candidate-5) a Microsoft Store. La revisión de Microsoft (certificación) suele tardar de uno a tres días hábiles; avisaremos cuando la ficha esté publicada. Hasta entonces, use el `.msi` o el `.zip` portable de la [página de descarga](/download).

## Por qué una versión de Store

- **Sin aviso de SmartScreen.** Nuestros archivos para Windows aún no están firmados y Windows advierte sobre el `.msi`; Microsoft firma los paquetes de Store al entregarlos.
- **Actualizaciones por Windows.** Windows instala y actualiza MyTerm como cualquier otra aplicación de Store, y la comprobación de actualizaciones de MyTerm está desactivada. Como toda compilación de MyTerm, es gratuita y no requiere cuenta.
- **La misma aplicación.** La compila la misma CI desde el mismo commit que la versión de GitHub.

Las capturas de la ficha salen de la compilación real para Windows, con hosts inventados y direcciones de documentación:

![La página Hosts en Windows](/assets/news/store-windows/hosts.png)
![Dos paneles de PowerShell lado a lado](/assets/news/store-windows/split.png)
![La paleta de comandos](/assets/news/store-windows/palette.png)
![El tema Light](/assets/news/store-windows/light.png)

## RC5 en Windows 11, probada a mano

RC5 pasó dos rondas de pruebas manuales en nuestro nuevo equipo con Windows 11 Enterprise 24H2.

### Qué funciona

- **Instalación.** El `.msi` descargado en Edge coincide con `SHA256SUMS`. Edge y SmartScreen avisan de que el archivo «isn't commonly downloaded» (se descarga poco) y el editor es desconocido, lo esperable en un archivo sin firmar; Smart App Control no lo bloqueó. **About** muestra 0.1.0-rc.5.
- **Shells locales.** PowerShell y cmd en pestañas, colores, búsqueda en el historial de desplazamiento, Ctrl+Shift+C / Ctrl+Shift+V. Pegar con el botón derecho funciona si lo activa (**Settings › Terminal › Paste with the mouse**; desactivado por defecto).
- **Pestañas y paneles.** Renombrar, duplicar, reordenar, dividir, **Close other tabs**, Ctrl+Shift+T y la paleta de comandos con Ctrl+Shift+P.
- **SSH, SFTP y túneles.** Inicio de sesión con clave, comprobación de la clave de host en la primera conexión (sin más preguntas después), descarga, subida con las opciones de «el archivo ya existe», reenvío de puerto local y proxy SOCKS.
- **Portapapeles por Escritorio remoto.** El texto en cirílico va intacto en ambos sentidos entre Mac y Windows.
- **Temas.** Dark, Light y High contrast; maximizar, restaurar y los diseños de acoplamiento de Windows 11 (Win+Z).
- **Exportación.** La salida del terminal se guarda como texto y como HTML.
- **Memoria.** MyTerm en sí usó unos 15 MB sin pestañas y 149 MB con 30 pestañas de PowerShell, con 0 % de CPU en reposo; el diálogo de salida contó las 30 sesiones.
- **Desinstalación.** **Settings › Apps** quita el programa y conserva sus sesiones guardadas.

El cliente RDP integrado también inició sesión por primera vez en Windows 11 con autenticación a nivel de red (NLA).

### Lo que encontramos y corregimos para RC6

- **Tarjeta de acceso RDP:** Tab no pasaba del campo de usuario al de contraseña; si un servidor exige NLA y no se había escrito contraseña, los campos desaparecían; una credencial guardada podía llamarse «RDP RDP …». Corregido ([#138](https://github.com/smodugno/MyTerm/pull/138)).
- **SSH:** si el archivo de clave de una sesión no existe, MyTerm pide una contraseña sin avisar, en vez de decir que falta el archivo.
- **Panel de archivos:** al renombrar un archivo, Ctrl+A no selecciona el nombre anterior, así que el nuevo se le añade.
- **Barra de título:** en Windows sigue el modo claro u oscuro de Windows, no el tema de MyTerm.

### Aún sin probar

- Actualizar desde la propia aplicación en Windows y el primer inicio con un perfil vacío: en curso.
- Escalado de pantalla al 125 % y al 150 %: no se puede cambiar por Escritorio remoto.
- Narrador más allá de lo básico, y 60 pestañas (el equipo de pruebas tiene 4 GB de memoria).
- Reenvío X11 y Escritorio remoto a otro equipo desde Windows.

¿Ha encontrado algo? Cuéntenoslo en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
