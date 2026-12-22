# Asteroid-Rust v0.6 — Galaxy S3 mini (GT-I8190)

Arreglo del bootloop: la v0.5 instalaba bien pero el movil
reiniciaba en bucle sin pasar del logo.

Causa probable (sin log de etapa del hardware todavia): bug ABI
al pasar el init del M11 (aarch64) a armv7. `mount` declaraba
`flags: u64`; en armv7 `c_ulong` es de 32 bits y un argumento de
64 bits va alineado a registro par, asi que el kernel leia
`flags` de un registro de relleno y `data` del hueco siguiente.
Los montajes (proc, sys, dev, cache, SD) fallaban o hacian otra
cosa: sin log en SD y sin pantalla. Ademas el watchdog solo se
alimentaba desde el bucle principal cada ~2 s: cualquier atasco
(mount, sync, dibujo) dejaba de alimentarlo y el SoC reiniciaba
aunque PID 1 siguiera vivo.

Arreglo v0.6:

- `mount` con `flags: u32` (c_ulong en armv7) y errno de cada
  montaje en el log.
- Watchdog abierto lo primero y alimentado desde un hilo propio
  cada 500 ms (write + WDIOC_KEEPALIVE, timeout a 30 s si el
  driver deja). Un atasco del bucle ya no reinicia el movil.
- Sin devtmpfs sobre `/dev`: nodos creados a mano con
  major:minor real de sysfs (bloques, fb0, input).
- SELinux: monta selinuxfs (`/sys/fs/selinux` y `/selinux`) y
  pone `enforce=0` si viene a 1, logueado.
- Montajes de cache/SD con timeout de 4 s en hijo fork y sin
  `sync()` en cada etapa.
- Wakelock, fb desblankeado (FBIOBLANK + blank=0) y brillo al
  maximo.
- Etapa dibujada en pantalla en grande (`ETAPA N`): una foto
  dice hasta donde llego aunque no haya log en SD.

## Instalar

Movil cargando, backup en TWRP. TWRP 2.6.3.0 -> Install ->
`asteroid-s3mini-twrp-v0.6.zip` -> deslizar. Sin wipe cache.
En el log de instalacion debe verse "Ramdisk: gzip".
Al arrancar: pantalla ASTEROID con `ETAPA 6`. Si se queda en
una etapa menor, foto de esa pantalla y `asteroid-stage.log`
de la SD/cache. Salir del bucle: Vol arriba + Home + Power ->
TWRP -> restaurar backup (o boot de `SD/asteroid-backup/`).

## Verificado aqui

Init/bootpatch armv7 musl estaticos (rust-lld), zip `unzip -t`
OK. Instalador simulado entero con boot.img falso (ramdisk
gzip/xz/lzma/bzip2/cpio, `od` roto como en el TWRP real, getprop
vacio con `golden` en default.prop): instala, init reemplazado,
/dev/console conservado, backup en SD; formato desconocido y
modelo ajeno rechazan sin tocar boot. Hardware real sin probar
todavia: la causa es la mas probable, no medida en el movil.
