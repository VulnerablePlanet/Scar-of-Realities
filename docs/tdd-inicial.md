# TDD inicial

## Estrategia de tests

1. Unitarios de lógica pura en `scar_core` y kits (sin Bevy).
2. Headless de ECS con `MinimalPlugins` + `StatesPlugin`:
   - transiciones de estado,
   - alta/baja de dimensión con despawn y liberación de handles,
   - mensajes entre plugins.
3. Integración por dimensión (`dim_XX` con feature `standalone`).
4. Visuales (Fase 2): screenshot de Bevy + diff con tolerancia.
5. Soak test (Fase 4): bucle Hub <-> dimensiones durante horas.

## Comandos

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask architecture-check
cargo deny check
```

## Definition of Done por tarea

- Tests nuevos o actualizados y verdes.
- `cargo clippy -D warnings` limpio.
- Sin regresión de presupuesto (docs/presupuestos.md).
- Documentación en español actualizada (ADR si cambia una decisión).