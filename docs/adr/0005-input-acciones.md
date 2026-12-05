# ADR 0005: input por acciones

- Estado: aceptado (remapeo en runtime activo vía `KeyBindings`; migración futura a `bevy_enhanced_input` opcional sin cambiar consumidores)
- Fecha: 2026-11-26 (actualizado: 2026-12-04)

## Contexto

Se necesita remapeo (accesibilidad), soporte de teclado/ratón/mando y una capa
por acciones en vez de checks de `KeyCode` dispersos.

## Decisión

`bevy_enhanced_input = 0.27.2` (requiere `bevy ^0.20`). Alternativa:
`leafwing-input-manager = 0.22.0`, también compatible con 0.20, mantenida como plan B.

Motivos para Enhanced Input:

- Contextos por estado de juego (Hub vs dimensión vs menú) alineados con el árbol de estados.
- Mapeo declarativo y rebindable en runtime (requisito de accesibilidad).
- Soporte de modificadores (deadzone, escalado) sin código propio.

## Reglas de uso

- Ningún sistema lee `ButtonInput<KeyCode>` directamente salvo `scar_core::input` (mapeo y captura) y la pantalla de ajustes de `scar_ui` (navegación física de respaldo y captura de reasignación).
- Las acciones se definen en un único crate (`scar_core`) para que remapeo, guardado y UI compartan la misma fuente.
- El recurso `scar_core::input::KeyBindings` centraliza la tabla acción -> teclas/botones, la resolución de conflictos y `capture_input` (ver [ADR 0012](0012-remapeo-de-controles.md)); dimensiones, kits y Hub siguen leyendo exclusivamente `PlayerActions`.

## Consecuencias

- Dependencia adicional en el árbol de compilación.
- Si Enhanced Input deja de soportar la versión de Bevy fijada, se cambia a leafwing
  sin tocar la lógica de juego (las acciones ya son un contrato propio).