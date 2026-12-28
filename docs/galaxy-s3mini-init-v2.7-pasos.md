# Galaxy S3 mini v2.7

El ZIP completo instala el supervisor, ASTEROID armv7 y ocho apps en
`/cache/android2rust`. El supervisor deja el fondo negro hasta que el
sistema muestra la bootanimation Wake up. Se eliminaron las pantallas
azules de «S3 MINI» y «CARGANDO». Los errores siguen apareciendo en rojo.

La compilación ARMv7 reduce los fotogramas de la animación a 432×432
con Lanczos3 y conserva los 139 fotogramas. En el S3 mini el objetivo
es 24 fps. Se mantiene la escala original en otros dispositivos.

Comprobar tras instalar con TWRP y sin borrar cache que la animación
aparece, que no hay pantalla azul y que el escritorio carga. Medir
fluidez en hardware y conservar el log de `asteroid-supervisor.log`
si se produce un error. El resultado en hardware queda por confirmar.
