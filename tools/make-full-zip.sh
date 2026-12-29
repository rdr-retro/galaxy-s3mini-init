#!/bin/bash
# Uso: make-full-zip.sh VERSION SUPERVISOR BOOTPATCH ASTEROID APPS_DIR ASTEROID_SOURCE SALIDA.zip [ROM_M11.zip]
set -euo pipefail
[ "$#" -eq 7 ] || [ "$#" -eq 8 ] || { sed -n '2p' "$0"; exit 2; }
version=$1
supervisor=$(realpath "$2")
bootpatch=$(realpath "$3")
asteroid=$(realpath "$4")
apps=$(realpath "$5")
source_dir=$(realpath "$6")
out=$(realpath -m "$7")
m11=${8:-}
[ -z "$m11" ] || m11=$(realpath "$m11")
case "$version" in v[0-9]*.[0-9]*) ;; *) echo 'versión inválida' >&2; exit 2;; esac
for bin in "$supervisor" "$bootpatch" "$asteroid"; do
    file -b "$bin" | grep 'ELF 32-bit.*ARM.*statically linked' >/dev/null || { echo "$bin no es ARM32 estático" >&2; exit 1; }
done
for app in launcher telefono navegador camera wifi actualizaciones bloqueo cubo; do
    [ -s "$apps/$app.apk" ] || { echo "falta $apps/$app.apk" >&2; exit 1; }
done
[ -s "$source_dir/LICENSE" ] && [ -s "$source_dir/NOTICE" ] || { echo "faltan LICENSE/NOTICE de ASTEROID" >&2; exit 1; }
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
meta="$work/META-INF/com/google/android"
mkdir -p "$meta" "$work/asteroid/apps"
cp "$root/installer/update-binary" "$meta/update-binary"
: > "$meta/updater-script"
chmod 755 "$meta/update-binary"
cp "$supervisor" "$work/asteroid/init"
cp "$bootpatch" "$work/asteroid/bootpatch"
cp "$asteroid" "$work/asteroid/asteroid"
cp "$source_dir/LICENSE" "$source_dir/NOTICE" "$work/asteroid/"
printf "Fuente ASTEROID\nhttps://github.com/rdr-retro/Asteroid-Rust/tree/%s\n" "$(git -C "$source_dir" rev-parse HEAD)" > "$work/asteroid/SOURCE.txt"
printf "Fuente del supervisor e instalador\nhttps://github.com/rdr-retro/galaxy-s3mini-init/tree/%s\n" "$(git -C "$root" rev-parse HEAD)" >> "$work/asteroid/SOURCE.txt"
for app in launcher telefono navegador camera wifi actualizaciones bloqueo cubo; do
    cp "$apps/$app.apk" "$work/asteroid/apps/$app.apk"
done
if [ -n "$m11" ]; then
    [ -s "$m11" ] || { echo "falta ROM M11: $m11" >&2; exit 1; }
    printf 'ROM M11 de referencia: %s\nSHA-256: %s\n' "$(basename "$m11")" "$(sha256sum "$m11" | cut -d' ' -f1)" >> "$work/asteroid/SOURCE.txt"
else
    printf '%s\n' launcher.apk telefono.apk navegador.apk camera.apk wifi.apk actualizaciones.apk bloqueo.apk cubo.apk > "$work/asteroid/app-files.txt"
    du -bc "$work"/asteroid/apps/*.apk | tail -n 1 | awk '{print $1}' > "$work/asteroid/app-bytes.txt"
fi
chmod 755 "$work/asteroid/init" "$work/asteroid/bootpatch" "$work/asteroid/asteroid"
mkdir -p "$(dirname "$out")"
rm -f "$out"
(cd "$work" && zip -qr -X "$out" META-INF asteroid)
if [ -n "$m11" ]; then
    python3 "$root/tools/add-m11-apps.py" "$m11" "$out"
fi
unzip -tq "$out" >/dev/null
printf '%s  %s bytes  sha256 %s\n' "$out" "$(stat -c %s "$out")" "$(sha256sum "$out" | cut -d' ' -f1)"
