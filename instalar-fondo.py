"""Instala lo necesario para que Verso sea fondo de pantalla (detrás de los iconos).

Uso, desde la carpeta del proyecto y con la app cerrada:
    python instalar-fondo.py

Agrega el plugin tauri-plugin-wallpaper (Rust y npm), lo registra y le da permiso.
Guarda una copia .bak de cada archivo que modifica a mano.
"""
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
TAURI = ROOT / "src-tauri"
PLUGIN_LINE = ".plugin(tauri_plugin_wallpaper::init())"


def run(args, cwd):
    exe = shutil.which(args[0])
    if not exe:
        sys.exit(f"No encontré '{args[0]}'. ¿Está instalado?")
    print(">", " ".join(args))
    if subprocess.run([exe, *args[1:]], cwd=cwd).returncode:
        sys.exit("Falló ese paso. Copiame el error de arriba.")


def tauri_minor():
    for lock in (TAURI / "Cargo.lock", ROOT / "Cargo.lock"):
        if lock.is_file():
            found = re.search(r'name = "tauri"\r?\nversion = "2\.(\d+)', lock.read_text(encoding="utf-8"))
            if found:
                return int(found.group(1))
    return None


def backup(path):
    copy = path.with_name(path.name + ".bak")
    if not copy.exists():
        shutil.copy2(path, copy)


def main():
    if not (ROOT / "package.json").is_file() or not (TAURI / "Cargo.toml").is_file():
        sys.exit("Poné este archivo en la carpeta del proyecto (donde está package.json).")

    builder = re.compile(r"(tauri::)?Builder::default\(\)")
    sources = [f for f in (TAURI / "src").rglob("*.rs") if builder.search(f.read_text(encoding="utf-8"))]
    if len(sources) != 1:
        sys.exit("No pude ubicar el 'Builder::default()'. Pasame main.rs y lib.rs.")

    version = "4.1.0" if (tauri_minor() or 12) >= 12 else "4.0.0"
    run(["cargo", "add", f"tauri-plugin-wallpaper@={version}"], TAURI)
    run(["cargo", "fetch"], TAURI)
    minor = tauri_minor()
    api = [f"@tauri-apps/api@~2.{minor}"] if minor else []
    run(["npm", "install", *api, f"tauri-plugin-wallpaper@{version}"], ROOT)
    if minor:
        run(["npm", "install", "-D", f"@tauri-apps/cli@~2.{minor}"], ROOT)

    source = sources[0]
    code = source.read_text(encoding="utf-8")
    if "tauri_plugin_wallpaper" not in code:
        backup(source)
        code = builder.sub(lambda m: f"{m.group(0)}\n        {PLUGIN_LINE}", code, count=1)
        source.write_text(code, encoding="utf-8")
        print("Plugin registrado en", source.relative_to(ROOT))

    capability = TAURI / "capabilities" / "verso-wallpaper.json"
    data = json.loads(capability.read_text(encoding="utf-8"))
    if "wallpaper:default" not in data["permissions"]:
        backup(capability)
        data["permissions"].append("wallpaper:default")
        capability.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    print("\nListo. Ahora corré:  npm run tauri dev")


if __name__ == "__main__":
    main()
