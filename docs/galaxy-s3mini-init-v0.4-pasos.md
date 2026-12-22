# Asteroid-Rust v0.4 — Galaxy S3 mini (GT-I8190)

Arreglo del bucle de reinicio de la version anterior. Cambios:

- PID 1 inmortal: sin `eprintln!`, fds 0/1/2 reabiertos a
  `/dev/console` o `/dev/null`, SIGPIPE ignorada, panicos capturados
  y reintento sin salir nunca (salir = kernel panic = bucle).
- Watchdog alimentado (`/dev/watchdog`) cada ~2 s.
- Instalador con cpio en sitio: sustituye solo `/init` en el ramdisk
  conservando nodos `/dev` (console/null), enlaces y permisos del
  stock. Antes extraer/reempaquetar con busybox cpio los perdia.
- Log por etapas `asteroid-stage.log` en SD/cache desde el arranque,
  ademas del inventario `asteroid-init.log`.
- Framebuffer recortado a 480x800 y maximo seguro de memoria.

## Antes

1. Movil cargando. Backup completo en TWRP 2.6.3.0.
2. Si sigue en bucle: Volumen arriba + Home + Power -> TWRP,
   restaurar backup o flashear el boot de `SD/asteroid-backup/`.
3. Copia `asteroid-s3mini-twrp-v0.4.zip` a la SD.

## Instalar

TWRP 2.6.3.0 -> Install -> `asteroid-s3mini-twrp-v0.4.zip` -> deslizar. Sin wipe cache.
El instalador comprueba modelo, guarda backup del boot en
`SD/asteroid-backup/`, sustituye solo `/init` y verifica lo escrito;
si algo falla antes, aborta sin tocar boot. Boot: `/dev/block/mmcblk0p20`
(o by-name si existe).

## Que deberias ver

Pantalla azul ASTEROID, GT-I8190 y bateria; tocar mueve el cursor.
Si no arranca, envia foto y `asteroid-stage.log` de la SD: dice
hasta que etapa llego.

## Verificado aqui

Init y bootpatch armv7 musl estaticos compilados, zip `unzip -t` OK,
instalador simulado entero con boot.img falso (ramdisk con
/dev/console, /dev/null y symlink): instala, verifica, backup, y
las entradas del cpio quedan byte a byte salvo `/init`. Rechazo con
modelo ajeno simulado: aborta sin tocar boot. Hardware real sin
probar todavia: la causa del bucle es la hipotesis mas probable
(PID 1 muerto / watchdog / cpio), no un hecho medido en el movil.
