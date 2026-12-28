#!/usr/bin/env python3
"""Añade los APK del ZIP M11 sin descomprimirlos todos en disco."""

import hashlib
import io
import re
import sys
import zipfile
from collections import defaultdict
from pathlib import PurePosixPath


def abis(apk: bytes) -> set[str]:
    with zipfile.ZipFile(io.BytesIO(apk)) as app:
        return {
            name.split("/")[1]
            for name in app.namelist()
            if name.startswith("lib/") and name.endswith(".so") and len(name.split("/")) >= 3
        }


def main(m11_name: str, out_name: str) -> None:
    groups: dict[str, list[zipfile.ZipInfo]] = defaultdict(list)
    with zipfile.ZipFile(m11_name) as m11, zipfile.ZipFile(out_name, "a") as out:
        prefix = "system/apps/"
        for info in m11.infolist():
            if not info.filename.startswith(prefix) or not info.filename.endswith(".apk"):
                continue
            rel = info.filename[len(prefix):]
            parts = PurePosixPath(rel).parts
            if (not parts or any(part in ("", ".", "..") for part in parts)
                    or len(parts) > 2 or not re.fullmatch(r"[a-zA-Z0-9._/-]+", rel)):
                raise ValueError(f"ruta APK inesperada: {info.filename}")
            group = parts[0]
            groups[group].append(info)

        core = sorted(name[len("asteroid/apps/"):] for name in out.namelist()
                      if name.startswith("asteroid/apps/") and name.endswith(".apk"))
        installed = list(core)
        installed_bytes = sum(out.getinfo("asteroid/apps/" + name).file_size for name in core)
        existing = {hashlib.sha256(out.read("asteroid/apps/" + name)).digest()
                    for name in core}
        unsupported: list[str] = []
        duplicates: list[str] = []
        replaced: list[str] = []
        for group, entries in sorted(groups.items()):
            payloads = [(entry.filename[len(prefix):], m11.read(entry)) for entry in entries]
            native = set().union(*(abis(data) for _, data in payloads))
            arm32 = bool(native & {"armeabi", "armeabi-v7a"})
            unsupported_group = bool(native) and not arm32
            for rel, data in payloads:
                if unsupported_group:
                    out.writestr("asteroid/unsupported/" + rel, data,
                                 compress_type=zipfile.ZIP_DEFLATED, compresslevel=1)
                    unsupported.append(rel)
                    continue
                if rel == "z17-actualizaciones.apk":
                    out.writestr("asteroid/replaced/" + rel, data,
                                 compress_type=zipfile.ZIP_DEFLATED, compresslevel=1)
                    replaced.append("z17-actualizaciones.apk -> actualizaciones.apk (canal S3 Mini)")
                    continue
                digest = hashlib.sha256(data).digest()
                if digest in existing:
                    duplicates.append(rel)
                    continue
                if "asteroid/apps/" + rel in out.namelist():
                    raise ValueError(f"nombre APK ocupado con otro contenido: {rel}")
                out.writestr("asteroid/apps/" + rel, data,
                             compress_type=zipfile.ZIP_DEFLATED, compresslevel=1)
                installed.append(rel)
                installed_bytes += len(data)
                existing.add(digest)
        out.writestr("asteroid/app-files.txt", "\n".join(installed) + "\n")
        out.writestr("asteroid/app-bytes.txt", str(installed_bytes) + "\n")
        out.writestr("asteroid/unsupported.txt",
                     "Solo ARM64; archivadas, no instaladas en el S3 Mini ARM32:\n"
                     + "\n".join(unsupported) + "\n")
        out.writestr("asteroid/duplicates.txt",
                     "Ya incluidas con el mismo contenido:\n"
                     + "\n".join(duplicates) + "\n"
                     + "Sustituida por la variante S3 Mini:\n" + "\n".join(replaced) + "\n")
        print(f"M11: {len(groups)} grupos, {len(installed)} APK para instalar, "
              f"{len(unsupported)} APK solo ARM64 archivadas, "
              f"{len(duplicates)} idénticas y {len(replaced)} sustituida")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("uso: add-m11-apps.py ROM_M11.zip SALIDA.zip")
    main(sys.argv[1], sys.argv[2])
