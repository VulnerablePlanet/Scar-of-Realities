# AI_References — referencias de movimiento del personaje

Material de referencia generado con **Google Flow** (vía `flow-mcp`) para el
posterior proceso de captura de movimiento y retargeting en Unreal Engine.
**No son animaciones esqueléticas finales.**

## Estructura

```
AI_References/
  Characters/
    Player/
      prompt_library.json      origen de todos los prompts (ES/EN)
      locomotion/              caminar, correr
      jumping/                 saltar y aterrizar
      falling/                 perder el equilibrio y caer
      impacts/                 recibir un golpe y reaccionar
      dodging/                 rodar y recuperarse, esquivar un ataque
      _runs/                    registro de cada ejecución (estado, solicitud, respuesta)
```

Cada vídeo `<id>.mp4` tiene a su lado `<id>.json` con el prompt original, el
prompt exacto que recibió Flow, modelo, resolución, duración, créditos
cargados, hash del vídeo y la referencia de identidad usada.

## Acciones y variaciones

| Carpeta | Acción | Variación 1 | Variación 2 |
|---|---|---|---|
| `locomotion` | Caminar | `walk_v1` paso natural | `walk_v2` paso decidido con arranque y frenado |
| `locomotion` | Correr | `run_v1` carrera constante | `run_v2` arranque explosivo y frenada |
| `jumping` | Saltar y aterrizar | `jump_land_v1` salto vertical | `jump_land_v2` salto horizontal en carrera |
| `falling` | Perder el equilibrio y caer | `fall_v1` tropiezo hacia delante | `fall_v2` resbalón hacia atrás con recuperación |
| `impacts` | Recibir un golpe y reaccionar | `hit_v1` golpe al torso | `hit_v2` gancho a la cabeza |
| `dodging` | Rodar y recuperarse | `roll_v1` rodada estática | `roll_v2` rodada desde carrera |
| `dodging` | Esquivar un ataque | `dodge_v1` salto atrás | `dodge_v2` agacharse bajo el golpe |

## Estado

- **Ningún vídeo generado todavía**: el usuario debe iniciar sesión en la
  ventana de Chrome de flow-mcp, abrir un proyecto, dar la imagen de identidad
  y autorizar el gasto de créditos.
- El orquestador está listo: [tools/flow_references/flow_references.mjs](../../tools/flow_references/flow_references.mjs).

## Uso

```powershell
# 1. Estado de la sesión: plan, créditos y proyecto abierto (no gasta créditos).
node tools/flow_references/flow_references.mjs status

# 2. Plan: qué se generaría y cuántos créditos costaría (no gasta nada).
node tools/flow_references/flow_references.mjs plan --variations first --resolution 360p

# 3. Generar SOLO tras autorización explícita.
node tools/flow_references/flow_references.mjs generate `
  --identity "F:\ruta\al\personaje.png" --authorize --budget 56 `
  --variations first --resolution 360p --duration 8 --max-credits 10
```

Parámetros: `--variations first|all`, `--resolution 360p|720p`,
`--duration 3..15`, `--max-credits` (límite por clip), `--only walk,run`
(subconjunto de acciones), `--allow-duplicate` (genera otra toma aunque ya
exista una: nunca sobrescribe, la guarda como `-2`, `-3`...).

## Garantías del orquestador

- No gasta créditos sin `--authorize` y `--budget`.
- Consulta `flow_status` antes de generar y aborta si no hay proyecto abierto o
  si los créditos restantes no cubren la estimación.
- Cada escena lleva `max_credits`: Flow omite la escena sin gastar si su
  presupuesto la supera.
- Descarga automática (flow-mcp escribe en `F:\tools\flow-mcp-out`), copia a la
  estructura final y nunca sobrescribe un archivo existente.
- Guarda registro completo de cada ejecución en `_runs/`.
- Todas las variaciones son independientes (no se encadenan ni comparten
  primer frame).
