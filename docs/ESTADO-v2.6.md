# Asteroid variante S3 mini — estado v2.6 (2026-12-28)

Galaxy S3 mini GT-I8190 golden, 480x800, armv7, kernel 3.0 CM.

## Qué funciona, medido en hardware de Raúl
- Init nostdlib PID1 vive y pinta (v1.2 ETAPA 5 VIVO 18S, foto).
- Supervisor nostdlib monta cache p23 y lanza Asteroid armv7 como hijo.
- Asteroid completo arranca: bootanimation, bloqueo, escritorio 480x800.
- Entrada: táctil, teclas y power (v2.5, confirmado por Raúl).
- Batería real 40% en log v2.4; 6/6 apps registradas entonces.
- v2.6: última versión buena c84f222 + parches S3, 8/8 apps con dex e icono:
  Inicio, Teléfono, Toby nav 1.3 real, Cámara, Wi-Fi, Actualizaciones,
  Bloqueo y Cubo 3D Java con classes.dex. Escritorio relleno con instaladas.

## Commits
- Asteroid-Rust apk-open: c84f222 base buena, 74ceb43 v2.5 entrada 16B,
  d8224d0 v2.6 última + apps (verificado en remoto).
- galaxy-s3mini-init: db0b033 v2.0, e294f17 v2.1, 6f6c43e v2.2,
  ab768b5 v2.3, 5492931 v2.4, y este commit v2.6 estado/notas.

## Artefacto
- asteroid-s3mini-twrp-v2.6.zip, 11.834.157 bytes, SHA-256 d471e255...
- El zip y los binarios (Asteroid 21,4 MB, APKs) NO van en este repo:
  el conector de GitHub solo sube texto UTF-8. Quedan en local de Raúl/Muse.

## Pendiente exacto
- Sin TLS/SQLite (compilación cruzada C armv7 pendiente).
- GPU Mali-400 sin usar: pintado por CPU al framebuffer MCDE.
- Instalador v2.5/v2.6 no simulado entero (sin qemu-arm): sintaxis y
  contenido verificados; v2.4 y anteriores sí simulados.
- Hora: RTC puede venir en 2012; se restaura hora guardada en cache/SD.
