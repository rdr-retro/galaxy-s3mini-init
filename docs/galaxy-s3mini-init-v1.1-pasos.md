# Galaxy S3 mini v1.1 nostdlib — pasos
1. Movil cargando, backup en TWRP.
2. Install -> asteroid-s3mini-twrp-v1.1.zip, deslizar, sin wipe cache.
3. Reiniciar y mirar 15 segundos.
Esperado: LED lento + pantalla verde/morada 12 s y luego Android CM.
Eso probaria que Rust/musl como PID 1 era el problema.
Si bootloop igual LED rapido sin color: no se ejecuta PID 1,
el fallo esta en reempaquetado/kernel. Pasar asteroid-install.log.
