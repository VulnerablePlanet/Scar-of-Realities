# Investigación técnica de audio para *Scar of Realities*

## Resumen ejecutivo

Para canciones de 3–5 minutos, **Kira 0.12.x con `StreamingSoundData` es la única de las opciones evaluadas que constituye streaming real desde archivo/disco**: decodifica gradualmente, reduce memoria frente a `StaticSoundData`, pero consume más CPU y puede introducir retardo al arrancar o hacer seek. citeturn462215search0turn462215search7  
El camino normal de **`bevy_kira_audio 0.27.1` no expone ese streaming**: su `AudioSource` y su ruta de reproducción usan `kira::sound::static_sound::StaticSoundData`, es decir, audio PCM completamente decodificado en memoria. citeturn729665search2turn729665search6turn642174search4  
El `bevy_audio` de Bevy 0.20.1 tampoco es “PCM precargado”: `AssetServer` mantiene el archivo como bytes y Rodio lo decodifica durante reproducción; eso evita un segundo buffer PCM completo, pero **el archivo comprimido o WAV entero sí permanece residente en memoria**, así que no es streaming desde disco. citeturn906469search0turn642174search8  
ADR 0006 sigue siendo correcto conceptualmente: el reloj debe derivarse del progreso real del motor de audio, no de `Time`; pero **`AudioSink::position()` sólo aplica a `bevy_audio`**. Si se pasa a Kira directo con streaming, habrá que reemplazar la implementación interna de `SongClock` por la posición del handle de Kira, preservando la API pública del proyecto. citeturn906469search1turn276389search6  
No existe en estas APIs una garantía documentada de precisión “±N ms respecto al sonido que llega al oído”: la posición representa avance dentro del renderer/mixer y no descuenta automáticamente la latencia de buffers, driver y DAC, por lo que esa compensación debe medirse por plataforma. citeturn630968search0turn439658search0  

**Recomendación:** mantener `scar_audio` y `SongClock` como frontera estable, usar el WAV corto actual mientras el gameplay de ritmo madura, y abrir un backend experimental de **Kira directo 0.12.6 para música larga en Ogg/Vorbis mediante streaming**, dejando SFX cortos como estáticos. No recomiendo migrar primero a `bevy_kira_audio 0.27.1` esperando resolver memoria de canciones largas, porque su ruta pública documentada usa `StaticSoundData`, no streaming. Además, su propia documentación advierte que no debe coexistir con la feature `audio` de Bevy, de modo que una migración desde `bevy_audio` debe plantearse como sustitución del backend, no como simple añadido. citeturn189997search2turn642174search5

## Estado exacto de versiones y compatibilidad

La matriz publicada de `bevy_kira_audio 0.27.1` declara compatibilidad entre **Bevy 0.20** y **bevy_kira_audio 0.27**. La dependencia declarada del crate es `kira = ^0.12.1`, por lo que `kira 0.12.6` satisface semver y es una resolución válida; la página de `kira 0.12.6` confirma además `cpal ^0.18.1` y `symphonia ^0.6.0` como dependencias. Esto permite justificar la combinación que tienes fijada, aunque la resolución exacta final sigue dependiendo de tu `Cargo.lock`. citeturn394083search2turn925342search5

Hay una distinción importante entre las tres rutas:

- **Bevy 0.20.1 / `bevy_audio`:** `AudioSource` contiene `Arc<[u8]>` con los bytes originales y crea un `rodio::Decoder<Cursor<AudioSource>>`; por tanto, el asset completo queda en RAM, pero la decodificación a samples ocurre mientras se consume la fuente. citeturn906469search0turn642174search8
- **bevy_kira_audio 0.27.1:** el backend clona un `StaticSoundData`, y ese tipo contiene `Arc<[Frame]>` con los frames de audio ya decodificados; Kira define explícitamente `StaticSoundData` como audio cargado entero en memoria. citeturn729665search6turn729665search4
- **Kira directo:** `StreamingSoundData` decodifica por fragmentos en un scheduler separado y está pensado específicamente para audio largo como música de fondo; sólo existe fuera de `wasm32`. citeturn462215search0turn462215search2turn462215search6

Una limitación de verificación relevante: la página raíz de docs.rs confirma **Kira 0.12.6**, pero algunas páginas de módulo que el índice web devuelve aparecen cacheadas como 0.12.4/0.12.5. Por ello, para nombres concretos de streaming he contrastado la API pública y el código fuente de la serie 0.12 y la página de crate 0.12.6; no atribuyo aquí ninguna firma que no esté visible en esa documentación. citeturn925342search5turn462215search0

