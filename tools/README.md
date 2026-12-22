# tools — instalador TWRP GT-I8190

Pendiente v0.2, tras inventario en hardware: instalador que copia
el sistema a `/cache/asteroid`, parchea el ramdisk del boot
(solo `/init`, kernel intacto), verifica SHA-256 antes de escribir
y aborta sin tocar el boot si algo falta. TWRP 2.6.3.0: shell
antigua, scripts POSIX simples, sin bashismos.
