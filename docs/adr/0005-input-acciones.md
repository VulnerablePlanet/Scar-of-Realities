# ADR 0005: input por acciones

- Estado: aceptado (versión fijada; mapeo pendiente en Fase 1)
- Fecha: 2026-11-26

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

- Ningún sistema lee `ButtonInput<KeyCode>` directamente salvo el Hub de desarrollo.
- Las acciones se definen en un único crate (`scar_core` o `scar_ui` para menús) para
  que remapeo y localización compartan la misma fuente.

## Consecuencias

- Dependencia adicional en el árbol de compilación.
- Si Enhanced Input deja de soportar la versión de Bevy fijada, se cambia a leafwing
  sin tocar la lógica de juego (las acciones ya son un contrato propio).