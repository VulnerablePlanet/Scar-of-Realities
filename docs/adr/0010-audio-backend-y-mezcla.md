# ADR 0010: Backend de audio, streaming y política de mezcla

- Estado: aceptado
- Fecha: 2026-11-29
- Contexto: dimensión 6 (ritmo) necesita música larga y mezcla dinámica; la
  investigación técnica está en `research/Investigención técnica de audio 1 y 2`,
  resumida en el TDD.

## Decisión

1. **El backend de audio es un detalle de `scar_audio`.** Dimensiones y kits
   solo ven mensajes (`MusicRequest`, `SfxRequest`, ...) y `SongClock`. Ningún
   tipo de Bevy Audio ni de Kira cruza esa frontera.
2. **`SongClock` es la frontera estable del reloj.** Expone la posición del
   audio real (nunca `Time`), más un `running` que indica si el backend
   confirma que la pista avanza, y un `epoch` que cambia con cada canción nueva.
   `running = false` no significa `0.0`: significa "posición no válida".
3. **No se migra a `bevy_kira_audio` 0.27.1 buscando streaming.** Su ruta
   pública de reproducción usa `StaticSoundData` (audio PCM completo en
   memoria). Una canción de 5 min estéreo f32 ocupa ~115 MB.
4. **Se mantiene `bevy_audio` durante el prototipo.** Para música larga de
   producción se evaluará Kira 0.12.6 directo con `StreamingSoundData` (Ogg
   Vorbis), que es la única ruta de streaming real verificada.
5. **La política de mezcla vive en `scar_audio`**, no en el backend: clases de
   prioridad, límites por grupo, ducking event-driven y admisión de voces. Kira
   no ofrece side-chain ni voice stealing equivalente a FMOD.

## Por qué

- Un backend intercambiable protege la regla de capas y permite migrar sin tocar
  gameplay.
- `sound_capacity = 128` de Kira es un límite de recursos, no un benchmark de
  voces: la selección debe ocurrir antes de reproducir.
- La posición del mixer no es la posición acústica en el oído: la latencia de
  salida se compensa con un offset calibrado aparte, no contaminando el reloj.

## Consecuencias

- Los tests headless no reproducen audio (no hay sink sin dispositivo): inyectan
  la posición del reloj.
- El presupuesto de voces (32 inicial, 48 estrés, 64 techo) es un punto de
  partida, no una medición: debe validarse en Steam Deck con un barrido
  reproducible de 16 a 128 voces.
- Pendiente de medir: deriva y jitter con `StreamingSoundData`, comportamiento
  durante un underrun, y offset acústico por dispositivo de salida.
