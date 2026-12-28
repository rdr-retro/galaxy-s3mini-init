# Galaxy S3 mini v1.0 wrapper — pasos

1. Movil cargando, backup en TWRP.
2. Install -> asteroid-s3mini-twrp-v1.0.zip, deslizar, sin wipe cache.
3. Reiniciar y mirar 15 segundos.

Esperado si reempaquetado y nuestro PID 1 ejecutan: LED de teclas
lento (1 vez por segundo) y pantalla verde/morada alternando 12 s,
y despues arranca tu Android CM normal.

Si bootloop igual con LED rapido y sin pantalla color: no se llega
a ejecutar nuestro init; el fallo esta en reempaquetado/kernel.
Pasar el nuevo asteroid-install.log.
