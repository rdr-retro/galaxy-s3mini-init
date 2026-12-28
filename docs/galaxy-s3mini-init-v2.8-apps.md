# Galaxy S3 Mini v2.8: apps del M11

Origen local: `asteroid-rust-galaxy-m11-v96-completa.zip`. El empaquetador
incluye sus APK en la variante S3 Mini y deduplica las que son idénticas a
las apps base. Toby Nav 1.3 se compila desde `asteroid-apps/navegador` de
ASTEROID con `toby.png` del repositorio Toby-webkit del mismo autor.

Las APK con bibliotecas exclusivamente ARM64 viajan archivadas en
`asteroid/unsupported/`; no se instalan ni se muestran en el lanzador.
`asteroid/app-files.txt` enumera las que se extraen a `/cache`.
Con la ROM M11 v96 local se contaron 36 APK: 32 quedan listados para instalar en el S3 Mini
(incluidas las ocho base), cinco son duplicados idénticos y siete archivos
pertenecen a cuatro apps solo ARM64. Los 32 APK ocupan 386.792.051 bytes.
La falta de bibliotecas ARM64 no demuestra que las demás apps funcionen:
API, memoria, gráficos y hardware siguen pendientes de prueba en el S3 Mini.

Conviene leer el ZIP desde la SD externa. El instalador comprueba el modelo y el
espacio libre de `/cache`, extrae binarios mínimos a `/tmp`, copia cada APK
sin descomprimir el conjunto completo en RAM y conserva los APK adicionales
del usuario. Solo al final cambia el directorio de apps activo y parchea
`boot`. No borrar `/cache` después de instalar.
