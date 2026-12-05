# ADR 0012: Remapeo de controles en runtime, resolución de conflictos y persistencia

- Estado: aceptado
- Fecha: 2026-12-04

## Contexto

Las dimensiones, el Hub y los kits consumen `PlayerActions` sin conocer teclas ni botones físicos (ADR 0005), pero las asignaciones eran fijas (`default_binding` y `default_gamepad_binding`). Se necesita:

1. Permitir al jugador reasignar teclas y botones de mando en tiempo de ejecución desde la pantalla de Ajustes.
2. Persistir los controles en el save con migración limpia desde el esquema anterior.
3. Resolver colisiones cuando una tecla o botón ya pertenece a otra acción, evitando tanto duplicados silenciosos como acciones vacías e inaccesibles.

## Decisión

### 1. Recurso `KeyBindings` y serialización sustituta en `scar_core`

- `scar_core::input::KeyBindings` mantiene un `BTreeMap<PlayerAction, ActionBinding>` donde cada `ActionBinding` almacena `keys: Vec<KeyCode>` y `buttons: Vec<GamepadButton>`.
- `KeyboardActionPlugin` inicializa `KeyBindings` y evalúa `bindings.is_pressed(...)` en `update_actions`, fusionando teclado, mando y `TouchActions` sin tocar Hub, dimensiones ni `crates/app`.
- `scar_core` compila de forma aislada sin la feature `bevy/serialize`. Para que `KeyBindings` sea serializable en RON sin añadir features ni acoplar `scar_core`, `crates/core/src/input.rs` define representaciones privadas sustitutas (`StoredKeyCode` y `StoredGamepadButton`) con los mismos nombres de variante que Bevy 0.20.1. `KeyCode::Unidentified(_)` se considera no portable (`is_bindable_key`) y no se reasigna.
- Al deserializar `KeyBindings`, se parte de `KeyBindings::default()` y se sobreescriben las acciones presentes en el mapa, garantizando tolerancia ante mapas parciales o futuras acciones.

### 2. Regla formal de conflictos: desasignación con intercambio de respaldo

Cuando `KeyBindings::rebind_key(target, key)` o `KeyBindings::rebind_button(target, button)` asigna una entrada que ya pertenecía a otra acción `other`:

1. Se conserva la lista de entradas desplazadas de `target` (excluyendo la nueva entrada).
2. Se retira la entrada en conflicto de `other`.
3. Si `other` aún conserva otras entradas (por ejemplo, `MoveForward` pierde `W` pero mantiene `ArrowUp`), `other` sigue operativa con ellas (`RebindOutcome { previous_owner: Some(other), swapped: false }`).
4. Si `other` habría quedado vacía (por ejemplo, `Interact` solo tenía `Enter`), `other` hereda las entradas desplazadas de `target` que no entren en conflicto con el resto (`RebindOutcome { previous_owner: Some(other), swapped: true }`).
5. `target` queda ligada a `[input]`.

Esta regla garantiza dos invariantes: **unicidad** (ninguna tecla o botón queda duplicada entre dos acciones) y **totalidad** (ninguna acción queda sin asignación al ser desplazada).

### 3. Persistencia y migración en `scar_save`

- `SaveData` añade `pub bindings: KeyBindings` y `CURRENT_SCHEMA` sube de `1` a `2`.
- `MIGRATIONS` registra `migrate_1_to_2`, que deserializa la forma congelada `SaveDataV1` sobre texto RON (conservando nombres de enum sin pasar por `ron::Value`), inicializa `bindings` por defecto si no existía y emite el documento v2 sin perder posición del jugador, ecos, dimensiones ni tiempo jugado.
- `SavePlugin` mantiene sincronizado `KeyBindings` al cargar y guarda automáticamente cuando el jugador modifica sus controles respecto a la última instantánea sincronizada.

### 4. Flujo de captura en la UI de Ajustes

- `SettingsOption` incluye una fila `Rebind(PlayerAction)` por cada variante de `PlayerAction::ALL`, el botón `ResetControls` (`"Restaurar por defecto"`) y `Back`.
- Al pulsar `Enter` sobre una fila `Rebind(action)`, `RebindCaptureState.target` pasa a `Some(action)` y el sistema retorna en ese mismo frame para no capturar el propio `Enter`.
- En los frames siguientes, `capture_input(keyboard, gamepad)` escucha de forma determinista: `Esc` cancela sin cerrar Ajustes y la siguiente tecla portable o botón de mando reasigna la acción y sale del modo captura.
- `InputLatch` combina `PlayerActions` con las flechas físicas y `Enter` para que navegar por Ajustes siga siendo posible incluso si el jugador reasigna `MoveForward`, `MoveBack` o `Interact`.

## Consecuencias

- El jugador puede personalizar teclado y mando en caliente y conservar su configuración entre sesiones y en saves migrados desde v1.
- La regla de conflictos elimina ambigüedades al pulsar una tecla en juego y en menús, manteniendo la barrera arquitectónica intacta (`cargo xtask architecture-check`).
