---
title: RDP y VNC: una pestaña RDP integrada por defecto, el cliente del sistema si se elige
slug: rdp-and-vnc
publish: 2027-03-15
summary: Las sesiones RDP se abren por defecto en una pestaña de MyTerm, con portapapeles y certificado fijado. VNC, y RDP si se prefiere, en el cliente del sistema.
source: 48e5c561b919
---

Quien administra servidores rara vez administra solo Linux. MyTerm guarda las sesiones RDP y VNC junto a las SSH. Desde el 2 de diciembre de 2026 una sesión RDP se abre por defecto **dentro de una pestaña de MyTerm**, así que un Mac no necesita ninguna aplicación de Microsoft ([#93](https://github.com/smodugno/MyTerm/pull/93)). El cliente propio del sistema sigue a un ajuste de distancia. Esta publicación describe el estado en RC1, el 3 de diciembre de 2026, más las correcciones que llegaron después.

## RDP en una pestaña, lo predeterminado

La pestaña muestra el escritorio remoto con la misma franja de identidad y las mismas reglas de teclado que un panel SSH ([primera publicación](/news/rdp-in-a-tab)).

- El protocolo lo gestiona [IronRDP](https://github.com/Devolutions/IronRDP) en un proceso auxiliar independiente por pestaña, de modo que un servidor problemático cuesta una sola pestaña.
- MyTerm comprueba él mismo el certificado del servidor. En la primera conexión se ven el certificado y su huella digital SHA-256 antes de enviar nada; después queda fijado, y un certificado cambiado detiene la conexión sin excepciones.
- Windows inicia sesión con Network Level Authentication (NLA). Los servidores sin NLA, como xrdp, también funcionan: la primera vez, una tarjeta pregunta antes de enviar una contraseña solo sobre TLS. La antigua Standard RDP Security no se ofrece nunca ([#28](https://github.com/smodugno/MyTerm/pull/28)).
- Se admite el pipeline gráfico que usan los servidores Windows y GNOME más recientes, con recurso a los gráficos de mapa de bits clásicos. H.264 no está incluido en la compilación.
- El texto y los archivos van en ambos sentidos por el portapapeles ([#74](https://github.com/smodugno/MyTerm/pull/74)); desde RC1, los archivos grandes muestran el progreso o explican por qué fallaron ([#103](https://github.com/smodugno/MyTerm/pull/103)).
- Dos sesiones al mismo host en puertos distintos tienen pestañas separadas ([#100](https://github.com/smodugno/MyTerm/pull/100)). Después de RC1, el escritorio también se redibuja tras cambiar de tamaño ([#97](https://github.com/smodugno/MyTerm/pull/97)) y los nombres de usuario con espacios funcionan ([#117](https://github.com/smodugno/MyTerm/pull/117)).

Probado a mano desde macOS contra Windows Server 2022, y en la CI contra xrdp, cambios de tamaño incluidos. Todavía no disponible: uso compartido de unidades e impresoras, audio, varios monitores, RD Gateway y reconexión automática.

## El cliente del sistema, si se elige

**Settings → Remote desktop → RDP client** cambia entre Built-in y System app, y cada sesión tiene su propia opción **Open in**. Una sesión a través de un túnel SSH usa siempre el cliente del sistema, porque la pestaña todavía no puede usar un túnel. VNC se abre siempre en el visor del sistema; todavía no hay VNC integrado.

| | RDP | VNC |
|---|---|---|
| macOS | Windows App mediante un archivo `.rdp` temporal; FreeRDP de Homebrew si no hay ninguna aplicación de Microsoft instalada | Compartir Pantalla (`vnc://`) |
| Windows | `mstsc.exe` | TigerVNC, RealVNC, TightVNC o UltraVNC |
| Linux | Remmina o FreeRDP | `vncviewer` o Remmina |

Si se elige la aplicación del sistema pero no hay ninguna instalada, una sesión RDP directa se abre en la pestaña, con un aviso.

**Nunca se escribe ni se pasa una contraseña al cliente.** El archivo `.rdp` contiene solo la dirección, el nombre de usuario y el modo de pantalla. Está en una carpeta privada (0700, el archivo 0600) y se borra después del arranque ([86c81bb](https://github.com/smodugno/MyTerm/commit/86c81bb)). Las sesiones de producción necesitan una segunda apertura. Los arranques en Windows y Linux están cubiertos por pruebas unitarias de los argumentos generados, todavía sin comprobar en máquinas reales.

Cuéntenos qué funciona con sus servidores en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
