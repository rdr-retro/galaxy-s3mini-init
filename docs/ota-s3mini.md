# OTA exclusiva del Galaxy S3 Mini

La ROM completa v2.8 arranca como versión OTA **28**. Las siguientes
actualizaciones usan 29, 30, etc. y se buscan exclusivamente en las
[releases de galaxy-s3mini-init](https://github.com/rdr-retro/galaxy-s3mini-init/releases).
Las etiquetas deben tener la forma `asteroid-ota-galaxy-s3mini-v29`.
El manifiesto firmado identifica `galaxy-s3mini`; la clave pública
Ed25519 propia es `8b6be305980ff8c305dd78323c4d87769136db84a462d35bb6d51505bc059cc2`.
Ni una release del M11 ni su firma se aceptan en esta variante.

La clave privada se guarda fuera de los repositorios con permisos 0600.
En este equipo está en
`/home/rdr/.local/share/asteroid/s3mini-ota-ed25519.pk8`; conservar una
copia segura es imprescindible para firmar las versiones futuras.

Para preparar la próxima OTA, cambiar la versión S3 Mini y su marca
`S3MINI_BUILD_ID` a `29` en `crates/galaxy-m11-init/src/main.rs`, compilar ARMv7 con las features
`tls,s3mini` y ejecutar:

```sh
tools/make-ota.sh /ruta/Asteroid-Rust-s3mini 29 28 \
  /ruta/android2rust-init /ruta/notas.txt \
  /ruta/s3mini-ota-ed25519.pk8 /ruta/salida-v29 \
  navegador.apk=/ruta/navegador.apk
```

La herramienta verifica firma, manifiesto y archivos. Los assets de
`salida-v29` se adjuntan a una release del repositorio S3 Mini con la
etiqueta indicada. Incluir solo el init y las APK modificadas; publicar
el conjunto completo agotaría el espacio de `/cache`. La herramienta
prepara los assets, no publica la release.

El código común de ASTEROID conserva su canal M11 cuando se compila sin
`s3mini`. En el S3 Mini, el init habilita el relevo OTA desde `/cache`
y la app Actualizaciones usa las releases y la clave de este modelo.
La descarga, el arranque y la recuperación OTA en hardware aún no se
han probado. La ROM completa v2.8 debe probarse antes de publicar una OTA.
Como prueba local se creó y verificó un manifiesto S3 Mini firmado para
la v28, con el init ARMv7 real; no se publicó porque es la versión base.
