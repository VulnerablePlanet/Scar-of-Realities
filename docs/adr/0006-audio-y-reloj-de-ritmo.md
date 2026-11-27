# ADR 0006: audio y reloj de la dimensión de ritmo

- Estado: aceptado (backend fijado; jitter pendiente de medir en el spike S2)
- Fecha: 2026-11-26

## Contexto

La dimensión de ritmo necesita un reloj alineado con el audio real. Usar
`Time::elapsed` acumula deriva frente al dispositivo de audio.

## Decisión

- Backend principal: `bevy_audio` (usa rodio/cpal, incluido en Bevy 0.20.1).
- Reloj de la canción: `AudioSink::position()` (verificado en `bevy_audio 0.20.1`:
  `fn position(&self) -> Duration { self.sink.get_pos() }`).
- `bevy_kira_audio = 0.27.1` (kira 0.12.6) queda disponible para mezclas complejas,
  pero no es requisito del reloj.

## Consecuencias

- La evaluación de notas se hace contra la posición del sink, no contra el frame.
- El spike S2 debe medir el jitter (p95 < 10 ms) antes de cerrar el diseño de la dimensión.
- Si el jitter es alto en Steam Deck, se evalúa kira con su propio streaming clock.