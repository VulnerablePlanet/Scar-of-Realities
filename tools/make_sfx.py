"""Genera efectos de sonido cortos deterministas para el prototipo.

Uso: python make_sfx.py [carpeta_salida]

Genera WAV mono 48 kHz:
  shoot.wav      - disparo: chirp descendente corto
  hit.wav        - impacto: ruido breve con envolvente
  explode.wav    - explosión: ruido con cola larga
  pickup.wav     - recogida: dos tonos ascendentes
  jump.wav       - salto: chirp ascendente
  checkpoint.wav - checkpoint: arpegio de tres tonos

Son placeholders funcionales: el diseño de sonido final es trabajo de audio.
"""

import math
import random
import struct
import sys
import wave
from pathlib import Path

SAMPLE_RATE = 48000


def envelope(i: int, n: int, decay: float) -> float:
    t = i / n
    return math.exp(-t * decay) * (1.0 - t)


def tone(freq_start: float, freq_end: float, seconds: float, decay: float) -> list[float]:
    n = int(SAMPLE_RATE * seconds)
    out = []
    phase = 0.0
    for i in range(n):
        t = i / max(n - 1, 1)
        freq = freq_start + (freq_end - freq_start) * t
        phase += 2.0 * math.pi * freq / SAMPLE_RATE
        out.append(math.sin(phase) * envelope(i, n, decay))
    return out


def noise(seconds: float, decay: float, seed: int) -> list[float]:
    random.seed(seed)
    n = int(SAMPLE_RATE * seconds)
    return [random.uniform(-1.0, 1.0) * envelope(i, n, decay) for i in range(n)]


def mix(*tracks: list[list[float]]) -> list[float]:
    length = max(len(track) for track in tracks)
    out = [0.0] * length
    for track in tracks:
        for i, value in enumerate(track):
            out[i] += value
    peak = max(abs(value) for value in out) or 1.0
    return [value / peak * 0.85 for value in out]


def write_wav(path: Path, samples: list[float]) -> None:
    frames = b"".join(
        struct.pack("<h", int(max(-1.0, min(1.0, s)) * 32767)) for s in samples
    )
    with wave.open(str(path), "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(SAMPLE_RATE)
        handle.writeframes(frames)


def main() -> int:
    out_dir = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("assets/audio/sfx")
    out_dir.mkdir(parents=True, exist_ok=True)

    sounds = {
        "shoot": mix(tone(900.0, 300.0, 0.12, 6.0)),
        "hit": mix(noise(0.15, 8.0, seed=1)),
        "explode": mix(noise(0.45, 3.0, seed=2), tone(160.0, 40.0, 0.45, 3.0)),
        "pickup": mix(tone(660.0, 990.0, 0.18, 4.0)),
        "jump": mix(tone(300.0, 700.0, 0.16, 5.0)),
        "checkpoint": mix(
            tone(523.0, 523.0, 0.3, 3.0),
            [0.0] * (SAMPLE_RATE // 8) + tone(659.0, 659.0, 0.3, 3.0),
            [0.0] * (SAMPLE_RATE // 4) + tone(784.0, 784.0, 0.35, 3.0),
        ),
    }
    for name, samples in sounds.items():
        path = out_dir / f"{name}.wav"
        write_wav(path, samples)
        print(f"{path} ({len(samples) / SAMPLE_RATE:.2f}s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
