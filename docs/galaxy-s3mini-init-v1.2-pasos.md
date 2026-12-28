# Galaxy S3 mini v1.2 — pasos
v1.1 vivio: LED lento constante, sin loop, pantalla negra.
Eso era el bucle post-exec-fallo: exec /init.orig volvio con
error y el fb no pinto (write sin unblank/mmap/pan).
v1.2: SELinux permisivo antes de exec, fb mmap+unblank+pan
segun bpp real, texto ASTEROID ETAPA 2, errno en LED
(N destellos rapidos = errno N, pausa 2 s, repetir).
1. Movil cargando, backup en TWRP.
2. Install -> asteroid-s3mini-twrp-v1.2.zip, sin wipe cache.
3. Reiniciar y mirar 20 segundos.
Esperado: pantalla color ASTEROID ETAPA 2, doble LED 6 s,
luego Android CM. Si no arranca CM: pantalla ERROR n y LED
contando n; decir ese numero.
