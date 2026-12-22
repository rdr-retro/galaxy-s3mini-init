# Asteroid-Rust v0.3 — Galaxy S3 mini (GT-I8190)

Primer frame: init Rust como PID 1 sobre kernel stock, sin Android
debajo. Dibuja pantalla ASTEROID 480x800, batería y cursor táctil,
y deja inventario en `asteroid-init.log` en SD/cache. Todavía no es
el sistema completo con apps: es el arranque verificado.

## Antes

1. Carga el móvil (no flashear con 5%).
2. Backup completo en TWRP 2.6.3.0.
3. Copia `asteroid-s3mini-twrp-v0.3.zip` a la SD.

## Instalar

1. TWRP 2.6.3.0 → Install → `asteroid-s3mini-twrp-v0.3.zip` → deslizar.
2. El instalador comprueba modelo cruzando getprop, default.prop/
   build.prop, cmdline, cpuinfo y device-tree (la v0.2 abortó en
   TWRP porque getprop devolvió vacío; boot sin tocar), guarda
   backup del boot en
   `SD/asteroid-backup/`, sustituye solo `/init` en el ramdisk y
   verifica lo escrito. Si algo falla antes, aborta sin tocar boot.
   Partición boot: `/dev/block/mmcblk0p20` (o by-name si existe).
3. Reiniciar, sin wipe cache.

## Qué deberías ver

Pantalla azul con asteroide, «ASTEROID», GT-I8190 y batería.
Tocar mueve el cursor amarillo. Envía foto y `asteroid-init.log`
de la SD para el siguiente hito.

## Volver

TWRP → restaurar backup, o flashear el boot guardado en
`SD/asteroid-backup/` como imagen boot. También Odin con ROM oficial.

## Verificado aquí

Init y bootpatch armv7 musl estáticos compilados, zip `unzip -t` OK,
instalador simulado entero con boot.img falso de este modelo,
incluido getprop vacío con modelo en default.prop/cmdline:
instala, verifica y deja backup. También simulado el rechazo
con modelo ajeno/vacío: aborta sin tocar boot. También corregido el relleno de ceros de la partición boot como trailer. Hardware real sin probar todavía.
