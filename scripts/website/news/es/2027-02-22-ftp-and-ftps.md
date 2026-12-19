---
title: Un cliente FTP y FTPS que nunca rebaja la seguridad
slug: ftp-and-ftps
publish: 2027-02-22
summary: El motor FTP/FTPS propio de MyTerm: TLS obligatorio salvo que se pida FTP sin cifrar, sin inyección de comandos por nombres de archivo y verificación honesta.
source: c8ddc840591a
---

FTP es antiguo, pero muchos dispositivos y paneles de hosting todavía lo usan. El 28 de noviembre de 2026 MyTerm estrenó su propio cliente FTP y FTPS, escrito sobre tokio y rustls en lugar de una biblioteca FTP existente. Los motivos están en [ADR-0007](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0007-ftp-own-client.md).

Primero, el estado: **a 28 de noviembre de 2026 esto es un motor, no una función que se pueda usar.** Usa el mismo motor de transferencias que SFTP, pero aún no hay sesiones FTP en la aplicación.

## El núcleo del protocolo

El núcleo llegó en [d51e6f4](https://github.com/smodugno/MyTerm/commit/d51e6f4), con 33 pruebas unitarias y 16 pruebas contra un servidor FTP/FTPS simulado dentro del proceso.

- **FTPS explícito sin vuelta atrás.** AUTH TLS, y después PBSZ 0 y PROT P, son obligatorios. Si el servidor rechaza TLS, la conexión se cierra antes de enviar la contraseña. FTP sin cifrar solo existe como modo explícito «unencrypted».
- **Certificados comprobados por el sistema operativo.** Un certificado autofirmado se muestra con su sujeto, nombres, validez y SHA-256, para poder confiar en él para ese host y puerto concretos. Un certificado cambiado detiene la conexión sin excepciones. Las conexiones de datos reutilizan la sesión TLS de la conexión de control y deben presentar el mismo certificado.
- **Sin inyección a través de nombres.** Un nombre de archivo con salto de línea se rechaza en vez de convertirse en un segundo comando, y LIST nunca recibe una ruta.
- **Sin confiar en la dirección del servidor.** EPSV va primero. En una respuesta PASV, la dirección se ignora y se usa la del servidor al que realmente se conectó.
- Las contraseñas nunca aparecen en errores ni registros, y los nombres no UTF-8 se conservan byte a byte.

## Verificación honesta

El backend FTP ([0f61028](https://github.com/smodugno/MyTerm/commit/0f61028)) usa los mismos archivos temporales, preguntas de conflicto y copia de carpetas que SFTP. FTP puede prometer menos que SFTP, y el motor lo dice en lugar de fingir:

- una subida se da por «checked by name», porque FTP no tiene descriptores de archivo abiertos con los que comprobarla;
- es «SHA-256 verified» solo en servidores que ofrecen `HASH SHA-256` o `XSHA256`, nunca MD5 ni CRC; en otro caso es «size verified»;
- en un servidor que no puede renombrar archivos en absoluto, una subida se detiene antes de escribir nada y pregunta antes de escribir el archivo en su sitio. Nunca lo hace por su cuenta.

## Servidores públicos

Ese mismo día, una sonda de solo lectura ejecutó un inicio de sesión anónimo, un listado, SIZE, MDTM y una descarga pequeña contra réplicas públicas ([925704f](https://github.com/smodugno/MyTerm/commit/925704f); resultados en [FTP_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/FTP_INTEROP_2026-11-28.md)). El FTPS explícito funcionó de principio a fin en un servidor con TLS 1.3 en ambas conexiones. FTP sin cifrar funcionó en cuatro servidores, con listados MLSD y LIST de estilo antiguo. De los servidores sin TLS se salió antes de la contraseña. Un servidor envía un fallo de negociación a todos los clientes; ahora el error indica que fue el servidor quien la cortó y que no se envió ninguna contraseña.

Una tarea pendiente de esa ejecución se convirtió en una corrección ([3d75aac](https://github.com/smodugno/MyTerm/commit/3d75aac)). Una primera dirección muerta, como un IPv6 que descarta paquetes en silencio, costaba antes el tiempo límite completo de 15 segundos. Ahora los intentos de conexión empiezan con 250 ms de diferencia, al estilo de RFC 8305, y gana el primero que conecta.

## Lo que falta

Sigue pendiente: la sesión FTP en la aplicación, las subidas probadas en servidores reales (las réplicas públicas son de solo lectura, así que hay previstos contenedores de prueba) y las comprobaciones en Windows y Linux. Estado: PROTO-006 en [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
