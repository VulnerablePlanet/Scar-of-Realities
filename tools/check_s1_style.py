"""Verifica numéricamente el resultado del spike S1.

Requisitos:
- las capturas con estilo y sin estilo difieren (el shader hace algo visible),
- la saturación no cae al activar el estilo (la paleta se satura, no se apaga),
- el brillo medio no cambia en más de 10 niveles (no hay artefactos de iluminación).

Uso: python check_s1_style.py <off.png> <on.png>
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

MIN_CHANGED_PERCENT = 5.0
MAX_BRIGHTNESS_DELTA = 10.0


def main() -> int:
    if len(sys.argv) != 3:
        print("uso: check_s1_style.py <off.png> <on.png>")
        return 2
    off = np.asarray(Image.open(Path(sys.argv[1])).convert("RGB"), dtype=np.float32)
    on = np.asarray(Image.open(Path(sys.argv[2])).convert("RGB"), dtype=np.float32)
    if off.shape != on.shape:
        print(f"FAIL: tamaños distintos {off.shape} vs {on.shape}")
        return 1
    diff = np.abs(off - on).mean(axis=2)
    changed = (diff > 8.0).mean() * 100.0
    saturation_off = (off.max(axis=2) - off.min(axis=2)).mean()
    saturation_on = (on.max(axis=2) - on.min(axis=2)).mean()
    brightness_delta = abs(on.mean() - off.mean())
    checks = {
        f"píxeles cambiados {changed:.1f}% >= {MIN_CHANGED_PERCENT}%": changed >= MIN_CHANGED_PERCENT,
        f"saturación on {saturation_on:.2f} >= off {saturation_off:.2f} * 0.9": saturation_on >= saturation_off * 0.9,
        f"|brillo| {brightness_delta:.2f} <= {MAX_BRIGHTNESS_DELTA}": brightness_delta <= MAX_BRIGHTNESS_DELTA,
    }
    for name, ok in checks.items():
        print(f"{'OK  ' if ok else 'FAIL'} {name}")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())