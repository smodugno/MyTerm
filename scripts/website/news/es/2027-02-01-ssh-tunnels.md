---
title: Túneles SSH que limpian lo que dejan
slug: ssh-tunnels
publish: 2027-02-01
summary: Reenvíos locales, remotos y SOCKS con estado en vivo, loopback por defecto, sin host de transporte preseleccionado y sin procesos ssh huérfanos tras un fallo.
source: aee7f01e4189
---

Los túneles son esa función que se configura una vez y se olvida, hasta que de repente un puerto está ocupado o sigue en marcha un `ssh -N` antiguo de la semana pasada. El gestor de túneles de MyTerm llegó el 27 de noviembre de 2026, primero como motor ([387de43](https://github.com/smodugno/MyTerm/commit/387de43)) y después como pestaña ([d2030d9](https://github.com/smodugno/MyTerm/commit/d2030d9)).

## Qué se puede configurar

La pestaña Tunnels se abre desde la barra de comandos o la paleta de comandos. Un túnel es un reenvío guardado local (`-L`), remoto (`-R`) o SOCKS dinámico (`-D`) a través de un servidor SSH. El servidor se elige buscando entre las sesiones guardadas, que muestran el entorno de cada una, o escribiendo `user@host`. No hay nada preseleccionado, así que un túnel nunca pasa en silencio por un host de producción ([737b696](https://github.com/smodugno/MyTerm/commit/737b696)). Los túneles se pueden organizar en grupos.

Cada túnel muestra su estado en vivo: activo, reconectando o fallido con el motivo. Los destinos web tienen un botón «Open in browser». Los túneles siguen funcionando al cerrar la pestaña, porque el ejecutor no depende de ella.

## Valores por defecto que protegen

- **Loopback por defecto.** Vincular un listener a la LAN requiere consentimiento explícito y se señala como riesgo.
- **Los conflictos se detectan antes de arrancar.** Las direcciones de escucha duplicadas se marcan, y un puerto local ocupado falla de inmediato con un mensaje claro como «port 8080 on 127.0.0.1 is already in use».
- **El inicio automático nunca usa un host de transporte PROD.**
- **Sin secretos en el archivo.** `tunnels.toml` no contiene contraseñas y se escribe de forma atómica, con una copia de seguridad.

## Cómo funciona

El motor ejecuta el `ssh -N` del sistema con argumentos estructurados (nunca una cadena de shell), con `ExitOnForwardFailure`, `BatchMode` y keepalives. Si la conexión se cae, vuelve a conectar con una espera creciente limitada a 60 segundos como máximo. Detener un túnel detiene ssh junto con todo su grupo de procesos. Cada túnel tiene además un socket de control privado, de modo que si el propio MyTerm falla, los procesos ssh que queden se pueden encontrar y cerrar a través de él.

La pestaña se comprobó el 27 de noviembre contra una máquina virtual de laboratorio: el reenvío se activó, se leyó a través de él el banner SSH remoto y, tras Stop, no quedó ningún proceso ssh.

## Correcciones a partir de un servidor real

Una prueba de laboratorio contra un servidor real sacó a la luz tres asperezas, corregidas el 28 de noviembre ([f567c48](https://github.com/smodugno/MyTerm/commit/f567c48)). Escribir `user@host` como host de transporte ahora funciona sin un clic adicional. Las etiquetas de tipo de túnel ya no desbordan el formulario. Y el error para una clave de host no confiable ahora explica qué hacer.

## Límites

A 28 de noviembre de 2026, los túneles inician sesión solo con claves o con el agente. Un túnel que necesite contraseña todavía no está admitido. En Windows el ejecutor funciona sin el socket de control, y ese camino no se ha verificado en una máquina real. Las sesiones RDP y VNC ya pueden usar este motor para su opción «via SSH», que trata una publicación posterior. El diseño está documentado en [ADR-0005](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0005-tunnels-openssh-runner.md), y el estado es TUN-001 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
