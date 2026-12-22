# Asteroid-Rust v0.5 — Galaxy S3 mini (GT-I8190)

Arreglo del fallo de instalacion de la v0.4: "ramdisk no es gzip ()".

Causa: el instalador comprobaba el magic con
`head -c 2 | od -An -tx1`, y en TWRP 2.6.3.0 eso devuelve vacio.
El ramdisk era gzip valido (la v0.3 ya lo habia procesado); la
comprobacion abortaba antes de descomprimir, sin tocar el boot.

Arreglo: el formato lo detecta `bootpatch ramdisk-format` por magic
dentro del binario (gzip, xz, lzma, bzip2, lz4, cpio sin comprimir).
El instalador descomprime segun el formato, sustituye solo `/init`
en el cpio conservando nodos `/dev`, reempaqueta en gzip y verifica
lo escrito. Formato desconocido: aborta sin tocar boot mostrando
el magic. Incluye deteccion de modelo sin getprop (v0.3) y arreglo
del bucle (v0.4: PID 1 inmortal, watchdog, log por etapas).

## Instalar

Movil cargando, backup en TWRP. TWRP 2.6.3.0 -> Install ->
`asteroid-s3mini-twrp-v0.5.zip` -> deslizar. Sin wipe cache.
Deberia verse "Ramdisk: gzip" en el log de instalacion.
Al arrancar: pantalla ASTEROID; si no, foto y `asteroid-stage.log`.

## Verificado aqui

Init/bootpatch armv7 musl estaticos, zip `unzip -t` OK. Instalador
simulado entero con boot.img falso y `od` roto a proposito (vacio,
como en el TWRP real), ramdisk en gzip/xz/lzma/bzip2/cpio: instala,
init reemplazado, /dev/console conservado, backup en SD; formato
desconocido rechaza sin tocar boot. Hardware real sin probar todavia.
