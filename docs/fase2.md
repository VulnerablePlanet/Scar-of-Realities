# Fase 2 - Vertical Slice

## Objetivo

Una dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n con calidad final de principio a fin: arte, UI, audio, Eco y
guardado funcionando. Elegida: dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n 4 (carrera contra IAs).

## Entregables y estado

| Entregable | Estado | Evidencia |
|---|---|---|
| Kit de carreras (circuito, checkpoints, IA, rubber-banding) | hecho | `crates/kits/racing` |
| DimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n 4: carrera contra 3 IAs, 2 vueltas, posiciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n final | hecho | `crates/dims/dim_04` |
| IA comparada: mÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡quina de estados vs behavior tree | decidido (FSM) | `docs/adr/0009-ia-corredores-fsm.md` |
| Dificultad por `MultiverseNoise` sin duplicar lÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³gica | hecho | `scar_core::noise` + kit |
| HUD y toasts | hecho | `crates/ui` |
| Render del slice: `StyleMaterial`, instancing, culling, LODs (`VisibilityRange`) y contorno S1B-05 | hecho (texturas procedurales en runtime; KTX2/BCn pendiente para assets en disco) | `crates/art_style/src/procedural.rs`, `crates/dims/dim_04` |
| Guardado versionado con migraciones y autoguardado ECS | hecho | `crates/save` |
| Tests visuales con diff de imÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡genes | pendiente | requiere CI con GPU o llvmpipe (ADR 0008) |
| Costo real por dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n (horas de arte + cÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³digo) | pendiente | medir al cerrar el slice |

## DecisiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n: FSM frente a behavior tree para la IA de corredores

- FSM: estados `SeekingCheckpoint -> CompletingLap -> Finished`, datos por
  corredor, testeable sin ECS completo.
- BT: justificable con comportamientos compuestos (huir, adelantar, decidir
  atajos) y varios agentes compartiendo ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡rbol.
- DecisiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n: FSM ahora; si el slice pide decisiones tÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡cticas, se evalÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Âºa BT con
  mediciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n, no por preferencia.

## Rubber-banding

ParÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡metro en datos, no en cÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³digo: `MultiverseNoise` escala la velocidad de la IA
entre 0,85x y 1,15x. Con mÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡s ruido la IA aprieta mÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡s; nunca supera el rango fijado
para mantener la carrera justa.

## Presupuesto

Pendiente de medir en el slice con la escena representativa de carrera
(draw calls, frame time, VRAM) contra `docs/presupuestos.md` en hardware mÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â­nimo
(GTX 1060 / Steam Deck).

## Criterio de salida

Slice jugable dentro del presupuesto en hardware mÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â­nimo y costo real por dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n
medido para proyectar producciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n. Requiere playtest y hardware objetivo.

## Correcciones de esta pasada (problemas reales)

1. **IA de corredores bloqueada**: `AiRacer.next_checkpoint` era un duplicado de
   `RaceProgress.next_checkpoint` que nunca se actualizaba: la IA apuntaba al
   mismo checkpoint indefinidamente. Ahora `AiRacer` no guarda el objetivo y
   `ai_steer` deriva su estado de `RaceProgress` (ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Âºnica fuente de verdad).
   Tests: `ai_targets_the_checkpoint_from_race_progress`, `finished_ai_stops`.
2. **`dim04_check_finish` inÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Âºtil y engaÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â±oso**: reseteaba el estado de la IA a
   `SeekingCheckpoint` en cada frame y no marcaba `Finished`. Eliminado.
3. **Conflicto de input en el Hub**: el eje vertical usaba `Interact`/`Boost`,
   asÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â­ que pulsar Enter para entrar a una dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n tambiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â©n movÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â­a la nave hacia
   arriba. Ahora usa `TurnRight`/`TurnLeft`.
## Segundo slice: dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n 3 (plataformas con fÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â­sica)

| Entregable | Estado | Evidencia |
|---|---|---|
| Kit de plataformas: gravedad, salto, coyote time, jump buffer, colisiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n AABB | hecho | `crates/kits/platforming` |
| DimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n 3: suelo, escalones, meta, reset al caer, temporizador | hecho (prototipo) | `crates/dims/dim_03` |
| Tests headless: aterrizaje, salto, buffer de salto, llegada a meta, limpieza | hecho | `cargo test -p scar_kit_platforming -p scar_dim_03` |

