# Investigación técnica de audio para *Scar of Realities*

## Resumen ejecutivo

1. **Recomendación:** migrar `scar_audio` a `bevy_kira_audio 0.27.1` y modelar `Music`, `Sfx`, `Voice` y opcionalmente `Ui` como canales separados, dejando toda la política de ducking y voice limiting dentro de `scar_audio`. `bevy_kira_audio` 0.27.1 está alineado con Bevy 0.20 y permite controlar volumen y efectos por canal con transiciones suaves. citeturn393694search0turn427059search0  
2. Para el ducking, no usaría un compresor side-chain: **Kira 0.12.6 no expone en su compresor una entrada side-chain documentada**; usaría control explícito del volumen del canal Music mediante tweens. citeturn728093search3turn807446search0  
3. Punto de partida: voz → música **−10 dB**, ataque **30 ms**, hold **150 ms**, release **350 ms**; SFX críticos → música **−5 dB**, ataque **20 ms**, hold **60 ms**, release **220 ms**. Son valores de diseño propuestos, no defaults de Kira.  
4. No existe una cifra pública verificable que permita afirmar “Steam Deck soporta X voces Kira sin glitches”; el valor `128` de `bevy_kira_audio` es una **capacidad por defecto**, no un benchmark. Propongo comenzar con **32 SFX audibles**, probar 48 y 64, y fijar el presupuesto final a partir de mediciones reales en Deck. citeturn427059search2turn444224search0  
5. El gestor de voces debería descartar antes de reproducir, usando **clase de prioridad → audibilidad/distancia → antigüedad**, porque alcanzar la capacidad de Kira produce `SoundLimitReached`; Kira/bevy_kira_audio no documentan un sistema automático equivalente a la virtualización/voice stealing de FMOD. citeturn797286search3turn797286search7  

**Recomendación concreta:** canales Kira + política propia ligera en `scar_audio`. No construiría un mezclador DSP desde cero y tampoco mantendría como solución final el ducking aplicado directamente al `AudioSink` actual de `bevy_audio`.

## APIs verificadas y límites reales de las versiones fijadas

La compatibilidad documentada de `bevy_kira_audio 0.27.1` incluye Bevy `0.20`; la propia crate declara que los sonidos pueden reproducirse en canales y que cada canal puede cambiar volumen, playback rate y panning de todos sus sonidos. También advierte que el feature `bevy_audio` de Bevy no es compatible con el plugin y debe desactivarse al usarlo. citeturn393694search0turn427059search7

**API verificada, `bevy_kira_audio 0.27.1`:**

- `AudioChannel<T>::set_volume(&self, volume: impl Into<Decibels>) -> TweenCommand<'_, FadeIn>` existe. El `TweenCommand` resultante permite `fade_in(AudioTween)` o `linear_fade_in(Duration)`. Para reducciones asociadas a `stop()`/`pause()` existe la variante `FadeOut`; en `set_volume`, el tipo retornado es `FadeIn`, aunque semánticamente también puede dirigirse a un valor más bajo. citeturn427059search0turn807446search2
- `AudioTween::new(Duration, AudioEasing)` y `AudioTween::linear(Duration)` existen; el tween por defecto dura 10 ms y usa easing lineal. citeturn807446search0turn807446search2
- `AudioTrack::sound_capacity(NonZeroUsize)` existe y configura el máximo de sonidos del track; `AudioTrack::sub_track_capacity(...)` también existe. citeturn728093search2turn797286search6
- `AudioSettings { sound_capacity, sub_track_capacity }` debe insertarse antes de `AudioPlugin` y no puede modificarse en runtime; su default actual es 128/128 para el main track. citeturn427059search2turn797286search0
- `AudioInstance::state()` existe y retorna `PlaybackState`; `PlaybackState::position()` devuelve `Option<f64>` con la posición de reproducción real reportada por el `StaticSoundHandle` de Kira. Esto es la vía correcta para conservar el espíritu de ADR 0006 después de migrar: **seguir obteniendo la posición del reproductor de audio, nunca de `Time`**. citeturn439583search2turn439583search5
- El `StaticSoundHandle` subyacente de Kira posee `position() -> f64`. `bevy_kira_audio` 0.27.1 no publica directamente ese handle, pero construye su `PlaybackState` leyendo precisamente dicha posición. citeturn439583search2turn439583search5

