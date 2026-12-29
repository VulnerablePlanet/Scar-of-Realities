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

- **Personaje creado en Flow** (gratis, 0 créditos): `Player`, alienígena
  humanoide gris de estilo Crash Bandicoot (PS2) con detalles cósmicos
  Midnight Gospel. Retrato de identidad en
  `identity/Player_portrait.jpeg` (1752×2336) y referencia reutilizable
  `asset:Player` en la biblioteca de prompts.
- **Ningún vídeo generado todavía**: el usuario autorizó la generación el
  2026-12-29 y se intentó la tanda completa (14 clips), pero la cuenta de Flow no
  tiene créditos reales suficientes. Flow cotizó **50 créditos** por clip de 8 s
  a 360p con Omni 1.2 Flash, mostró el aviso "Insufficient credits warning" y no
  ofreció el botón de generar. No se gastó ningún crédito.
  - El panel mostraba "999,999 Google Flow credits" y "Google Ultra Plan 20x"
    por una extensión de terceros instalada en el perfil de Chrome de flow-mcp
    ("Flow by MK" v5.6.0, `C:\Users\sergi\Downloads\Audit\FlowByMk`). El
    contador propio de Flow (`.credits-count`) marcaba **2 créditos**.
  - Detalles en [docs/mcp-google-flow.md](../../docs/mcp-google-flow.md).
- El orquestador está listo en
  [tools/flow_references/flow_references.mjs](../../tools/flow_references/flow_references.mjs):
  7 clips (1 variación por acción) = 350 créditos estimados; 14 clips = 700
  créditos a la cotización observada de 50 por clip. El límite por clip está en
  60 créditos y el presupuesto total se pasa con `--budget`.
- Los dos intentos fallidos quedaron registrados en
  `locomotion/walk_v*.failed.json` y `_runs/` (sin vídeos y sin gasto).
- **Imagen generada por el usuario**: sí consiguió generar una imagen en Flow
  (proyecto "Dec 29 - 13:36"), en `images/Character_performing_sprint_and_…_
  68164111.jpg`. Es un *still* de Nano Banana 3, que cuesta **0 créditos**; por
  eso funciona con 2 créditos reales. Copiada como referencia de identidad a
  `identity/Player_reference_sprint_flow.jpg` (2720×1530) con su `.json` de
  metadatos. El bloqueo es exclusivamente el vídeo (50 créditos por clip).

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