## Comparativa de estrategias para música larga

| Estrategia | Memoria | Latencia de arranque | Complejidad | Reloj | Windows / Linux / Steam Deck / macOS |
|---|---:|---|---|---|---|
| **Kira directo `StreamingSoundData`** | Baja respecto a estático; buffer + estado + decoder, no canción PCM completa. citeturn462215search0turn462215search7 | Potencialmente mayor; Kira documenta retrasos al iniciar o hacer seek. citeturn462215search0 | Media/alta: backend propio dentro de `scar_audio`, manejo de path/asset y lifecycle | Debe leer posición del handle Kira; `AudioSink` deja de existir | Desktop soportado por Kira: Windows, macOS y Linux; streaming no disponible en wasm. citeturn462215search6 |
| **Bevy `AssetServer` + `bevy_audio`** | El archivo completo queda en RAM como bytes; no hay PCM completo persistente generado por Bevy. citeturn906469search0 | Normalmente baja una vez cargado el asset | Baja; ya lo usáis | `AudioSink::position()` existe y delega en Rodio `get_pos()`. citeturn906469search1 | Bevy/Rodio soportan WAV/Ogg/FLAC/MP3 según features; no depende del codec del SO. citeturn189997search3turn189997search5 |
| **bevy_kira_audio 0.27.1 normal** | Alta para temas largos: `StaticSoundData` contiene frames PCM completos. citeturn642174search4turn729665search4 | Predecible tras cargar, al precio de carga y RAM | Media; integración ECS cómoda | Su `PlaybackState` público expone posición en estados activos, pero sigue siendo ruta estática. citeturn925342search2turn925342search6 | Compatible con Bevy 0.20; Ogg por defecto y WAV mediante feature. citeturn189997search0turn189997search2 |
| **Segmentos encadenados** | Acotable: sólo 1–2 segmentos residentes | Puede ocultarse con preload del siguiente segmento | Alta: prefetch, transiciones, errores y sincronización | Riesgo de discontinuidad entre segmentos; hay que construir un reloj lógico global | Independiente del SO si el decoder funciona |
| **Mantener WAV de 8 s para prototipo** | Irrelevante hoy | Muy baja | Mínima | Conserva ADR 0006 sin cambios | Máxima simplicidad |
| **WAV largo en Bevy** | Coste cercano al tamaño del propio PCM porque el WAV suele contener PCM sin comprimir; el archivo entero queda residente. citeturn906469search0 | Baja tras carga | Baja | `AudioSink::position()` | Compatible si feature WAV está activa. citeturn189997search4 |

Como orden de magnitud, un estéreo PCM de 48 kHz/16-bit ocupa unos **192 kB/s**: cinco minutos son ~57,6 MB de archivo WAV. Si se transforma a frames estéreo `f32` como `StaticSoundData`, dos canales de 32 bits dan ~384 kB/s, es decir ~115 MB para cinco minutos, antes de allocator y metadatos. Ese cálculo explica por qué `bevy_kira_audio` estático es especialmente poco atractivo para varias canciones largas simultáneamente residentes; no es una cifra garantizada por la biblioteca sino aritmética de formato.

### Codecs y plataformas

En `bevy_kira_audio 0.27.1`, la feature `ogg` está activada por defecto y habilita en Kira tanto el contenedor Ogg como el decoder Vorbis; `wav` habilita `kira/pcm` y `kira/wav`. citeturn189997search0 En Kira 0.12.6, Symphonia es el decoder de formatos y sus features incluyen `ogg`, `vorbis`, `wav`, `pcm`, MP3 y FLAC entre otras. citeturn189997search6turn189997search7

Para vuestro objetivo, **Ogg/Vorbis es la opción práctica recomendada para música larga**: reduce mucho el tamaño residente o el ancho de banda de disco frente a WAV y está implementado en Rust por la cadena Kira/Symphonia, de modo que no depende de codecs multimedia instalados por el usuario en Windows, macOS o Linux. citeturn189997search0turn189997search6 WAV sigue siendo excelente para señales de prueba, clicks de calibración y SFX cortos, pero penaliza almacenamiento y RAM cuando el archivo completo es un asset residente. citeturn906469search0

