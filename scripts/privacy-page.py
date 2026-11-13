#!/usr/bin/env python3
"""Erzeugt crates/web/assets/privacy.html aus dem Datenschutztext der App.

Der Text steht nur einmal im Quelltext (PRIVACY_DE und PRIVACY_EN in
crates/web/src/texts.rs). Nach einer Änderung dort das Datum unten anpassen
und dieses Skript laufen lassen. Mit --check wird nur geprüft, ob die Seite
zum Text passt (für die CI).
"""
import html
import re
import sys
from pathlib import Path

STAND_DE = "13. November 2026"
STAND_EN = "13 November 2026"

ROOT = Path(__file__).resolve().parent.parent
TEXTS = ROOT / "crates/web/src/texts.rs"
PAGE = ROOT / "crates/web/assets/privacy.html"


def text(name: str) -> str:
    source = TEXTS.read_text(encoding="utf-8")
    return re.search(r"const " + name + r': &str = r#"(.*?)"#;', source, re.S).group(1)


def convert(markdown: str) -> str:
    """Der Text nutzt nur Absätze, Überschriften (##) und einfache Listen."""
    out = []
    for block in markdown.strip().split("\n\n"):
        lines = block.split("\n")
        if lines[0].startswith("## "):
            out.append(f"<h2>{html.escape(lines[0][3:])}</h2>")
        elif lines[0].startswith("- "):
            items = "".join(f"<li>{html.escape(line[2:])}</li>\n" for line in lines)
            out.append(f"<ul>\n{items}</ul>")
        else:
            out.append(f"<p>{html.escape(' '.join(lines))}</p>")
    joined = "\n".join(out)
    if re.search(r"[*_`\[\]|]", joined):
        sys.exit("Der Datenschutztext enthält Markdown, das dieses Skript nicht umsetzt.")
    return joined


TEMPLATE = """<!doctype html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Datenschutzerklärung / Privacy Policy – IPA-Editor</title>
<link rel="icon" href="icons/icon.svg" type="image/svg+xml">
<style>
/* Eigenständige Seite ohne Skripte, erzeugt von scripts/privacy-page.py. */
:root { color-scheme: light dark; --bg: #ebf5e1; --paper: #fbfdf8; --ink: #0a100d; --muted: #5c6f68; --line: #c0dfa1; --bar: #38433f; --bar-ink: #f1f6ec; --accent: #f6921e; }
@media (prefers-color-scheme: dark) { :root { --bg: #1b221f; --paper: #232c28; --ink: #dddbf1; --muted: #9fb0a8; --line: #3d4c46; } }
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--ink); font: 17px/1.6 system-ui, "Segoe UI", Roboto, "Noto Sans", sans-serif; }
header { background: var(--bar); color: var(--bar-ink); padding: 14px 20px; display: flex; align-items: center; gap: 12px; }
header b { display: inline-grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; background: var(--accent); color: #231300; font-size: 13px; }
header a { margin-left: auto; color: inherit; }
main { max-width: 46rem; margin: 0 auto; padding: 8px 20px 48px; }
section { background: var(--paper); border: 1px solid var(--line); border-radius: 12px; padding: 8px 24px 16px; margin-top: 20px; }
h1 { font-size: 1.5rem; margin: 16px 0 4px; }
h2 { font-size: 1.1rem; margin: 24px 0 4px; }
p, ul { margin: 8px 0; }
.meta { color: var(--muted); font-size: 0.9rem; }
</style>
</head>
<body>
<header><b>IPA</b><strong>IPA-Editor</strong><a href="#en" lang="en">English</a></header>
<main>
<section id="de">
<h1>Datenschutzerklärung</h1>
<p class="meta">für die App IPA-Editor · Stand: @STAND_DE@</p>
@DE@
</section>
<section id="en" lang="en">
<h1>Privacy Policy</h1>
<p class="meta">for the IPA Editor app · Last updated: @STAND_EN@</p>
@EN@
</section>
</main>
</body>
</html>
"""

page = (
    TEMPLATE.replace("@STAND_DE@", STAND_DE)
    .replace("@STAND_EN@", STAND_EN)
    .replace("@DE@", convert(text("PRIVACY_DE")))
    .replace("@EN@", convert(text("PRIVACY_EN")))
)
if "--check" in sys.argv:
    if PAGE.read_text(encoding="utf-8") != page:
        sys.exit("privacy.html passt nicht zum Text in texts.rs: python3 scripts/privacy-page.py laufen lassen.")
    print("privacy.html passt zum Text der App.")
else:
    PAGE.write_text(page, encoding="utf-8")
    print(f"{PAGE.relative_to(ROOT)} geschrieben ({len(page)} Zeichen).")