URLs versionadas de referencia: `https://docs.rs/bevy_kira_audio/0.27.1/`, `https://docs.rs/kira/0.12.6/`, y para el backend actual `https://docs.rs/bevy/0.20.1/bevy/audio/struct.AudioSink.html`. En Bevy 0.20.1, `AudioSink` sigue siendo el objeto de control de una reproducción y la API `AudioSinkPlayback` expone la posición. citeturn393694search3turn393694search14

Un punto importante: aunque Kira incluye un `CompressorBuilder`, su interfaz documentada en esta versión ofrece threshold, ratio, attack, release, makeup y mix, pero **no una entrada side-chain**. Por ello no afirmaría que `CompressorBuilder` pueda implementar “SFX/Voice side-chain → Music”; esa función no está documentada en Kira 0.12.6. citeturn728093search3

## Comparativa de estrategias de mezcla dinámica

| Opción | Implementación | Riesgo | Calidad / control | Juicio para *Scar of Realities* |
|---|---:|---:|---|---|
| **Canales `bevy_kira_audio` + política de ducking en `scar_audio`** | Bajo–medio | Bajo–medio | Alto | **Recomendada.** Music/SFX/Voice quedan aislados; `set_volume` + `AudioTween` son APIs verificadas. citeturn427059search0turn807446search0 |
| **Mixer/policy propio por capas sobre Kira** | Medio | Medio | Muy alto | Útil si “mixer propio” significa scheduler/policy de prioridades y ducking. No conviene reimplementar el DSP/mixer de Kira, que ya dispone de tracks, efectos y sends. citeturn393694search22turn728093search4 |
| **Uso directo de `kira::TrackHandle`/send tracks** | Medio–alto | Medio–alto | Muy alto | Técnicamente potente (`set_volume`, sends, subtracks), pero introduce una segunda abstracción junto al plugin y más código backend dentro de `scar_audio`. citeturn427059search5turn393694search1 |
| **Ducking manual del `AudioSink` actual de música (`bevy_audio`)** | Muy bajo | Medio | Bajo–medio | Buen prototipo, mala solución estructural: acopla ducking a una instancia musical concreta y dificulta voz, buses, categorías y crossfades. `AudioSink` permite control de playback, pero no es un bus. citeturn393694search3turn393694search27 |

La alternativa que denominaría “mixer propio por capas” merece una precisión: **sí recomiendo una capa propia de decisión**, pero no una capa propia de mezcla PCM. Es decir, `scar_audio` decide qué sonidos sobreviven, calcula prioridad, mantiene los duckers activos y manda los cambios de volumen; Kira realiza la reproducción y mezcla.

Los canales de `bevy_kira_audio` están implementados sobre tracks de Kira; un `AudioTrack` puede llevar una cadena de efectos y configurarse como track del canal mediante `add_audio_channel_with_track`. Esto permite mantener separación conceptual entre Music/SFX/Voice sin que las dimensiones conozcan nada del backend. citeturn728093search2turn728093search6

## Ducking y prioridad de SFX

Usaría ducking **event-driven**, no análisis de amplitud. Cuando `scar_audio` acepta una voz o un SFX marcado como `DuckingClass::Critical`, activa una solicitud de duck. El nivel efectivo de Music sería el duck más fuerte actualmente activo. Al terminar el evento, el duck queda en hold durante un intervalo corto y después vuelve a 0 dB mediante un tween.

Punto de partida que probaría en mezcla:

| Fuente que domina | Atenuación de Music | Ataque | Hold | Release | Motivo |
|---|---:|---:|---:|---:|---|
| Dialogue / narration | **−10 dB** | **30 ms** | **150 ms** | **350 ms** | La inteligibilidad debe dominar sin que la música “bombee”. |
| Critical gameplay SFX | **−5 dB** | **20 ms** | **60 ms** | **220 ms** | Hace emerger hit/parry/alert sin vaciar la mezcla. |
| UI / ordinary SFX | **0 dB** | — | — | — | No justificaría duck general. |
| Cinematic / accessibility voice | **−12 dB** | **25 ms** | **200 ms** | **450 ms** | Perfil opcional cuando la inteligibilidad es prioritaria. |

Estas cifras son **presets de diseño propuestos**, no límites ni defaults de Kira. Como referencia de orden de magnitud, herramientas de audio generalistas exponen attack/release precisamente para evitar cambios abruptos; por ejemplo, el compresor de Unity documenta attack de 10–200 ms y release de 20–1000 ms, mientras que middleware de juegos usa mecanismos explícitos de ducking y recuperación. citeturn856099search6turn856099search8