A nivel de salida, Kira 0.12.6 usa CPAL 0.18.1. Esa versión tiene backends nativos para Windows, Linux y macOS; CPAL documenta WASAPI en Windows, CoreAudio en macOS y ALSA/Linux, con otros backends opcionales según compilación. citeturn120419search2turn120419search4 Para Steam Deck, el factor crítico no es compatibilidad del codec sino comportamiento bajo el stack Linux real del dispositivo: tamaño de buffer, scheduling del hilo y posibles underruns.

## Latencia y validez de `SongClock`

Con el backend actual, ADR 0006 sigue bien fundamentado: `AudioSink::position()` de Bevy 0.20.1 llama directamente a la posición que mantiene el player de Rodio. La documentación define esa posición como la del sonido que se está reproduciendo y tiene en cuenta cambios de velocidad/delay internos del source. citeturn906469search1turn906469search4 Esto es mejor que acumular `Time::delta()`, porque tras un frame gráfico perdido el reloj siguiente vuelve a consultar al audio en vez de integrar el error del juego.

Sin embargo, esa posición **no debe interpretarse como “sample que está saliendo ahora del altavoz”**. En Kira, el código de sonido estático actualiza la posición compartida al inicio de un ciclo de procesamiento usando el frame procesado por el renderer; por separado, CPAL entrega buffers al driver. Entre ese punto y la audición existen al menos el resto del buffer renderizado, buffers del backend/OS y hardware. citeturn630968search0turn439658search0 Por ello, para un juego de ritmo hay que distinguir:

**posición lógica del mixer** ≠ **posición acústica en el oído**.

No he encontrado en la documentación de Bevy 0.20.1, Rodio 0.20.1 ni Kira 0.12.6 una garantía de precisión absoluta del tipo “±1 ms” o “±5 ms” respecto a la salida audible. Sería incorrecto afirmarla. Las únicas granularidades defendibles sin medir son: el contador interno puede avanzar a resolución de sample/frame dentro del renderer, pero vuestra lectura ECS sólo ocurre cuando corre el sistema de Bevy, por lo que el `SongClock` observado por gameplay queda cuantizado además por la frecuencia de frame.

### Arranque

El primer segundo es el peor tramo para asumir sincronía perfecta. Con `bevy_audio`, el sink no existe hasta que la fuente empieza a reproducirse; antes de eso el sistema debe tratar `SongClock` como “not running” y no como `0.0` válido. citeturn394083search0 Con Kira streaming, la documentación avisa explícitamente de posibles retardos al inicio porque el decoder necesita preparar datos antes de alimentar el audio. citeturn462215search0 Por tanto, el evento lógico “MusicRequest recibido” no debe fijar `t=0` de gameplay; `t=0` debería establecerse cuando el backend confirme que la reproducción está avanzando.

Para una dimensión de ritmo, conviene además una pequeña fase de **arming**: cargar/abrir la canción, arrancar audio, esperar a observar una posición que avance monotónicamente durante varios ticks de audio, y sólo entonces habilitar scoring. Esto no añade deriva; evita puntuar durante el periodo transitorio.

### Frame perdido

Si el render pierde, por ejemplo, 80 ms, no conviene interpolar 80 ms con `Time`. El siguiente `Update` debe leer otra vez la posición de audio; así el gameplay “salta” directamente al tiempo real de la canción. Esto conserva la filosofía del ADR. Lo que sí cambia es que cualquier nota cuyo instante lógico cayó dentro de esos 80 ms deberá tratarse mediante una política de catch-up, porque el juego no tuvo oportunidad de evaluar ese frame.

### Underrun

Con streaming, un problema distinto es que el decoder o almacenamiento no entregue datos a tiempo. La documentación de streaming de Kira advierte que la lectura lenta puede producir hiccups; esa condición no equivale a un frame gráfico perdido. citeturn735317search1 Aquí hay que comprobar experimentalmente qué hace la posición observada durante un underrun en Kira 0.12.6: si se detiene con la reproducción, avanza con silencio o se resincroniza después. No encontré una garantía pública suficientemente explícita para atribuir un comportamiento concreto, de modo que debe formar parte de la campaña de medición.

## Esbozo de API compatible con las capas del proyecto

Lo siguiente es **API propia/pseudocódigo**, no API de Bevy ni de Kira. La idea es que `dimensiones` y capas superiores sigan viendo mensajes y `SongClock`; sólo `scar_audio` conoce qué backend hay debajo.

