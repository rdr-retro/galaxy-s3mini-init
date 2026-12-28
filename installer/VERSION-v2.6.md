# Instalador S3 mini v2.6

Zip TWRP asteroid-s3mini-twrp-v2.6.zip (binario, no en repo por límite
texto del conector). Instala sistema+apps en /cache/android2rust y
parchea boot preservando cabecera/cmdline/trailer golden exactos.
Un paso: backup en TWRP, Install zip, sin wipe cache, reinicia.
Supervisor nostdlib PID1: monta SD y cache p23 nodo bloque 060666,
crea /dev completo, lanza Asteroid como hijo, ERROR legible 480x800,
log persistente cache/SD, máximo 2 intentos sin bucle rápido.
