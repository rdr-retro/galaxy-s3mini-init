# galaxy-s3mini-init — Asteroid-Rust en el Galaxy S3 mini (GT-I8190)

Init en Rust (PID 1) para arrancar Asteroid-Rust sobre el kernel
stock de Samsung, sin Android debajo. Mismo patrón que
`galaxy-m11-init`, adaptado a este modelo. **Sin probar en
hardware todavía.**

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
   el sistema vive en `/cache/asteroid`.
3. Reiniciar. Volver: restaurar boot desde TWRP u Odin con ROM oficial.

## Estado

v0.2 primer frame: init real (monta proc/sys/dev, inventario en
SD/cache, dibuja ASTEROID en fb0, cursor táctil evdev) y zip
TWRP flasheable `asteroid-s3mini-twrp-v0.2.zip` con instalador que sustituye solo
/init en el ramdisk, backup del boot en SD y verificación.
Simulado entero con boot.img falso; hardware real sin probar.
Pasos en `docs/`.
