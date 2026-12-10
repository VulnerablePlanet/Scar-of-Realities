# ADR 0004: física con avian3d

- Estado: aceptado (versión fijada; configuración fina pendiente en Fase 1)
- Fecha: 2026-11-26
- Nota (auditoría 2026-12-10, hallazgo #5): **diferido en la práctica** — ningún
  crate del workspace consume `avian3d` todavía; la colisión de plataformas es
  AABB propia en `scar_kit_platforming` y la carrera es kinematica en
  `scar_kit_racing`. La decisión y las reglas de uso siguen vigentes para cuando
  se incorpore la física real (riesgo R7 de `docs/riesgos.md` también se refiere
  a una integración que aún no existe).

## Contexto

Se necesita física 3D (plataformas, carreras, colisiones del Hub) con soporte de la
versión de Bevy fijada (0.20.1).

## Decisión

Usar `avian3d = 0.8.0` (requiere `bevy ^0.20`, verificado en su `Cargo.toml`).
Alternativa evaluada y descartada por ahora: Rapier (`bevy_rapier3d`), cuyo
soporte de Bevy 0.20 no se ha verificado (POR VERIFICAR antes de reconsiderar).

Feature set: `avian3d` con `default-features = false` y solo las features
necesarias (`3d`, `parry-f32`), porque el default arrastra `debug-plugin`,
`bevy_scene`, `bevy_picking` y `collider-from-mesh`.

## Reglas de uso

- La física corre solo en `FixedUpdate` con timestep fijo; nunca en `Update`.
- Los sistemas de juego leen el resultado de la física en `Update` (interpolación
  a cargo de avian3d).
- Los tests de determinismo comparan la misma simulación con el mismo `Time<Fixed>`.

## Consecuencias

- Hay que vigilar el coste del árbol de dependencias (parry3d) en tiempo de compilación.
- Si aparecen bugs de determinismo, se documentan aquí antes de cambiar de motor.