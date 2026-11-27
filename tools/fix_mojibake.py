"""Repara texto doblemente codificado (UTF-8 leído como cp1252) en archivos del repo.

Uso: python fix_mojibake.py [--apply] <archivos...>

Sin --apply solo informa. Con --apply escribe el archivo solo si el resultado
decodifica de forma limpia y reduce el número de caracteres de mojibake.
"""

import sys
from pathlib import Path

MARKERS = ("Ã", "Â", "â€", "ï¿½")


def count_markers(text: str) -> int:
    return sum(text.count(marker) for marker in MARKERS)


def repair(text: str) -> str:
    for _ in range(3):
        if count_markers(text) == 0:
            break
        try:
            candidate = text.encode("cp1252").decode("utf-8")
        except (UnicodeEncodeError, UnicodeDecodeError):
            break
        if count_markers(candidate) >= count_markers(text):
            break
        text = candidate
    return text


def main() -> int:
    args = sys.argv[1:]
    apply = "--apply" in args
    files = [Path(arg) for arg in args if arg != "--apply"]
    changed = 0
    for path in files:
        original = path.read_text(encoding="utf-8")
        fixed = repair(original)
        if fixed == original:
            continue
        changed += 1
        print(f"{path}: {count_markers(original)} -> {count_markers(fixed)} marcadores")
        if apply:
            path.write_text(fixed, encoding="utf-8", newline="")
    print(f"{changed} archivos {'reparados' if apply else 'a reparar'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
