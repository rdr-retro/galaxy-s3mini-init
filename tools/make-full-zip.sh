#!/bin/bash
# Uso: make-full-zip.sh VERSION SUPERVISOR BOOTPATCH ASTEROID APPS_DIR ASTEROID_SOURCE SALIDA.zip
set -euo pipefail
[ "$#" -eq 7 ] || { sed -n '2p' "$0"; exit 2; }
version=$1
supervisor=$(realpath "$2")
bootpatch=$(realpath "$3")
asteroid=$(realpath "$4")
apps=$(realpath "$5")
source_dir=$(realpath "$6")
out=$(realpath -m "$7")
case "$version" in v[0-9]*.[0-9]*) ;; *) echo 'versión inválida' >&2; exit 2;; esac
for bin in "$supervisor" "$bootpatch" "$asteroid"; do
    file -b "$bin" | grep -q 'ELF 32-bit.*ARM.*statically linked' || { echo "$bin no es ARM32 estático" >&2; exit 1; }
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
printf "Fuente del supervisor\nhttps://github.com/rdr-retro/galaxy-s3mini-init\n" >> "$work/asteroid/SOURCE.txt"
for app in launcher telefono navegador camera wifi actualizaciones bloqueo cubo; do
    cp "$apps/$app.apk" "$work/asteroid/apps/$app.apk"
done
chmod 755 "$work/asteroid/init" "$work/asteroid/bootpatch" "$work/asteroid/asteroid"
mkdir -p "$(dirname "$out")"
rm -f "$out"
(cd "$work" && zip -qr -X "$out" META-INF asteroid)
unzip -tq "$out" >/dev/null
printf '%s  %s bytes  sha256 %s\n' "$out" "$(stat -c %s "$out")" "$(sha256sum "$out" | cut -d' ' -f1)"
