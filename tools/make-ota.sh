#!/bin/bash
# Uso: make-ota.sh FUENTE_ASTEROID VERSION MIN_BOOT INIT NOTAS.txt CLAVE_PRIVADA SALIDA [nombre.apk=ruta ...]
# Crea y verifica assets OTA S3 Mini; no publica ninguna release.
set -euo pipefail
[ "$#" -ge 7 ] || { sed -n '2p' "$0"; exit 2; }
source_dir=$(realpath "$1")
version=$2
min_boot=$3
init=$(realpath "$4")
notes=$(realpath "$5")
key=$(realpath "$6")
out=$(realpath -m "$7")
shift 7
root=$(cd "$(dirname "$0")/.." && pwd)
case "$version:$min_boot" in *[!0-9:]*|:*|*:) echo 'versiones OTA inválidas' >&2; exit 2 ;; esac
[ "$version" -gt "$min_boot" ] || { echo 'la OTA debe superar el arranque mínimo' >&2; exit 2; }
case "$key" in "$root"/*|"$source_dir"/*) echo 'la clave privada debe quedar fuera de los repositorios' >&2; exit 1 ;; esac
case "$out" in "$root"/*|"$source_dir"/*) echo 'los assets de la release deben quedar fuera de los repositorios' >&2; exit 1 ;; esac
[ ! -e "$out" ] || { echo 'la salida de la OTA debe ser una carpeta nueva' >&2; exit 1; }
file -b "$init" | grep 'ELF 32-bit.*ARM.*statically linked' >/dev/null || { echo 'init no es ARM32 estático' >&2; exit 1; }
strings -n 12 "$init" | grep -F "ASTEROID_S3MINI_VERSION=$version" >/dev/null || { echo "el init no declara la versión S3 Mini $version" >&2; exit 1; }
[ -s "$notes" ] || { echo 'faltan notas de la OTA' >&2; exit 1; }
expected=8b6be305980ff8c305dd78323c4d87769136db84a462d35bb6d51505bc059cc2
actual=$(cargo run --offline -q --manifest-path "$source_dir/Cargo.toml" -p asteroid-ota --features s3mini -- publica "$key")
[ "$actual" = "$expected" ] || { echo 'la clave no corresponde al S3 Mini' >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/apps"
cp "$init" "$work/init"
for spec in "$@"; do
    name=${spec%%=*}
    path=${spec#*=}
    case "$name" in
        *.apk) ;;
        *) echo "nombre APK inválido: $name" >&2; exit 2 ;;
    esac
    case "$name" in *[!a-z0-9._/-]*|/*|*..*|*//* ) echo "ruta APK inválida: $name" >&2; exit 2 ;; esac
    [ -s "$path" ] || { echo "falta APK: $path" >&2; exit 1; }
    mkdir -p "$work/apps/$(dirname "$name")"
    cp "$path" "$work/apps/$name"
done
mkdir -p "$(dirname "$out")"
cargo run --offline -q --manifest-path "$source_dir/Cargo.toml" -p asteroid-ota --features s3mini -- crear "$key" "$version" "$min_boot" "$notes" "$work" "$out"
echo "Etiqueta exclusiva S3 Mini: asteroid-ota-galaxy-s3mini-v$version"
