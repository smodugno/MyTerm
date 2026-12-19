---
title: Pruebas de Telnet, SSH y herramientas de red contra servidores públicos
slug: public-interop-telnet-ssh-tools
publish: 2027-02-15
summary: Seis servicios Telnet, cuatro implementaciones SSH y las herramientas de red, probados en solo lectura el 28 de noviembre de 2026. Dos fallos reales corregidos.
source: 41bbdb8031f6
---

Las pruebas contra el propio código solo demuestran que el código está de acuerdo consigo mismo. El 28 de noviembre de 2026 el cliente Telnet, el motor SSH integrado y las herramientas de red de MyTerm se ejecutaron contra servicios públicos pensados para uso anónimo. El informe completo está en [PUBLIC_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/PUBLIC_INTEROP_2026-11-28.md).

## Las reglas

Cada ejecución fue ligera y de solo lectura: una conexión por servidor y modo, sin cuenta, sin contraseña (ni siquiera las contraseñas de demostración publicadas), sin abrir ningún canal SSH y sin escanear rangos. RDP y VNC se dejaron fuera a propósito, porque no hay servidores de prueba públicos legítimos para ellos.

## Telnet: seis servidores, un fallo

Una sonda ejecutó el cliente real a través de un intermediario que registra cada byte en ambos sentidos. Después comprobó que el texto que muestra MyTerm es idéntico byte a byte a una decodificación independiente de lo que envió el servidor. Los servidores fueron telehack.com, freechess.org, nethack.alt.org, towel.blinkenlights.nl, aardmud.org y una BBS de aficionados. Entre todos ofrecieron autenticación, cifrado, compresión MUD, GMCP y modo de línea, que el cliente rechazó. El flujo mostrado coincidió con la referencia en todos los servidores, sin bucles de negociación.

**El fallo:** la BBS pide el tipo de terminal antes de aceptar formalmente la oferta de MyTerm de enviarlo. El cliente solo respondía una vez acordada la opción, así que el servidor nunca supo que hablaba con `xterm-256color`. Como la oferta la hizo el propio MyTerm, esa petición cuenta como aceptación, que es también como se comporta el telnet de BSD. Corregido en [559f224](https://github.com/smodugno/MyTerm/commit/559f224), con una prueba de regresión que falla con el código antiguo.

## SSH: cuatro implementaciones, un fallo

El motor integrado se conectó a github.com, gitlab.com, test.rebex.net y un servidor ssh-chat, ofreciendo solo una clave desechable recién generada que no está registrada en ningún sitio. Usó un archivo known_hosts temporal y nunca leyó `~/.ssh`. Las ejecuciones cubrieron el primer uso, una clave fijada, una clave fijada con hash y una fijación incorrecta a propósito. Las huellas digitales de las claves de host coincidieron con las que publican GitHub y GitLab, y en ambos una fijación incorrecta se rechazó como «host key changed» antes de empezar la autenticación. En ssh-chat, que acepta cualquier clave pública, la clave desechable inició sesión y el motor se desconectó de inmediato sin abrir ningún canal.

**El fallo:** al iniciar sesión en ssh-chat, el motor mostraba un HMAC junto a `chacha20-poly1305`. Ese HMAC se negocia pero nunca se usa, porque los cifrados AEAD llevan su propia comprobación de integridad, y `ssh -v` muestra `<implicit>` para ellos. Mostrar un algoritmo que no protege nada es engañoso en una pantalla de seguridad. Corregido en [035a9d1](https://github.com/smodugno/MyTerm/commit/035a9d1), con pruebas.

## Herramientas de red

Las comprobaciones de puertos contra github.com y scanme.nmap.org (un host que el proyecto Nmap ofrece para esto) mostraron correctamente puertos abiertos, cerrados y filtrados. La ejecución cubrió también DNS con éxito y con fallo, ping con respuestas y con pérdida total, y un traceroute con saltos silenciosos y con saltos de varios routers. No se encontraron fallos.

## Lo que esto no cubre

Todas las ejecuciones se hicieron desde un solo Mac por IPv4. Telnet no se probó contra dispositivos de red reales, y el inicio de sesión SSH con contraseña, los shells, SFTP y los reenvíos de puertos no se probaron a través de internet. El informe enumera además tareas pendientes, como mostrar los algoritmos negociados cuando falla el inicio de sesión y avisar de los servidores sin intercambio de claves estricto.