```rust
use std::time::Duration;
use bevy::prelude::*;

/// API pública de scar_audio.
/// La dimensión no necesita saber si debajo hay Bevy Audio o Kira.
#[derive(Message)]
pub struct MusicRequest {
    pub track: MusicTrackId,
    pub mode: MusicPlaybackMode,
}

#[derive(Message)]
pub struct StopMusic;

#[derive(Message)]
pub struct SfxRequest {
    pub clip: SfxId,
}

/// API propia: permite elegir política sin filtrar tipos del backend.
#[derive(Clone, Copy, Debug)]
pub enum MusicPlaybackMode {
    /// Para prototipo o clips cortos.
    Resident,
    /// Para canciones largas de producción.
    Streaming,
}

/// API pública estable según ADR 0006.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct SongClock {
    /// Posición lógica del audio/mixer.
    pub position: Duration,

    /// Sólo true cuando el backend confirma que la pista está avanzando.
    pub running: bool,

    /// Epoch incrementa en cada nueva canción para invalidar estados viejos.
    pub epoch: u64,
}

/// Estado interno de scar_audio; no cruza la frontera hacia dimensiones.
enum MusicBackendState {
    Stopped,

    // Pseudocódigo: con Bevy actual guardaría la entidad/sink.
    BevyResident {
        entity: Entity,
    },

    // Pseudocódigo: con Kira directo guardaría el handle de streaming.
    KiraStreaming {
        // handle: StreamingSoundHandle<...>,
    },
}

/// Sistema propio:
/// - nunca integra Time para obtener la posición;
/// - lee el backend cada frame;
/// - si no hay posición válida, marca running=false.
fn update_song_clock(
    mut clock: ResMut<SongClock>,
    backend: Res<MusicBackend>,
) {
    match backend.playback_position() {
        Some(position) => {
            clock.position = position;
            clock.running = true;
        }
        None => {
            clock.running = false;
        }
    }
}
```

Con **Bevy 0.20.1**, la implementación interna real puede seguir consultando `AudioSink::position() -> Duration`; esa API existe y está documentada. citeturn394083search0turn906469search1

Con **bevy_kira_audio 0.27.1**, existe `AudioInstance::state()` y su `PlaybackState` interno expone posiciones en sus estados activos; también existen `seek_to` y `seek_by`. citeturn925342search2turn925342search6 Pero esta ruta no resuelve streaming real porque el playback path usa `StaticSoundData`. citeturn729665search2turn729665search6

Con **Kira directo**, la API documentada sí incluye `StreamingSoundData` para decodificación incremental y `AudioManager::play` para reproducirlo. citeturn462215search0turn462215search7 No pondría tipos Kira en `core`, `kits` o `dimensiones`: el handle debe quedar confinado en `scar_audio`/soporte para no violar la jerarquía de capas.

Un punto de arquitectura importante es que `bevy_kira_audio` documenta que la feature `audio` por defecto de Bevy no es compatible con su plugin. Por tanto, no diseñaría una transición donde `bevy_audio` y `bevy_kira_audio::AudioPlugin` estén activos como dos backends normales simultáneos; una rama de prueba debería compilar uno u otro backend mediante feature de vuestro crate. citeturn394083search2turn189997search2

## Riesgos y plan de medición en Steam Deck

Los riesgos principales son cuatro: memoria real de assets, latencia de arranque del streaming, underruns bajo carga y diferencia entre la posición reportada y el audio físicamente audible. Kira documenta explícitamente el trade-off memoria/CPU del streaming y la posibilidad de retrasos de inicio/seek; el backend CPAL además expone una métrica de CPU del callback definida como tiempo usado dividido por tiempo disponible para rellenar un buffer, lo que es útil para detectar proximidad a stutter. citeturn462215search0turn439658search0

La decisión debería tomarse con una prueba reproducible en Steam Deck, no sólo con benchmarks de escritorio:

