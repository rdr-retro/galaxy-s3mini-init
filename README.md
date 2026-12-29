# galaxy-s3mini-init — Asteroid-Rust en el Galaxy S3 mini (GT-I8190)

Init en Rust (PID 1) para arrancar Asteroid-Rust sobre el kernel
stock de Samsung, sin Android debajo. Mismo patrón que
`galaxy-m11-init`, adaptado a este modelo. **El escritorio v2.6 se observó en hardware. La v2.7 queda por probar.**

## Dispositivo

| | |
|---|---|
| Modelo | GT-I8190 (golden) |
| SoC | ST-Ericsson NovaThor U8420, Cortex-A9 dual 1.0 GHz, Mali-400 |
| RAM / almacenamiento | 1 GB / 8/16 GB |
| Pantalla | 480×800, densidad 1.5 (hdpi, 233 ppi) |
| Android / kernel stock | 4.1.2 de fábrica / 3.0 (stock Samsung) |
| Arquitectura | armv7 (32 bits) → Rust `armv7-unknown-linux-musleabihf` |
| Recovery | TWRP 2.6.3.0 |

Sin vbmeta ni super: boot clásico con ramdisk. 1 GB RAM: sistema ligero, sin WhatsApp moderno ni preload, apps aparcadas máximo 2. Botones: Home físico, Menú/Atrás capacitivos.

## Diferencias con el M11

- Nada de vbmeta/AVB ni partición `super`: boot clásico.
- 32 bits: el binario es armv7 musl, no aarch64. Las apps con
  código nativo arm64 (p. ej. WhatsApp moderno) no correrán.
- Framebuffer clásico `/dev/graphics/fb0` y táctil evdev, a
  inventariar en el primer arranque (log en SD).

## Compilar

```bash
rustup target add armv7-unknown-linux-musleabihf
RUSTFLAGS="-C linker=rust-lld" cargo build --release --target armv7-unknown-linux-musleabihf
```

## Instalar

1. Backup completo en TWRP 2.6.3.0 y copia del boot original en SD.
2. TWRP → Install → zip Asteroid de este modelo. Sin wipe cache:
   el sistema vive en `/cache/android2rust`.
3. Reiniciar. Volver: restaurar boot desde TWRP u Odin con ROM oficial.

## Estado

v0.3 primer frame: igual que v0.2 (init real, dibuja ASTEROID en
fb0, cursor táctil, inventario en SD/cache) y zip TWRP flasheable
`asteroid-s3mini-twrp-v0.3.zip`. Arreglo v0.3: la detección de modelo ya no depende
solo de `getprop` (en TWRP 2.6.3.0 devolvió vacío y la v0.2 abortó
sin tocar el boot); ahora cruza getprop en varias rutas,
`default.prop`/`build.prop`, `/proc/cmdline`, cpuinfo y
device-tree, y si no identifica el modelo aborta sin tocar boot
mostrando qué encontró. Instalador simulado entero con boot.img
falso, incluido el caso getprop vacío; También corregido: el relleno de ceros de la partición boot ya no se copia como trailer (haría el boot nuevo mayor que la partición). Hardware real sin probar.
Pasos en `docs/`.

v0.5: arreglo "ramdisk no es gzip ()" — el formato del ramdisk lo
detecta `bootpatch` por magic (gzip/xz/lzma/bzip2/lz4/cpio), sin
depender de `od`, que en TWRP 2.6.3.0 devuelve vacío. Zip
`asteroid-s3mini-twrp-v0.5.zip`, simulado con `od` roto y 5 formatos.

v0.6: arreglo del bootloop (instalaba pero reiniciaba en bucle).
Bug ABI armv7 en `mount` (`flags: u64` copiado del init aarch64
del M11; en armv7 c_ulong es u32 y el argumento de 64 bits
desplazaba flags/data), watchdog en hilo propio cada 500 ms,
sin devtmpfs sobre /dev, SELinux a permisivo, montajes con
timeout, etapa dibujada en pantalla. Zip
`asteroid-s3mini-twrp-v0.6.zip`, instalador simulado 7/7.

v0.7 diagnóstico: ETAPA 0 y etapas a kmsg, storage montado
pronto para log persistente desde la etapa 2 (en v0.6 el log
vivía en ramdisk y se perdía), errno real de mounts, watchdog
con magic close si el hilo no arranca, instalador verifica
ELF32 ARM y deja asteroid-install.log en SD. Zip
`asteroid-s3mini-twrp-v0.7.zip`, instalador simulado entero.
Busca el dato del bootloop, no promete arreglo. Pasos en docs/.

