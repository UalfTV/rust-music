"""Pide a Soloist la calidad más alta que permita tu cuenta.

Uso, con la app y Soloist cerrados:
    python calidad-soloist.py "CARPETA_DE_DATOS_DE_SOLOIST"

Usa claves internas que Spotify no documenta: pueden dejar de funcionar.
Hace una copia .bak de cada archivo antes de tocarlo.
"""
import shutil
import sys
from pathlib import Path

VALUES = {
    "audio.play_bitrate_enumeration": "5",
    "audio.play_bitrate_non_metered_enumeration": "5",
}

if len(sys.argv) != 2:
    sys.exit(__doc__)
root = Path(sys.argv[1]) / "settings"
files = [f for f in [root / "prefs", *root.glob("Users/*/prefs")] if f.is_file()]
if not files:
    sys.exit(f"No encontré archivos prefs dentro de {root}. Revisá la carpeta.")

for f in files:
    backup = f.with_name("prefs.bak")
    if not backup.exists():
        shutil.copy2(f, backup)
    lines = f.read_text(encoding="utf-8").splitlines()
    lines = [l for l in lines if l.split("=", 1)[0] not in VALUES]
    lines += [f"{k}={v}" for k, v in VALUES.items()]
    f.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("Listo:", f)
