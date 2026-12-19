---
title: Instala MyTerm en Windows con Scoop
slug: windows-scoop-install
publish: 2026-12-04
kind: announcement
summary: MyTerm tiene su propio bucket de Scoop: dos comandos instalan la versión candidata en Windows, la descarga se comprueba y tus datos se conservan.
source: e53cd93dee50
---

Desde el 4 de diciembre de 2026 MyTerm tiene su propio bucket de [Scoop](https://scoop.sh/), [smodugno/scoop-bucket](https://github.com/smodugno/scoop-bucket). Si ya usas Scoop en Windows, dos comandos en PowerShell instalan la versión candidata actual:

```
scoop bucket add MyTerm https://github.com/smodugno/scoop-bucket
scoop install MyTerm/MyTerm-rc
```

## Novedades

- **El paquete `MyTerm-rc`.** Es el `.zip` portátil de [GitHub Releases](https://github.com/smodugno/MyTerm/releases), descomprimido por Scoop, con un acceso directo en el menú Inicio. No hacen falta permisos de administrador. Las versiones candidatas aún no tienen firma de código.
- **Una descarga comprobada.** Scoop compara el archivo con el SHA-256 publicado junto a la versión y lo rechaza si no coinciden.
- **Datos que sobreviven a las actualizaciones.** Los ajustes, las sesiones, los registros y los hosts SSH de confianza están en la carpeta persist de Scoop, `~\scoop\persist\MyTerm-rc\data`, así que se conservan al actualizar y al reinstalar. `scoop uninstall --purge MyTerm-rc` también los elimina. Las contraseñas guardadas están, como siempre, en el Administrador de credenciales de Windows.
- **Versiones nuevas sin hacer nada.** El bucket consulta GitHub Releases cada cuatro horas y recoge cada nueva versión candidata sin que nadie intervenga.
- **MyTerm sabe que viene de Scoop.** A partir de la próxima versión candidata, una copia instalada así ya no reemplaza sus propios archivos cuando su comprobación de actualizaciones encuentra una versión nueva. La página Updates muestra en su lugar el comando: `scoop update MyTerm-rc`. Así la versión que Scoop tiene anotada sigue siendo la correcta. Hasta entonces, en 0.1.0-rc.5, actualiza con ese comando y no desde la aplicación.

Los detalles están en la [página de descarga para Windows](/download-windows) y en [Dónde guarda MyTerm tus datos](https://github.com/smodugno/MyTerm/blob/main/docs/user/DATA_LOCATIONS.md) (en inglés).

## Corregido

Nada en esta entrada.

## Sin probar

- La instalación funciona en un runner `windows-latest` de GitHub Actions, en las [comprobaciones](https://github.com/smodugno/scoop-bucket/actions) del propio bucket. Nadie la ha probado todavía a mano en un escritorio con Windows 10 u 11.
- La forma en que MyTerm reconoce una instalación de Scoop está cubierta por pruebas automáticas de la estructura de carpetas, pero aún no por una ejecución dentro de una instalación real de Scoop.

Si lo pruebas, cuéntanos cómo te fue en [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