Nota de test: en headless `Time<Fixed>` no avanza sola con `run_system_once`;
el test avanza el reloj a mano (`advance_by`) para simular un paso real de
`FixedUpdate`. Sin eso, `dt` era 0 y los tests fallaban por su propio montaje.
## Tercer slice: kit de puzle

| Entregable | Estado | Evidencia |
|---|---|---|
| Rejilla deslizante (Sokoban) como datos puros, con mapa ASCII | hecho | `crates/kits/puzzle` |
| ComprobaciÃƒÆ’Ã‚Â³n de solubilidad acotada (BFS determinista) | hecho | `Grid::is_solvable` |
| Canales de interruptores -> puertas | hecho | `ChannelStates`, `Switch`, `Door` |
| Tests: parseo, rechazo de mapas invÃƒÆ’Ã‚Â¡lidos, muros, empuje, solubilidad, canales | hecho | 9 tests en verde |

El kit estÃƒÆ’Ã‚Â¡ preparado para las dimensiones 2 (placas/puertas) y 7 (puzle de
perspectiva/rejilla), que aÃƒÆ’Ã‚Âºn no tienen dimensiÃƒÆ’Ã‚Â³n propia implementada.
## Cuarto slice: kits de sigilo y ritmo

| Entregable | Estado | Evidencia |
|---|---|---|
| Sigilo: cono de visiÃƒÂ³n, cobertura (segmento-AABB), medidor de detecciÃƒÂ³n | hecho | `crates/kits/stealth` (6 tests) |
| Ritmo: chart, ventanas de acierto, combo, precisiÃƒÂ³n, expiraciÃƒÂ³n de notas | hecho | `crates/kits/rhythm` (7 tests) |

El reloj de la canciÃƒÂ³n NO estÃƒÂ¡ en el kit: la dimensiÃƒÂ³n de ritmo le pasa la posiciÃƒÂ³n
de `AudioSink` (ADR 0006), porque `Time` deriva contra el dispositivo de audio.

## Quinto slice: dimensiÃƒÂ³n 2 (placas y puertas)

| Entregable | Estado | Evidencia |
|---|---|---|
| DimensiÃƒÂ³n 2: 2 canales (2 placas + 1 placa), 2 puertas, meta final | hecho (prototipo) | `crates/dims/dim_02` (4 tests) |

Problema de diseÃƒÂ±o detectado por los tests: con placas que se desactivan al
alejarse, un canal con 2 placas era imposible de completar caminando. DecisiÃƒÂ³n:
las placas se enclavan al pisarlas (puzle clÃƒÂ¡sico), documentado en el sistema.
## Sexto slice: audio real + dimensiÃ³n 6 (ritmo)

| Entregable | Estado | Evidencia |
|---|---|---|
| Audio: mÃºsica/SFX por mensajes, volÃºmenes, silencio, `SongClock` desde `AudioSink` | hecho | `crates/audio` (2 tests) |
| DimensiÃ³n 6: chart 120 BPM, 2 carriles, juicio por reloj de audio, precisiÃ³n mÃ­nima | hecho (prototipo) | `crates/dims/dim_06` (4 tests) |

El reloj de la canciÃ³n sale de `SongClock`, que lee `AudioSink::position`.
Los tests headless no reproducen audio (no hay sink sin dispositivo), asÃ­ que
inyectan la posiciÃ³n del reloj; la reproducciÃ³n real se probÃ³ en el spike S2
(jitter p95 0,011 ms).

Nota: en los tests se fija la posiciÃ³n del reloj a mano porque `AudioSink`
solo existe con un dispositivo de audio real.
## Séptimo slice: dimensión 5 (sigilo)

| Entregable | Estado | Evidencia |
|---|---|---|
| Dimensión 5: jugador, 2 guardias con conos, 3 coberturas, meta | hecho (prototipo) | `crates/dims/dim_05` (4 tests) |
| Fallo al ser descubierto / éxito al llegar a la meta | hecho | tests `being_detected_fails_the_dimension`, `reaching_goal_completes` |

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


