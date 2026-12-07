# Fase 2 - Vertical Slice

## Objetivo

Una dimensión con calidad final de principio a fin: arte, UI, audio, Eco y
guardado funcionando. Elegida: dimensión 4 (carrera contra IAs).

## Entregables y estado

| Entregable | Estado | Evidencia |
|---|---|---|
| Kit de carreras (circuito, checkpoints, IA, rubber-banding) | hecho | `crates/kits/racing` |
| Dimensión 4: carrera contra 3 IAs, 2 vueltas, posición final | hecho | `crates/dims/dim_04` |
| IA comparada: máquina de estados vs behavior tree | decidido (FSM) | `docs/adr/0009-ia-corredores-fsm.md` |
| Dificultad por `MultiverseNoise` sin duplicar lógica | hecho | `scar_core::noise` + kit |
| HUD y toasts | hecho | `crates/ui` |
| Render del slice: `StyleMaterial`, instancing, culling, LODs (`VisibilityRange`) y contorno S1B-05 | hecho (texturas procedurales en runtime; KTX2/BCn pendiente para assets en disco) | `crates/art_style/src/procedural.rs`, `crates/dims/dim_04` |
| Guardado versionado con migraciones y autoguardado ECS | hecho | `crates/save` |
| Tests visuales con diff de imágenes | pendiente | requiere CI con GPU o llvmpipe (ADR 0008) |
| Costo real por dimensión (horas de arte + código) | pendiente | medir al cerrar el slice |

## Decisión: FSM frente a behavior tree para la IA de corredores

- FSM: estados `SeekingCheckpoint -> CompletingLap -> Finished`, datos por
  corredor, testeable sin ECS completo.
- BT: justificable con comportamientos compuestos (huir, adelantar, decidir
  atajos) y varios agentes compartiendo árbol.
- Decisión: FSM ahora; si el slice pide decisiones tácticas, se evalúa BT con
  medición, no por preferencia.

## Rubber-banding

Parámetro en datos, no en código: `MultiverseNoise` escala la velocidad de la IA
entre 0,85x y 1,15x. Con más ruido la IA aprieta más; nunca supera el rango fijado
para mantener la carrera justa.

## Presupuesto

Pendiente de medir en el slice con la escena representativa de carrera
(draw calls, frame time, VRAM) contra docs/presupuestos.md en hardware mínimo
(GTX 1060 / Steam Deck).

## Criterio de salida

Slice jugable dentro del presupuesto en hardware mínimo y costo real por dimensión
medido para proyectar producción. Requiere playtest y hardware objetivo.

## Correcciones de esta pasada (problemas reales)

1. **IA de corredores bloqueada**: `AiRacer.next_checkpoint` era un duplicado de
   `RaceProgress.next_checkpoint` que nunca se actualizaba: la IA apuntaba al
   mismo checkpoint indefinidamente. Ahora `AiRacer` no guarda el objetivo y
   `ai_steer` deriva su estado de `RaceProgress` (única fuente de verdad).
   Tests: `ai_targets_the_checkpoint_from_race_progress`, `finished_ai_stops`.
2. **`dim04_check_finish` inútil y engañoso**: reseteaba el estado de la IA a
   `SeekingCheckpoint` en cada frame y no marcaba `Finished`. Eliminado.
3. **Conflicto de input en el Hub**: el eje vertical usaba `Interact`/`Boost`,
   así que pulsar Enter para entrar a una dimensión también movía la nave hacia
   arriba. Ahora usa `TurnRight`/`TurnLeft`.
## Segundo slice: dimensión 3 (plataformas con física)

| Entregable | Estado | Evidencia |
|---|---|---|
| Kit de plataformas: gravedad, salto, coyote time, jump buffer, colisión AABB | hecho | `crates/kits/platforming` |
| Dimensión 3: suelo, escalones, meta, reset al caer, temporizador | hecho (prototipo) | `crates/dims/dim_03` |
| Tests headless: aterrizaje, salto, buffer de salto, llegada a meta, limpieza | hecho | `cargo test -p scar_kit_platforming -p scar_dim_03` |

Nota de test: en headless `Time<Fixed>` no avanza sola con `run_system_once`;
el test avanza el reloj a mano (`advance_by`) para simular un paso real de
`FixedUpdate`. Sin eso, `dt` era 0 y los tests fallaban por su propio montaje.
## Tercer slice: kit de puzle

| Entregable | Estado | Evidencia |
|---|---|---|
| Rejilla deslizante (Sokoban) como datos puros, con mapa ASCII | hecho | `crates/kits/puzzle` |
| Comprobación de solubilidad acotada (BFS determinista) | hecho | `Grid::is_solvable` |
| Canales de interruptores -> puertas | hecho | `ChannelStates`, `Switch`, `Door` |
| Tests: parseo, rechazo de mapas inválidos, muros, empuje, solubilidad, canales | hecho | 9 tests en verde |