v0.8 minimo: tras bootloop v0.7 (solo logo Samsung, install.log
de una linea escrita ANTES de parchear: no probaba instalacion
completa). bootpatch hard-float si ejecuto en TWRP, asi que no
es ELF/ABI. Init minimo sin hilos (watchdog en bucle principal
tras pintar), sin storage/SELinux/tactil al principio, contador
de segundos en pantalla, soft-float musleabi. Instalador loguea
cada paso y FIN OK tras dd verificado. Zip
`asteroid-s3mini-twrp-v0.8.zip`, instalador simulado entero.

v0.9 golden: v0.8 instalo FIN OK (boot 7232000 bytes verificado)
pero solo logo Samsung, LED de teclas parpadeando rapido y
bootloop, sin stage log. BoardConfig golden: base 0, pagesize
2048, kernel_offset 0x00008000, ramdisk_offset 0x02000000,
tags_offset 0x00000100, second_offset 0x00f00000, cmdline
console=ttyS1,115200n8. bootpatch heredaba la cabecera original
sin fijar ni registrar direcciones: variable no medida. v0.9 las
fija exactas y las loguea antes/despues en asteroid-install.log,
cpio 070702 con checksum recalculado y init nlink=1 uid/gid=0,
init pinta ETAPA 1 antes de mounts y LED de teclas lento 1 Hz
como latido si PID 1 vive. Zip `asteroid-s3mini-twrp-v0.9.zip`,
instalador simulado entero con boot golden falso de direcciones
malas a proposito y cpio 070702.

v1.0 wrapper: v0.9 instalo FIN OK y la cabecera original ya era
golden exacta, pero cambiamos cmdline "" -> console=ttyS1 y
truncamos el trailer (9545728 -> 18944 no nulos); bootloop igual.
v1.0 preserva cabecera/cmdline/trailer exactos (boot rellenado al
tamano de particion) y el init es un wrapper: LED lento y pantalla
color 12 s, desmonta y exec al init original renombrado init.orig.
Discrimina reempaquetado/ejecucion de PID 1 frente a la logica
posterior de v0.9. Zip `asteroid-s3mini-twrp-v1.0.zip`.

## v2.7 — arranque directo

El supervisor muestra negro mientras monta `/cache` y lanza ASTEROID.
Al iniciar el sistema aparece directamente la bootanimation Wake up, sin
pantalla azul con «CARGANDO». El ejecutable ARMv7 incluye fotogramas
prefiltrados a 432×432 píxeles para el panel 480×800 con un objetivo de
24 fps. Las pantallas rojas de error siguen disponibles para diagnóstico.
El ZIP completo incluye el supervisor, el parcheador de boot, ASTEROID
armv7 y ocho apps. Esta versión requiere prueba visual en el teléfono.

## v2.8 — apps del M11 y Toby Nav

El empaquetador puede añadir las apps del ZIP completo del M11 sin cargarlo
todo en la RAM del recovery. El instalador extrae las APK una a una a
`/cache/android2rust/apps` y comprueba el espacio disponible antes de
escribir. Toby Nav 1.3 reemplaza el antiguo APK etiquetado «Navegador».
Las APK que contienen bibliotecas solo ARM64 quedan dentro del ZIP en
`asteroid/unsupported/`, con su lista en `asteroid/unsupported.txt`;
no se registran como apps ejecutables en el S3 Mini ARM32. El resto son
candidatas a instalación, aún sin prueba de funcionamiento en hardware.
Conviene colocar el ZIP en la SD externa para dejar `/cache` libre.
El ejecutable incluye TLS para Toby Nav y Market 2; la red aún no se ha
probado en este hardware.

El canal OTA es propio del S3 Mini. Consulta [docs/ota-s3mini.md](docs/ota-s3mini.md)
para firmar versiones 29 y posteriores en las releases de este repositorio.

## v29 — Wi-Fi

Primera versión que enciende el Wi-Fi (BCM4334, controlador `dhd.ko` del
ramdisk stock y firmware de `/system/etc/wifi`). Sin red no se puede
descargar, así que se instala una vez por TWRP con el ZIP de
`tools/make-update-zip.sh`: cambia el sistema y sus apps en `/cache` y no
toca `boot`. Desde ella, las siguientes llegan por el canal OTA.

El instalador completo v2.8 fallaba con «no puedo medir espacio libre en
cache»: el `df` de TWRP 2.6 parte en dos líneas los nombres largos. Los dos
instaladores retiran además las OTA anteriores. El Wi-Fi y la OTA siguen
pendientes de prueba en el teléfono; el registro queda en la SD.