1. Crear una canción sintética de **5 minutos**, Ogg/Vorbis a 44.1 o 48 kHz estéreo, con un click de calibración exactamente cada segundo y una marca más fuerte en `t=0`. Crear también el mismo contenido en WAV PCM.
2. Medir RSS del proceso en cuatro escenarios: `bevy_audio` + Ogg, `bevy_audio` + WAV, `bevy_kira_audio` estático + Ogg y Kira streaming + Ogg. Registrar baseline antes de cargar, después de cargar y durante playback. La expectativa cualitativa, basada en las APIs, es: Bevy/Ogg ≈ tamaño comprimido residente; Bevy/WAV ≈ tamaño WAV residente; Kira estático ≈ frames PCM completos; Kira streaming ≪ PCM completo. citeturn906469search0turn729665search4turn462215search7
3. Medir **request-to-first-audio** en al menos 100 arranques desde cache fría y caliente. En Kira streaming, este dato es obligatorio porque la propia documentación avisa de startup delay. citeturn462215search0
4. Loguear por frame `Instant::now()`, `SongClock.position`, frame time y estado de backend. Introducir artificialmente frames de 16, 33, 50, 100 y 250 ms. La condición de éxito del ADR es que, al recuperar el juego, `SongClock` vuelva inmediatamente a la posición de audio sin acumular error proporcional al stall.
5. Saturar CPU/GPU y generar I/O concurrente mientras se reproduce el Ogg. Registrar glitches audibles y, si usáis Kira directo, el CPU usage del backend y errores de stream disponibles. citeturn439658search0
6. Para medir **posición vs salida audible**, usar loopback físico o un micrófono/entrada sincronizada: reproducir clicks conocidos, registrar simultáneamente el `SongClock` que el juego reporta cuando debería sonar el click y medir cuándo aparece realmente en la captura. El offset medio es latencia; la desviación estándar y percentiles p95/p99 son jitter. No usar sólo cronómetros del juego porque eso no mide la cola del dispositivo.
7. Repetir con altavoz interno, auriculares USB y, si aplica, Bluetooth. No asumir que una sola calibración cubre todos los dispositivos.
8. Definir criterios antes del test, por ejemplo: memoria máxima por pista, p95 de startup, cero underruns en 30 min y jitter acústico aceptable para vuestra ventana de scoring. Los umbrales deben salir del diseño del juego, no de una precisión teórica que las librerías no garantizan.

Mi criterio técnico sería: si Kira streaming mantiene cero underruns y memoria claramente inferior en Steam Deck, usarlo para música. Si el retardo inicial es variable pero estable una vez arrancado, se puede absorber con la fase de arming. Si el jitter acústico depende mucho del dispositivo, mantener ADR 0006 pero añadir un **`output_latency_offset` calibrado** separado de `SongClock.position`, sin contaminar el reloj base.

## Fuentes y APIs verificadas

**Bevy 0.20.1 / `bevy_audio`**: `AudioSink`, `AudioSinkPlayback::position`, `AudioSource`, `PlaybackSettings`. La implementación de `AudioSink::position` delega en `Player::get_pos()`. citeturn394083search0turn394083search1turn906469search1turn189997search3  
URL versionada: `https://docs.rs/bevy_audio/0.20.1/bevy_audio/`

**Rodio 0.20.1**: decoder usado por Bevy y `Player`/posición; features de WAV/Vorbis/MP3/FLAC. citeturn906469search8turn189997search5turn906469search6  
URL versionada: `https://docs.rs/rodio/0.20.1/`

**bevy_kira_audio 0.27.1**: compatibilidad con Bevy 0.20, features `ogg`/`wav`, `AudioInstance`, `PlaybackState`, ruta interna basada en `StaticSoundData`. citeturn394083search2turn189997search0turn925342search2turn729665search6  
URL versionada: `https://docs.rs/bevy_kira_audio/0.27.1/bevy_kira_audio/`

**Kira 0.12.6**: crate verificado, dependencia `symphonia ^0.6.0`, `cpal ^0.18.1`; la rama 0.12 documenta `StreamingSoundData` como streaming gradual desde archivo/cursor sólo en desktop y `StaticSoundData` como audio completo en memoria. citeturn925342search5turn462215search7  
URL versionada: `https://docs.rs/kira/0.12.6/kira/`

**CPAL 0.18.1**: backend de salida usado por Kira 0.12.6; targets Windows/Linux/macOS y configuración de backends. citeturn120419search2turn120419search4  
URL versionada: `https://docs.rs/cpal/0.18.1/cpal/`

**Conclusión técnica final:** para *Scar of Realities*, el diseño más consistente con memoria limitada, ADR 0006 y fronteras de capas es **`SongClock` estable + backend intercambiable**, manteniendo `bevy_audio` durante prototipo y evaluando **Kira 0.12.6 directo con `StreamingSoundData`** para música de producción. `bevy_kira_audio 0.27.1` sigue siendo útil como integración ECS de Kira para audio estático, pero, según su implementación pública verificada, no es actualmente el camino adecuado si el requisito principal es streaming real de canciones largas desde disco. citeturn729665search6turn462215search7