El kit está preparado para las dimensiones 2 (placas/puertas) y 7 (puzle de
perspectiva/rejilla), que aún no tienen dimensión propia implementada.
## Cuarto slice: kits de sigilo y ritmo

| Entregable | Estado | Evidencia |
|---|---|---|
| Sigilo: patrulla (`Patrol`), cono de visión, cobertura (segmento-AABB), escalada de alerta (`Calm` -> `Suspicious` -> `Alert`) y reinicio | hecho | `crates/kits/stealth` (10 tests) |
| Ritmo: chart, ventanas de acierto, combo, precisión, expiración de notas | hecho | `crates/kits/rhythm` (7 tests) |

El reloj de la canción NO está en el kit: la dimensión de ritmo le pasa la posición
de `AudioSink` (ADR 0006), porque `Time` deriva contra el dispositivo de audio.

## Quinto slice: dimensión 2 (placas y puertas)

| Entregable | Estado | Evidencia |
|---|---|---|
| Dimensión 2: 2 canales (2 placas + 1 placa), 2 puertas, meta final | hecho (prototipo) | `crates/dims/dim_02` (4 tests) |

Problema de diseño detectado por los tests: con placas que se desactivan al
alejarse, un canal con 2 placas era imposible de completar caminando. Decisión:
las placas se enclavan al pisarlas (puzle clásico), documentado en el sistema.
## Sexto slice: audio real + dimensión 6 (ritmo)

| Entregable | Estado | Evidencia |
|---|---|---|
| Audio: música/SFX por mensajes, volúmenes, silencio, `SongClock` desde `AudioSink` | hecho | `crates/audio` (2 tests) |
| Dimensión 6: chart 120 BPM, 2 carriles, juicio por reloj de audio, precisión mínima | hecho (prototipo) | crates/dims/dim_06 (4 tests) |

El reloj de la canción sale de `SongClock`, que lee `AudioSink::position`.
Los tests headless no reproducen audio (no hay sink sin dispositivo), así que
inyectan la posición del reloj; la reproducción real se probó en el spike S2
(jitter p95 0,011 ms).

Nota: en los tests se fija la posición del reloj a mano porque `AudioSink`
solo existe con un dispositivo de audio real.
## Séptimo slice: dimensión 5 (sigilo)

| Entregable | Estado | Evidencia |
|---|---|---|
| Dimensión 5: jugador, 2 zonas con 7 coberturas (`CoverZone`), 3 guardias patrullando con conos visuales (`GuardVisionCone`), meta | hecho | `crates/dims/dim_05` (5 tests) |
| Escalada de alerta (`Calm` -> `Suspicious` -> `Alert`), reinicio en sitio con contador de intentos y emisión única de `DimensionCompleted` | hecho | tests `vision_cone_material_changes_with_alert_state`, `detection_escalates_and_resets_attempt_without_leaving_dimension`, `reaching_goal_emits_dimension_completed_once`, `leaving_releases_assets_and_despawns_entities` |

### Profundización de la dimensión 5 y del kit de sigilo

- **Kit de sigilo (`crates/kits/stealth`, 10 tests)**: incorpora el componente `Patrol` validado con `Result<Patrol, StealthError>` (rechaza rutas vacías o velocidades no válidas) que orienta `facing` y la rotación yaw en XZ (`facing_yaw_rotation`, evitando la inversión de eje a 180° de `from_rotation_arc`) hacia cada punto de ruta. La máquina de estados `AlertState` escala de `Calm` a `Suspicious` (`detection > SUSPICIOUS_THRESHOLD`, `0.5`) y a `Alert` (`detection >= ALERT_THRESHOLD`, `1.0`), persigue la última posición conocida del jugador en `Alert` y vuelve a `Calm` tras `ALERT_COOLDOWN_SECS` (`3.0` s) sin línea de visión; al alcanzar `CAPTURE_RADIUS` (`1.15`), activa `StealthState::detected` con latch `|=` para no perder el evento entre `FixedUpdate` y `Update`. Incluye resolución de colisión XZ contra `Cover` (`resolve_xz_aabb`) y reinicio reutilizable (`reset_stealth` / `reset_guards_and_state`).
- **Dimensión 5 (`crates/dims/dim_05`, 5 tests)**: nivel jugable dividido en dos zonas con cobertura (`CoverZone(1)` Patio Sur y `CoverZone(2)` Santuario Norte, 7 bloques `Cover` separados por barrera central), 3 guardias con rutas de patrulla diferenciadas y conos de visión translúcidos (`GuardVisionCone` sobre sector circular unitario instanciado mediante `vision_cone_mesh`) que cambian de material según `AlertState` (verde azulado en `Calm`, ámbar en `Suspicious`, rojo en `Alert`). Al ser descubierto se reinician jugador, guardias, patrullas y estado de sigilo dentro de `CurrentDimension::Dim05` incrementando `Dim05Run::attempts` (visible en `Dim05HudText` en `es`/`en`) sin salir al Hub; al alcanzar `GOAL` se emite `DimensionCompleted` una sola vez y al salir se liberan `Dim05Assets` y todas las entidades marcadas con `DespawnOnExit(InGameState::Dimension)`.

