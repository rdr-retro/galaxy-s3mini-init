# Galaxy S3 mini v2.0 — Asteroid completo variante S3 mini
Hito 1: GUI/launcher Asteroid pintando en GT-I8190 real 480x800.
- Supervisor nostdlib PID1 (src/supervisor.c): monta cache p23,
  lanza /cache/android2rust/asteroid (Asteroid armv7 completo,
  9,4 MB, sin tls/sqlite en este hito) como hijo, relanza si muere,
  ERROR n en pantalla + LED contando n, tras 5 muertes queda en error.
- Instalador: sistema+apps a /cache/android2rust, boot ramdisk
  init=supervisor, cabecera/cmdline/trailer preservados, backup SD.
- Asteroid adaptado: densidad hdpi 1.5 a 480px, cache golden p23
  de reserva si sysfs no trae PARTNAME.
1. Movil cargando, backup en TWRP.
2. Install -> asteroid-s3mini-twrp-v2.0.zip, sin wipe cache.
3. Reiniciar y foto.
Esperado: ASTEROID S3 MINI, bootanimation, escritorio Asteroid.
Si ERROR n: foto y log /cache/android2rust/init.log desde TWRP.
