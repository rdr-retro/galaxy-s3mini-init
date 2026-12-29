#!/bin/bash
# Uso: make-update-zip.sh VERSION ASTEROID SALIDA.zip FUENTE_ASTEROID [nombre.apk=ruta ...]
# ZIP de TWRP que solo cambia el sistema y las apps dadas; no toca boot.
set -euo pipefail
[ "$#" -ge 4 ] || { sed -n 2,3p "$0"; exit 2; }
version=$1 asteroid=$(realpath "$2") out=$(realpath -m "$3") source_dir=$(realpath "$4"); shift 4
root=$(cd "$(dirname "$0")/.." && pwd)
file -b "$asteroid" | grep 'ELF 32-bit.*ARM.*statically linked' >/dev/null || { echo "$asteroid no es ARM32 estático" >&2; exit 1; }
strings -n 12 "$asteroid" | grep -F "ASTEROID_S3MINI_VERSION=$version" >/dev/null || { echo "no declara la versión $version" >&2; exit 1; }
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
meta=$work/META-INF/com/google/android; mkdir -p "$meta" "$work/asteroid/apps"
cp "$asteroid" "$work/asteroid/asteroid"
cp "$source_dir/LICENSE" "$source_dir/NOTICE" "$work/asteroid/"
for a in "$@"; do cp "${a#*=}" "$work/asteroid/apps/${a%%=*}"; done
(cd "$work/asteroid" && find . -type f -printf '%s %P\n' | sort -k2 > "$work/t" && mv "$work/t" tamanos.txt)
need=$(( $(du -sk "$work/asteroid" | cut -f1) + 16384 ))
sed "s/@VERSION@/v$version/g; s/@NEED_KB@/$need/g" "$root/installer/update-system" > "$meta/update-binary"
: > "$meta/updater-script"; chmod 755 "$meta/update-binary"
rm -f "$out"; (cd "$work" && zip -qr -X "$out" META-INF asteroid); unzip -tq "$out" >/dev/null
printf '%s  %s bytes  sha256 %s\n' "$out" "$(stat -c %s "$out")" "$(sha256sum "$out" | cut -d' ' -f1)"