No utilizaría un hold mediante `Time` para estimar duración de la canción; eso no afecta ADR 0006. El hold del **control de mezcla** sí puede ser un temporizador de gameplay, porque no representa la posición musical. La regla crítica se conserva: cualquier sincronización con la canción se deriva exclusivamente de `AudioSink::position()` hoy y, tras migrar, de `PlaybackState::position()`/posición del handle Kira. citeturn393694search14turn439583search5

Para los SFX solapados aplicaría la misma idea de los sistemas de concurrencia de middleware maduros: primero una prioridad gruesa y después audibilidad. FMOD ordena sus voces con prioridad y, entre voces de igual prioridad, puede usar audibilidad; sus políticas de stealing incluyen oldest, furthest y quietest. Unreal ofrece igualmente `Stop Lowest Priority`, `Stop Farthest`, `Stop Quietest` y combinaciones con oldest. Es una buena referencia conceptual, aunque **esas funciones no existen en Kira** y deben implementarse en `scar_audio`. citeturn856099search0turn856099search1turn856099search5

Propongo cuatro clases, deliberadamente pocas: `Critical`, `Important`, `Normal`, `Ambient`. Una posible puntuación interna sería:

```text
score =
    class_weight
  + user_priority
  - distance_penalty
  - age_penalty
  - repetition_penalty
```

No usaría distancia como regla absoluta para todo. Un parry del jugador, aviso de daño, UI o voz debe ganar a un sonido ambiental aunque este último esté físicamente más cerca. La recomendación de no proliferar prioridades también coincide con FMOD: demasiados niveles pueden degradar el comportamiento basado en audibilidad. citeturn856099search0

Para evitar ametralladoras de eventos idénticos añadiría además límites **por grupo**: por ejemplo, pasos del mismo actor `max 2`, impactos de una misma clase `max 4–6`, loops ambientales similares `max 2–4`. Cuando se exceda el grupo, reemplazaría primero el más lejano o el más antiguo según categoría. Esto es política propia; no es una API de Kira.

## Presupuesto de voces y prueba reproducible en Steam Deck

No encontré una medición pública y reproducible de **Kira 0.12.6 + bevy_kira_audio 0.27.1 en Steam Deck** que permita afirmar un número universal de voces libres de glitches. Por tanto, decir “Deck soporta 64/128 voces” como hecho sería inventar una cifra. `bevy_kira_audio` configura 128 sonidos por defecto en el main track, pero eso es un límite de recursos, no una garantía temporal o de CPU. citeturn427059search2turn797286search0

Steam Deck LCD tiene una CPU Zen 2 de 4 núcleos/8 hilos a 2,4–3,5 GHz y APU limitada a 4–15 W; la variante OLED sigue usando Zen 2 4c/8t con el mismo rango de frecuencia. Esto convierte el presupuesto de CPU de audio en una decisión que debe validarse en hardware, especialmente mientras juego, física y render están bajo carga. citeturn444224search0turn444224search3

Como **presupuesto inicial, no benchmark**, empezaría con:

- **32 SFX audibles** como objetivo normal.
- **48 SFX** como nivel de estrés esperado.
- **64 SFX** como hard ceiling inicial del track SFX.
- Music: 1–2 voces; Voice: 4–8; UI: 4–8, con presupuestos separados para evitar que una tormenta de SFX mate diálogo o interfaz.

El límite de `sound_capacity` debe situarse **por encima** del presupuesto que la política intenta mantener, porque alcanzar la capacidad no provoca voice stealing inteligente. En Kira el intento puede devolver `PlaySoundError::SoundLimitReached`; en `bevy_kira_audio` el código del backend registra un warning si Kira rechaza el sonido. citeturn797286search3turn797286search7

La política de admisión que propondría es: si hay hueco, reproducir; si no hay hueco, buscar la voz activa con menor prioridad efectiva. Sólo reemplazarla si la nueva es materialmente más importante. Para empates, usar `quietest/estimated_gain`, luego distancia y finalmente oldest. Los SFX `Critical` y la voz nunca deberían competir en el mismo pool que ambiente.

La prueba Deck debería ser reproducible y ejecutarse con build `--release`, escena gráfica realista y las mismas rutas de assets que el juego. Haría barridos de **16, 24, 32, 48, 64, 96 y 128 voces**, tanto con WAV residentes como con los formatos finales previstos. Cada nivel se mantiene al menos varios minutos; se registra audio callback/xrun si el backend lo permite, tiempo de frame, CPU de proceso y cualquier discontinuidad audible. Después se repite con 3D/spatial habilitado, porque `bevy_kira_audio` sólo documenta actualmente espacialización limitada a volumen y panning derivados de emisor/receptor, y ese trabajo adicional debe formar parte de la medición real. citeturn728093search4

