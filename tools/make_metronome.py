"""Genera un metrónomo WAV determinista para el spike de ritmo.

Uso: python make_metronome.py <salida.wav> [bpm] [segundos]
"""

import math
import struct
import sys
import wave


def main() -> int:
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/audio/metronome_120bpm.wav"
    bpm = float(sys.argv[2]) if len(sys.argv) > 2 else 120.0
    duration = float(sys.argv[3]) if len(sys.argv) > 3 else 8.0
    sample_rate = 48000
    beat = 60.0 / bpm
    frames = bytearray()
    for i in range(int(sample_rate * duration)):
        t = i / sample_rate
        phase = t % beat
        envelope = math.exp(-phase * 40.0)
        click = math.sin(2.0 * math.pi * 1000.0 * phase) * envelope
        accent = 1.0 if int(t / beat) % 4 == 0 else 0.6
        value = int(max(-1.0, min(1.0, click * accent)) * 32767)
        frames += struct.pack("<h", value)
    with wave.open(out, "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(sample_rate)
        handle.writeframes(bytes(frames))
    print(f"wav generado: {out} ({bpm} bpm, {duration}s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
