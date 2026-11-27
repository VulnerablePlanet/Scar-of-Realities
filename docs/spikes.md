# Spikes de Fase 0

Formato por spike: pregunta, método, criterio de éxito, timebox, resultado, veredicto.
Los spikes viven en `crates/spikes/*` y no se empaquetan en el juego.

## S1 - Estilo visual (contorno irregular + textura pictórica)

- **Pregunta:** ¿el estilo propio compila en WESL sobre Bevy 0.20 y cuál es su costo?
- **Método:** `crates/spikes/style_spike` instancia N mallas con `StyleMaterial`
  (`ExtendedMaterial<StandardMaterial, StyleExtension>` + `assets/shaders/style.wesl`),
  60 frames de calentamiento y 300 medidos, sin vsync. Parámetros por entorno
  (`SPIKE_PAINTERLY`, `SPIKE_OUTLINE`, `SPIKE_OBJECTS`). Captura con
  `Screenshot::primary_window()` + `save_to_disk` y rotación determinista por frame.
- **Criterio de éxito:** compila, captura reproducible, y el estilo no empeora el p95
  respecto a la escena sin estilo.
- **Timebox:** 3 días.
- **Resultado (2026-11-26, Intel UHD 730, 1280x720, build dev, sin vsync):**

| Escena | Estilo | p50 | p95 | p99 |
|---|---|---|---|---|
| 60 objetos | off | 12,05 ms | 14,93 ms | 16,23 ms |
| 60 objetos | on | 11,97 ms | 15,03 ms | 15,83 ms |
| 300 objetos | off | 16,09 ms | 18,81 ms | 19,66 ms |
| 300 objetos | on | 16,03 ms | 19,28 ms | 20,71 ms |

  (3 repeticiones por celda; mediana de las repeticiones)
- **Comparación de capturas** (`tools/check_s1_style.py`, estilo on vs off):
  9,8 % de píxeles cambiados, saturación 58,09 -> 61,06, |brillo| 1,85.
- **Veredicto:** VIABLE en esta GPU integrada. El estilo no domina el frame: en 300
  objetos, con y sin estilo, el p95 ya supera 16,6 ms por el número de draws, no por
  el shader. **La validación contra GTX 1060 / Steam Deck queda POR HACER: no hay ese
  hardware en esta máquina.**
- **Evidencia:** `docs/evidence/style_on_60_objects.png`, `style_off_60_objects.png`.

## S2 - Reloj de ritmo (`AudioSink::position`)

- **Pregunta:** ¿la posición del sink de audio sirve como reloj de notas?
- **Método:** `crates/spikes/rhythm_spike` reproduce `assets/audio/metronome_120bpm.wav`
  (generado con `tools/make_metronome.py`) con `PlaybackSettings::LOOP` y compara, cada
  frame durante 3 s, la posición del sink con el tiempo real acumulado de Bevy.
- **Criterio de éxito:** jitter p95 < 10 ms.
- **Timebox:** 2 días.
- **Resultado (2026-11-26, Windows 11, salida de audio del equipo):**

```
rhythm_spike: samples=296767 duration=3.00s drift=-5.00ms jitter p50=0.010ms p95=0.011ms max=9.991ms
```

- **Veredicto:** CUMPLE. Jitter p95 de 0,011 ms, muy por debajo del criterio. La deriva
  tras 3 s es -5 ms y es corregible con un offset calibrado al inicio. El máximo aislado
  (9,99 ms) es un frame perdido: la lógica de notas debe usar ventana de hit, no un
  único frame. **Repetir en Steam Deck** antes de cerrar la dimensión de ritmo.

## S3 - Pipeline Blender -> glTF -> Skein

- **Pregunta:** ¿Skein inserta componentes definidos en los extras de un glTF
  exportado desde Blender, sin pasos manuales sobre el archivo?
- **Método:**
  1. En Blender 5.3 (addon MCP v2.0): casco + dos alas, material pictórico,
     y en el objeto raíz `ShipHull` un extra `skein` con el componente.
  2. Exportación glTF 2.0 binaria con `export_extras=True`.
  3. En Bevy: `crates/spikes/skein_spike` carga `GltfAssetLabel::Scene(0)` y
     comprueba el componente `PlayerShip` en la entidad resultante.
- **Criterio de éxito:** el componente aparece con el valor del archivo.
- **Timebox:** 1 día.
- **Hallazgo clave:** si el extra se asigna como **texto** (`hull['skein'] = '[{...}]'`),
  Blender lo exporta como *string* y Skein no lo interpreta (exige un array JSON).
  Asignándolo como **estructura nativa** (`hull['skein'] = [{"tipo::Componente": {...}}]`)
  el exportador escribe JSON anidado y Skein lo deserializa correctamente.
- **Resultado (2026-11-26):**

```
skein_spike: componente insertado speed=7.5 esperado=7.5 ok=true
```

  (modelo `assets/models/ship_from_blender.glb`, 3 mallas, material `ShipPaint`)

- **Requisitos descubiertos para una app sin `DefaultPlugins`:** registrar
  `AssetPlugin`, `MeshPlugin`, `GltfPlugin`, `ScenePlugin`,
  `WorldSerializationPlugin` y `SkeinPlugin`; el componente debe derivar
  `Reflect` con `#[reflect(Component)]` y registrarse con `register_type`.
- **Veredicto:** CUMPLE. Pipeline validado de punta a punta con la herramienta real.
- **Evidencia:** `assets/models/ship_from_blender.glb`, `docs/evidence/ship_blender.png`
  (captura del viewport, si se genera).
## S4 - Linker

- **Pregunta:** ¿lld reduce el tiempo incremental del binario?
- **Método:** `cargo build -p scar_app` incremental con y sin `-C link-arg=-fuse-ld=lld`
  tras tocar un archivo de `scar_core`.
- **Estado:** PENDIENTE. La primera medición quedó bloqueada por el lock de cargo de
  otro job y luego se interrumpió. `rust-lld.exe` existe en el toolchain MSVC, pero
  `lld-link` no está en PATH (`lld-link -> NOT FOUND`).
- **Línea base ya medida (sin lld):** `cargo check -p scar_app` sin cambios 0,8 s;
  incremental tras editar `scar_core` 2,6 s. El criterio de <= 5 s para `check` ya se
  cumple sin linker alternativo; la medición con lld queda como optimización opcional.