## Octavo slice: dimensión 7 (puzle de rejilla deslizante)

| Entregable | Estado | Evidencia |
|---|---|---|
| Dimensión 7: puzle Sokoban 3D sobre `crates/kits/puzzle` (`Grid`) | hecho (prototipo) | `crates/dims/dim_07`, `assets/dims/dim_07/level_01.ron` |
| Captura por flanco de `PlayerActions`, avance discreto y detección de bloqueo | hecho | `BeforeFixedMainLoop` -> `FixedUpdate`, `Grid::is_solvable` |
| Cobertura de tests headless (entrada, victoria única y limpieza al salir) | hecho | tests headless con `MinimalPlugins` + `StatesPlugin` en `crates/dims/dim_07` |

Nota técnica: el nivel se carga desde `assets/dims/dim_07/level_01.ron` con respaldo ASCII integrado mediante `Grid::from_ascii` por si el recurso externo no está disponible. Para evitar múltiples desplazamientos por una sola pulsación o pérdidas de entrada entre pasos fijos, la captura por flanco de `PlayerActions` se registra en `BeforeFixedMainLoop` y se consume un único paso por cada `FixedUpdate` (incluyendo el reinicio del nivel con `Boost`). Tras cada empuje válido, `Grid::is_solvable` comprueba si la rejilla ha quedado en un estado irresoluble (deadlock) para emitir el aviso correspondiente, mientras que la finalización (`DimensionCompleted` emitido una sola vez) exige `Grid::is_solved`. Los tests headless con `MinimalPlugins` + `StatesPlugin` verifican la creación del jugador y las entidades del nivel al entrar en `CurrentDimension::Dim07`, la emisión única de `DimensionCompleted` al completar el puzle y la liberación de `Dim07Assets` junto al despawn de entidades al salir.

### Ampliación de la dimensión 7: catálogo de niveles y selector cíclico

- **Catálogo de niveles**: se amplía con cuatro archivos en `assets/dims/dim_07/level_01.ron` a `level_04.ron` (`Santuario de Prismas`, `Sendero del Lienzo`, `Pasillos de Tinta`, `Cámara de Tres Trazos`), ofreciendo una dificultad progresiva de 1 a 3 cajas con solubilidad verificada mediante `Grid::is_solvable`.
- **Selector cíclico y respaldo**: la acción `PlayerAction::TurnRight` (`E` por defecto) permite cambiar de nivel de forma cíclica reconstruyendo y reiniciando el tablero, mientras que ante archivos RON ausentes o corruptos se aplica el respaldo embebido sin provocar `panic`.

## Noveno slice: kit de diálogo y narración + introducción en dimensión 1

| Entregable | Estado | Evidencia |
|---|---|---|
| Kit de diálogo (`DialogueScript`, `DialogueState`, RON con respaldo, `DialogueFinished`) | hecho | `crates/kits/dialogue` (6 tests) |
| Guion de introducción de la dimensión 1 (3 líneas sobre resiliencia en español) | hecho | `assets/dialogue/dim01_intro.ron` |
| Integración no bloqueante en `dim_01` y limpieza al salir | hecho | `crates/dims/dim_01` (4 tests) |

Nota técnica: `scar_kit_dialogue` depende exclusivamente de `scar_core` y modela guiones puros (`DialogueScript`, `DialogueLine`, `DialogueOption`) validados con `Result` tras deserializar desde RON; ante ausencia o corrupción del archivo recurre al respaldo embebido sin provocar `panic`. `DialogueKitPlugin` procesa flancos ascendentes sobre `PlayerActions` (`MoveForward`/`MoveBack` para elegir opción, `Interact` para avanzar/confirmar) respetando `Time<Virtual>::is_paused()`, ignora acciones ya mantenidas al inicializar mediante `DialogueState::new_with_actions` y emite `DialogueFinished { id }` una sola vez. En `dim_01`, el diálogo de 3 líneas se muestra como transmisión de cabina superpuesta (`Dim01DialogueBox`) sin bloquear el combate ni el disparo, y se retira al recibir `DialogueFinished` o al salir de `InGameState::Dimension`.

