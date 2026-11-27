# ADR 0002: árbol de estados y contrato de dimensión

- Estado: aceptado
- Fecha: 2026-11-25
- Contexto: 10 dimensiones independientes dentro de un Hub libre.

## Decisión

```
AppState (Boot -> Loading -> Menu -> InGame)
  └─ InGameState (Hub | Dimension)          [SubStates de AppState]
       └─ CurrentDimension (Dim01..Dim10)   [SubStates de InGameState::Dimension]
```

Cada `dim_XX` implementa `Dimension` de `scar_core`:

- `const ID: CurrentDimension`
- `type Assets: Resource + Default` (handles fuertes)
- `fn build(&self, app: &mut App)` registrando sistemas con `run_if(in_state(Self::ID))`
  y cargas en `OnEnter` dentro de `DimensionLifecycle::Load`.

El contrato (`add_dimension::<D>`) garantiza:

1. `Assets` existe al entrar (se reinicializa en `DimensionLifecycle::Setup`, antes de la carga).
2. `Assets` se libera en `OnExit(D::ID)` **y** en `OnExit(InGameState::Dimension)`.
3. Entidades marcadas con `DespawnOnExit(InGameState::Dimension)`.

## Verificaciones realizadas (Bevy 0.20.1, tests de `scar_core`)

- `OnEnter(variante)` y `OnExit(variante)` son fiables.
- `run_if(in_state(..))` adjunto a `OnExit` del estado **padre** NO es fiable:
  la condición se evalúa con el estado ya cambiado.
- Al salir del estado padre, `OnExit` del SubState **no** se ejecuta.
- `NextState::set(misma_variante)` dispara `OnExit` + `OnEnter`.

## Consecuencias

- La limpieza de recursos se registra en ambos `OnExit` (variante y padre).
- Prohibido usar `run_if(in_state)` en `OnExit`: usar el `OnExit` de la variante.
- Las dimensiones no dependen del Hub ni entre sí (verificado por `cargo xtask architecture-check`).