El criterio de aceptación que usaría no es “no oí glitches una vez”, sino: cero dropouts/xruns durante la ventana de stress, frame-time sin degradación problemática y margen de CPU de audio suficiente para una escena peor que la nominal. El número publicado internamente después de esa prueba ya sí podrá llamarse **budget medido en Deck**.

## Esbozo de API compatible con la arquitectura

El siguiente bloque es **pseudocódigo propio del proyecto**, no una copia de API existente. Los mensajes y tipos `SfxPriority`, `DuckingProfile`, `ActiveVoice`, etc. serían de `scar_audio`; las dimensiones sólo emiten mensajes y no conocen Kira.

```rust
// PSEUDOCÓDIGO DE SCAR_AUDIO.
// Los nombres de mensajes son propuesta de arquitectura, no APIs de Kira.

#[derive(Message)]
pub struct SfxRequest {
    pub path: AssetPath<'static>,
    pub gain_db: f32,

    // Prioridad semántica decidida por gameplay.
    // No contiene tipos de bevy_kira_audio.
    pub priority: SfxPriority,

    // Posición opcional para puntuar distancia antes de admitir la voz.
    pub position: Option<Vec3>,

    // Permite aplicar límites a familias repetitivas:
    // footsteps, impacts, ambience, etc.
    pub concurrency_group: Option<SfxGroup>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SfxPriority {
    Ambient,
    Normal,
    Important,
    Critical,
}

#[derive(Message)]
pub struct VoiceRequest {
    pub path: AssetPath<'static>,
    pub gain_db: f32,

    // La voz solicita ducking fuerte de Music.
    pub duck_music: bool,
}

#[derive(Message)]
pub struct AudioDuckRequest {
    pub target: AudioBus,
    pub profile: DuckingProfile,
    pub token: DuckToken,
}

#[derive(Message)]
pub struct AudioDuckRelease {
    pub token: DuckToken,
}

#[derive(Clone, Copy)]
pub enum AudioBus {
    Music,
    Sfx,
    Voice,
    Ui,
}

#[derive(Clone, Copy)]
pub enum DuckingProfile {
    CriticalSfx, // -5 dB, 20 ms attack, 60 ms hold, 220 ms release
    Dialogue,    // -10 dB, 30 ms attack, 150 ms hold, 350 ms release
}

#[derive(Resource)]
pub struct VoiceBudget {
    // Presupuesto inicial; debe sustituirse por cifra medida en Deck.
    pub max_sfx_voices: usize, // comenzar en 32
}

#[derive(Resource)]
pub struct ActiveSfxVoices {
    voices: Vec<ActiveVoice>,
}

struct ActiveVoice {
    // Handle interno sólo dentro de scar_audio.
    // Tras integrar Kira podría envolver Handle<AudioInstance>.
    instance: AudioInstanceId,

    priority: SfxPriority,
    estimated_gain_db: f32,
    distance_m: Option<f32>,
    started_seq: u64,
    group: Option<SfxGroup>,
}
```

La selección puede permanecer completamente backend-agnostic:

```rust
fn admit_sfx(
    request: &SfxRequest,
    active: &mut ActiveSfxVoices,
    budget: &VoiceBudget,
    listener: Vec3,
) -> AdmissionDecision {
    // 1. Aplica límites por grupo antes del límite global.
    // 2. Calcula prioridad efectiva y distancia.
    // 3. Si hay hueco, Play.
    // 4. Si no, compara con la peor voz existente.
    // 5. Sólo roba voz si la nueva tiene mayor valor perceptual.

    todo!("política propia de scar_audio")
}
```

Y sólo el adaptador Kira ejecutaría reproducción/mezcla. Aquí sí aparecen APIs verificadas de `bevy_kira_audio 0.27.1`: `AudioChannel<T>::set_volume`, `AudioTween::linear`, canales tipados y `AudioTrack::sound_capacity`. citeturn427059search0turn728093search2turn807446search0

