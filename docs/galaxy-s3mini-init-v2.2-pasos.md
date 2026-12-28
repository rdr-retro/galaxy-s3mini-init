# Galaxy S3 mini v2.2 — Asteroid completo variante S3 mini
Foto v2.1: rojo ASTEROID / CACHE ERROR cortado por derecha.
Causa: supervisor creaba mmcblk0p23 (cache) y SD con mknod
020666 (caracter); mount exige nodo bloque 060666. p23 es
cache ext4 826MB correcta; el nodo era el fallo.
- v2.2 supervisor: node_blk 060666 + unlink previo, SD primero
  para log persistente, espera sysfs p23, mount ext4/ext3/ext2
  x5 con errno a SD/kmsg, verifica /cache/android2rust/asteroid.
- Resolucion 480x800 exacto: texto diagnostico centrado con
  escala auto que cabe en 480 (nada cortado), bootanimation
  logo 432x70 centrado, escritorio/apps a fb nativo 480x800,
  densidad hdpi 1.5 (320x533dp), status 52px, nav 96px.
1. Movil cargando, backup en TWRP.
2. Install -> asteroid-s3mini-twrp-v2.2.zip, sin wipe cache.
3. Reiniciar y foto.
Esperado: ASTEROID S3 MINI, bootanimation, escritorio 480x800.
Si CACHE ERROR n: foto (errno legible entero) y log SD
asteroid-supervisor.log.