## Remapeo de controles y guardado v2

| Entregable | Estado | Evidencia |
|---|---|---|
| Resource `KeyBindings` serializable, captura determinista y regla de conflictos | hecho | `crates/core/src/input.rs`, [ADR 0012](adr/0012-remapeo-de-controles.md) |
| Migración de save v1 -> v2 (`bindings`) y sincronización ECS | hecho | `crates/save/src/data.rs`, `crates/save/src/lib.rs` |
| UI de reasignación en Ajustes (navegación, `Enter` captura, `Esc` cancela, `"Restaurar por defecto"`) | hecho | `crates/ui/src/settings.rs`, `crates/ui/src/menus.rs` |
| Tests headless de reasignación, conflictos, persistencia, migración y UI | hecho | `crates/core/src/input.rs`, `crates/save/tests/save_roundtrip.rs`, `crates/ui/tests/ui_headless.rs` |

Nota técnica: `KeyBindings` utiliza serialización sustituta interna en `scar_core::input` para mantener `scar_core` compilable de forma aislada sin activar `bevy/serialize`. Ante conflictos de tecla o botón duplicado aplica desasignación con intercambio de respaldo: si la acción previa conserva otras entradas las mantiene, y si quedaría vacía recibe las entradas desplazadas de la acción destino. `SavePlugin` sincroniza los controles cargados y detecta cambios para persistirlos automáticamente sin generar saves en vacío durante el arranque.

## Localización `es`/`en` y guardado v3

| Entregable | Estado | Evidencia |
|---|---|---|
| Catálogo RON `es`/`en` (`StringId`, `Language`, fallback al español) y detección del sistema | hecho | `crates/core/src/localization.rs`, [ADR 0013](adr/0013-localizacion-es-en.md) |
| Persistencia de idioma y migración de save v2 -> v3 (`CURRENT_SCHEMA = 3`, `migrate_2_to_3`) | hecho | `crates/save/src/data.rs`, `crates/save/src/lib.rs` |
| Migración de menús, ajustes (`"Idioma"`/`"Language"`), HUD, avisos, toasts y pausa con recarga en caliente | hecho | `crates/ui/src/lib.rs`, `crates/ui/src/menus.rs`, `crates/ui/src/settings.rs` |
| Tests de cobertura completa, fallback, detección de locale, recarga en caliente y guardado | hecho | `crates/core/src/localization.rs`, `crates/save/tests/save_roundtrip.rs`, `crates/ui/tests/ui_headless.rs` |

Nota técnica: `scar_core::localization` centraliza las tablas `ES_RON` y `EN_RON` cacheadas en `OnceLock<TranslationCatalog>` sin dependencias externas adicionales ni código `unsafe`. Si falta una clave en inglés, la resolución cae al español. La UI marca textos estáticos con `LocalizedText(StringId)` y re-evalúa textos parametrizados (`HudText`, `DockPromptText`, `Toast`, opciones de menú y ajustes) ante `language.is_changed()`. `SavePlugin` sincroniza `Language` al cargar y persiste el cambio de idioma automáticamente.

Nota de integración: al fusionarse ambas ramas, el esquema del save quedó en **v3** (v1 inicial -> v2 controles -> v3 idioma) con migraciones encadenadas `migrate_1_to_2` y `migrate_2_to_3`. En Ajustes conviven las filas de reasignación y la de idioma; el cambio de idioma se aplica en caliente al abrir de nuevo el panel.

## Décimo slice: kits de animación y de escenario modular

| Entregable | Estado | Evidencia |
|---|---|---|
| Kit de animación por estados (`AnimState`, `AnimInput`, pose procedural, `AnimationChanged`) | hecho | `crates/kits/animation` (7 tests) |
| Kit de escenario modular (`SceneryModule` en RON, colocación determinista, materiales por tipo) | hecho | `crates/kits/scenery` (7 tests) |

Nota técnica: el kit de animación no habla de clips ni de glTF: el gameplay
alimenta `AnimInput` y el kit decide el estado. Hoy la representación es una
pose procedural determinista (bob al correr, estirar al saltar, parpadeo al
recibir daño) y mañana el mismo `AnimationChanged` puede disparar un
`AnimationPlayer` con clips reales, sin cambiar la API. El kit de escenario
describe los niveles como datos (`SceneryModule` con piezas tipadas, cargable en
RON con respaldo si el archivo falla) y solo alinea el **origen** del módulo a la
rejilla: alinear cada pieza por separado deformaba el módulo.

Actualización de dependencias: `serde_json` 1.0.154 -> 1.0.157 por dos
advisories de RUSTSEC detectados por `cargo deny` (dependencia transitiva de
`bevy_gltf`, `bevy_remote` y `cargo_metadata`, no de los kits nuevos).



