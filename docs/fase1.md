# Fase 1 - Prototipo del bucle central

## Objetivo

Volar en el Hub -> entrar a un planeta -> completar la dimensión shooter ->
volver con recompensa (Eco). Sin arte final; 5 minutos repetibles.

## Entregables y estado

| Entregable | Estado | Evidencia |
|---|---|---|
| Hub con vuelo libre, 10 planetas y anillo de acceso | hecho | `crates/hub` |
| Entrada a dimensión por proximidad + Interact | hecho | `crates/hub` |
| Dimensión shooter (meteroros, disparo, puntuación) | hecho (prototipo) | `crates/dims/dim_01` |
| Kit de combate reutilizable | hecho | `crates/kits/combat` |
| Acciones de jugador (sin KeyCode en gameplay) | hecho | `crates/core/src/input.rs` |
| Vuelta al Hub al completar + Eco aplicado | hecho | test `hub_cycle.rs` |
| Tests headless de transiciones y despawn | hecho | `cargo test --workspace` |
| Playtest con 5 personas | pendiente | — |
| 50 ciclos entrar/salir sin fugas | pendiente (test de ciclo ya existe) | — |

## Decisiones tomadas durante la fase

- El kit de combate no depende del render: crea entidades lógicas y la capa de
  arte les pone malla. Así es testeable headless y no arrastra `bevy_pbr`.
- `CombatKitPlugin::for_dimension(state)` filtra todos sus sistemas por el
  estado de la dimensión: un kit nunca corre fuera de su dimensión.
- El mapeo de teclado es un plugin temporal (`KeyboardActionPlugin`); el resto
  del código solo ve `PlayerActions` (ADR 0005).
- `hub_on_dimension_completed` corre en `InGameState::Dimension`, no en Hub:
  en el Hub nunca vería el mensaje (bug detectado por el test de integración).

## Bugs encontrados por los tests (corregidos)

1. `DockTarget` se eliminaba al salir del Hub y no se recreaba al reentrar.
2. `hub_on_dimension_completed` estaba dentro de `run_if(InGameState::Hub)`.
3. El test con `DespawnOnExit` contaba slots liberados de `Entities::len()`.

## Presupuesto

Fase 1 añade ~4 crates compilados (hub con PBR, dim 1 con PBR, kit, app lib).
Medición de `cargo check -p scar_app` incremental: ver `docs/presupuestos.md`.

## Criterio de salida

Playtest con >= 5 personas y 50 ciclos entrar/salir sin fugas. Ambas pendientes:
requieren personas y hardware del usuario.
## Bugs encontrados y corregidos en esta pasada

4. `dim01_check_completion` no marcaba `run.finished`: emitía `DimensionCompleted`
   en cada frame al alcanzar el objetivo.

## Estado de cierre

Todo lo automatizable de Fase 1 está hecho y verde: bucle con Eco, 50 ciclos sin
fugas y HUD con tests headless. El único criterio pendiente es el playtest con
>= 5 personas, que requiere personas reales.