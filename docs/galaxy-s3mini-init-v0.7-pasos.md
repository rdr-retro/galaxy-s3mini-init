# Asteroid-Rust v0.7 diagnóstico — Galaxy S3 mini (GT-I8190)

Retoma del bootloop v0.6 sin log. No es otra build a ciegas:
es un init diagnóstico para obtener el dato que falta.

Hallazgo: en v0.6 el log de etapas se escribía en ramdisk
antes de montar cache/SD; si el arranque moría antes de montar
storage, el log se perdía al reiniciar. Por eso no apareció
`asteroid-stage.log`.

Cambios v0.7:
- ETAPA 0 en kmsg nada más ejecutar el init, y cada etapa a
  kmsg además de a fichero.
- Storage (cache/SD) montado pronto, tras proc/sys/nodos, para
  que el log sea persistente desde la etapa 2.
- errno real de cada mount en el log (también los con timeout).
- Watchdog: si el hilo no arranca, magic close para que no
  mate el móvil en bucle.
- Pánicos logueados a kmsg/fichero.
- Instalador: verifica que el init es ELF32 ARM antes de tocar
  boot, deja `asteroid-install.log` en SD y avisa si el backup
  en SD no se confirma.

## Instalar (un paso)
Móvil cargando y backup en TWRP. TWRP 2.6.3.0 -> Install ->
`asteroid-s3mini-twrp-v0.7.zip` -> deslizar. Sin wipe cache.
Al arrancar deberías ver pantalla ASTEROID con ETAPA 6.
Si reinicia en bucle: foto de la pantalla (ETAPA N si se ve),
segundos hasta reiniciar, y `asteroid-stage.log` de SD/cache.
Salir: Vol arriba + Home + Power -> TWRP -> restaurar backup.

## Verificado aquí
Build armv7 musl estático, instalador simulado entero con
boot.img falso (instala, init ARM verificado, trailer Samsung
conservado, backup e install log en SD; init x86 rechazado sin
tocar boot). Hardware real sin probar: esto busca el dato,
no promete el arreglo.