```rust
// ESBOZO de integración: comprobar imports exactos al implementar.
// Las llamadas señaladas como verificadas existen en bevy_kira_audio 0.27.1.

#[derive(Resource)]
struct MusicChannel;

#[derive(Resource)]
struct SfxChannel;

#[derive(Resource)]
struct VoiceChannel;

fn apply_music_duck(
    music: Res<AudioChannel<MusicChannel>>,
    duck: Res<EffectiveMusicDuck>,
) {
    use std::time::Duration;

    let target_db = duck.target_db;

    if duck.engaging {
        // API verificada:
        // AudioChannel<T>::set_volume(...)
        // TweenCommand<FadeIn>::linear_fade_in(...)
        music
            .set_volume(target_db)
            .linear_fade_in(Duration::from_millis(duck.attack_ms));
    } else {
        music
            .set_volume(0.0)
            .linear_fade_in(Duration::from_millis(duck.release_ms));
    }
}
```

La semántica del nombre `linear_fade_in` puede parecer extraña al bajar volumen, pero es el método que `TweenCommand<'_, FadeIn>` ofrece en esta versión para `set_volume`; no inventaría un supuesto `set_volume(..., Tween)` en `AudioChannel`, porque esa firma corresponde a `kira::TrackHandle`, no a `bevy_kira_audio::AudioChannel`. citeturn427059search0turn427059search5turn807446search2

Para ADR 0006, conservaría un recurso explícito que encapsule la fuente de reloj musical:

```rust
// PSEUDOCÓDIGO DEL PROYECTO.
#[derive(Resource)]
pub struct MusicPlaybackClock {
    instance: Handle<AudioInstance>,
}

fn read_music_position(
    clock: Res<MusicPlaybackClock>,
    instances: Res<Assets<AudioInstance>>,
) -> Option<f64> {
    // APIs verificadas en bevy_kira_audio 0.27.1:
    // AudioInstance::state()
    // PlaybackState::position()
    instances
        .get(&clock.instance)?
        .state()
        .position()
}
```

Esto reemplaza **la fuente concreta** `bevy_audio::AudioSink::position()` durante la migración, pero no cambia la regla arquitectónica: el reloj sigue procediendo del backend de audio y nunca de `Time`. `PlaybackState::position()` se construye a partir de `StaticSoundHandle::position()` en el código de `bevy_kira_audio`. citeturn439583search2turn439583search5

## Riesgos y verificaciones antes de implementar

El riesgo más importante es la **migración del reloj musical**. Antes de retirar `bevy_audio`, hay que repetir exactamente la prueba que sustentó ADR 0006 usando `AudioInstance::state().position()` y comprobar deriva, jitter, pausa/reanudación, seek, looping y cambio de playback rate. La API existe, pero no debe asumirse que sus características temporales serán idénticas al `AudioSink` actual sin medirlas. citeturn439583search0turn439583search5

Segundo, `bevy_kira_audio` exige que el audio de Bevy no esté habilitado simultáneamente. Eso convierte la migración en un cambio de backend, no en “añadir Kira al lado”. Conviene comprobar feature unification en todo el workspace para asegurar que ningún crate vuelve a activar accidentalmente `bevy_audio`. citeturn427059search7

Tercero, no confiar en `sound_capacity = 128` como mecanismo de prioridad. Es un límite duro de recursos; cuando se alcanza, Kira puede rechazar el sonido y `bevy_kira_audio` sólo registra el fallo. La selección debe ocurrir antes, dentro de `scar_audio`. citeturn797286search3turn797286search7

Cuarto, comprobar que los canales configurados tienen capacidades propias suficientes. `AudioSettings::sound_capacity` se refiere al main track; los channel tracks pueden definir su propia `sound_capacity`, y los sonidos con efectos propios también consumen subtracks hasta que termina su tail. Eso puede introducir límites inesperados si se añaden reverbs/delays por instancia. citeturn427059search3turn728093search7

Quinto, medir el coste de espacialización real. La documentación de `bevy_kira_audio 0.27.1` describe su soporte espacial como limitado a cambios automáticos de volumen y panning basados en emisor/receptor; no hay que asumir HRTF, occlusion o spatial audio completo. citeturn728093search4

Sexto, validar clicks y “pumping” con material real. Los 20–30 ms de attack y 220–450 ms de release propuestos son deliberadamente conservadores, pero el ajuste correcto depende del envelope real de música, voz y SFX. El test debe incluir diálogos encadenados, ráfagas de impactos y transiciones donde múltiples duck requests se solapan.

Finalmente, añadiría dos pruebas automatizadas alrededor de la política: una que demuestre que un `Critical` reemplaza a un `Ambient` cuando el pool está lleno, y otra que confirme que Voice nunca es rechazada por saturación de SFX. Esto protege la regla de arquitectura actual: gameplay sólo emite intención; **`scar_audio` sigue siendo el único dueño de reproducción, mezcla, prioridades y backend**.