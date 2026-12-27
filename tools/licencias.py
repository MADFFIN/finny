"""Escribe LICENCIAS-DE-TERCEROS.txt. Volver a pasarlo al cambiar las dependencias de Cargo.toml.

Uso: python tools/licencias.py [ruta al COPYING de NSIS]
"""
import json, os, subprocess, sys
from collections import defaultdict
from pathlib import Path

root = Path(__file__).parent.parent
nsis = Path(sys.argv[1] if len(sys.argv) > 1 else os.path.expandvars(r"%LOCALAPPDATA%\tauri\NSIS\COPYING"))


def run(*command):
    return subprocess.run(command, cwd=root, capture_output=True, check=True, encoding="utf-8").stdout


# Solo lo que acaba dentro del .exe: ni lo que se usa al compilar ni las macros.
target = "x86_64-pc-windows-msvc"
tree = run("cargo", "tree", "--locked", "--target", target, "-e", "normal,no-proc-macro", "--prefix", "none", "-f", "{p}|")
shipped = {line.split("|")[0].split(" (")[0] for line in tree.splitlines()}
texts = defaultdict(list)
for package in json.loads(run("cargo", "metadata", "--locked", "--format-version", "1"))["packages"]:
    name = f"{package['name']} v{package['version']}"
    if name not in shipped or package["name"] == "finny":
        continue
    # Todas se pueden usar con la MIT; si una no, hay que mirarla a mano.
    assert "MIT" in package["license"], f"{name}: {package['license']}"
    files = [f for f in Path(package["manifest_path"]).parent.iterdir() if f.name.upper().startswith("LICENSE")]
    mit = [f for f in files if "MIT" in f.name.upper()] or files
    assert len(mit) == 1, f"{name}: {files}"
    text = mit[0].read_text(encoding="utf-8").strip()
    assert "permission notice shall be included" in " ".join(text.split()), name
    texts[text].append(name)

line = "=" * 78
rust = run("rustc", "--print", "sysroot").strip()
mit = Path(rust, "share/doc/rust/licenses/MIT.txt").read_text(encoding="utf-8").strip()
parts = [
    "Finny lleva dentro código de otras personas. Estos son sus avisos y licencias.\n"
    "Finny includes code written by other people. These are their notices and licenses.\n"
    "La licencia de Finny está en / Finny's own license: https://github.com/MADFFIN/finny/blob/master/LICENSE"
]
for text, names in sorted(texts.items(), key=lambda item: item[1]):
    parts.append("\n".join(sorted(names)) + "\n\n" + text)
parts.append(
    "Biblioteca estándar de Rust / Rust standard library (https://www.rust-lang.org)\n"
    "MIT OR Apache-2.0\n\n" + mit.replace("<year> <copyright holders>", "The Rust Project Contributors")
)
parts.append("NSIS, en el instalador / in the installer (https://nsis.sourceforge.io)\n\n" + nsis.read_text(encoding="utf-8").strip())
out = f"\n\n{line}\n\n".join(parts) + "\n"
(root / "LICENCIAS-DE-TERCEROS.txt").write_text(out, encoding="utf-8", newline="\n")
print(len(shipped) - 1, "librerías,", len(texts), "textos distintos")
