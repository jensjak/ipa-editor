#!/usr/bin/env python3
"""Erzeugt deploy/default.conf aus deploy/nginx.conf.in.

Trunk schreibt das Startskript (lädt das WebAssembly-Modul) direkt in die
index.html. Damit die Content-Security-Policy ohne 'unsafe-inline' auskommt,
wird dessen SHA-256-Prüfsumme in die Richtlinie eingesetzt. Außerdem werden
die großen Textdateien vorab mit gzip gepackt (gzip_static).

Aufruf im Wurzelverzeichnis: python3 scripts/nginx-conf.py [dist]
"""
import base64
import gzip
import hashlib
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parent.parent
dist = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else root / "dist"
html = (dist / "index.html").read_text(encoding="utf-8")

inline = [m.group(1) for m in re.finditer(r"<script(?![^>]*\bsrc=)[^>]*>(.*?)</script>", html, re.S)]
if len(inline) != 1:
    sys.exit(f"erwartet genau ein eingebettetes Skript in {dist / 'index.html'}, gefunden: {len(inline)}")
digest = base64.b64encode(hashlib.sha256(inline[0].encode("utf-8")).digest()).decode("ascii")

template = (root / "deploy" / "nginx.conf.in").read_text(encoding="utf-8")
if "@SCRIPT_HASH@" not in template:
    sys.exit("Platzhalter @SCRIPT_HASH@ fehlt in deploy/nginx.conf.in")
(root / "deploy" / "default.conf").write_text(template.replace("@SCRIPT_HASH@", f"sha256-{digest}"), encoding="utf-8")

packed = 0
for path in dist.rglob("*"):
    if path.suffix in {".wasm", ".js", ".css", ".html", ".svg", ".webmanifest"} and path.is_file():
        data = path.read_bytes()
        with open(f"{path}.gz", "wb") as raw, gzip.GzipFile(filename="", mode="wb", compresslevel=9, fileobj=raw, mtime=0) as out:
            out.write(data)
        packed += 1
print(f"deploy/default.conf geschrieben (sha256-{digest}), {packed} Dateien gepackt")
