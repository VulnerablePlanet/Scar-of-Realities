"""Compara dos capturas del spike de estilo y resume las diferencias.

Uso: python compare_captures.py <imagen_a> <imagen_b>
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image


def main() -> int:
    if len(sys.argv) != 3:
        print("uso: compare_captures.py <a.png> <b.png>")
        return 2
    a = np.asarray(Image.open(Path(sys.argv[1])).convert("RGB"), dtype=np.float32)
    b = np.asarray(Image.open(Path(sys.argv[2])).convert("RGB"), dtype=np.float32)
    if a.shape != b.shape:
        print(f"tamaños distintos: {a.shape} vs {b.shape}")
        return 1
    diff = np.abs(a - b).mean(axis=2)
    changed = (diff > 8.0).mean() * 100.0
    print(f"resolución: {a.shape[1]}x{a.shape[0]}")
    print(f"diferencia media: {diff.mean():.3f} (0-255)")
    print(f"píxeles cambiados (>8): {changed:.1f}%")
    print(f"brillo medio A: {a.mean():.2f}  B: {b.mean():.2f}")
    print(f"saturación media A: {(a.max(axis=2) - a.min(axis=2)).mean():.2f}  B: {(b.max(axis=2) - b.min(axis=2)).mean():.2f}")
    out = Path("spike_style_diff.png")
    Image.fromarray((np.clip(diff * 3.0, 0, 255)).astype(np.uint8)).save(out)
    print(f"mapa de diferencias: {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
