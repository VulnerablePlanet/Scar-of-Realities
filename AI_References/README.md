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
      manifest.json             inventario: medios, hashes, créditos e intentos fallidos
      identity/                 referencia de identidad del personaje
      locomotion/               caminar, correr
      jumping/                  saltar y aterrizar
      falling/                  perder el equilibrio y caer
      impacts/                 recibir un golpe y reaccionar
      dodging/                 rodar y recuperarse, esquivar un ataque
      _runs/                    registro de cada ejecución (estado, solicitud, respuesta)
      _runs/failed/            intentos fallidos (sin medio generado)
```

Cada medio (`<id>_still.jpeg` o `<id>.mp4`) tiene a su lado `<id>_still.json`
(o `<id>.json`) con el prompt original, el prompt exacto que recibió Flow,
modelo, aspecto, créditos cargados, hash del archivo y la referencia de
identidad usada.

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

## Estado (2026-12-29)

### Identidad

- Personaje `Player` creado en Flow con `flow_character` (gratis, 0 créditos):
  **alienígena humanoide gris** de estilo Crash Bandicoot (PS2) con detalles
  cósmicos The Midnight Gospel. Retrato de identidad: `identity/Player_portrait.jpeg`
  (1752×2336) y referencia reutilizable `asset:Player` (en el proyecto de Flow
  en que se creó).
- Imagen generada por el usuario en Flow: copiada a
  `identity/Player_reference_sprint_flow.jpg` (2720×1530), con su `.json`.

### Vídeos: bloqueados por saldo real de la cuenta

- Se intentó la tanda autorizada de 14 clips (360p, 8 s, `Omni 1.2 Flash`).
  Flow cotizó **50 créditos** por clip (16:9, x1).
- La cuenta de Flow mostraba un aviso real de **"Insufficient credits
  warning"**, no ofrecía el botón de generar y su contador propio
  (`.credits-count`, oculto) marcaba **2 créditos**.
- El texto visible "999,999 Google Flow credits" y "Google Ultra Plan 20x" lo
  inyecta la extensión de terceros **"Flow by MK" v5.6.0** cargada en el perfil
  de Chrome de flow-mcp (`C:\Users\sergi\Downloads\Audit\FlowByMk`).
- **0 créditos gastados, 0 vídeos generados.** No se intenta eludir el control
  de créditos de Flow. Detalles en
  [docs/mcp-google-flow.md](../../docs/mcp-google-flow.md).

### Imágenes clave (stills): generadas gratis

Las imágenes cuestan **0 créditos**, así que sí se pudieron generar referencias
visuales con Nano Banana 3, usando la imagen de identidad del usuario y
`asset:Player`. Hay **6 de 7** acciones principales (todas de 2720×1530, JPEG,
0 créditos):

| Acción | Archivo | Estado |
|---|---|---|
| Caminar | `locomotion/walk_v1_still.jpeg` | generada |
| Correr | `locomotion/run_v1_still.jpeg` | generada |
| Saltar y aterrizar | `jumping/jump_land_v1_still.jpeg` | generada |
| Perder el equilibrio y caer | `falling/fall_v1_still.jpeg` | generada |
| Recibir un golpe y reaccionar | `impacts/hit_v1_still.jpeg` | generada (recuperada con `flow_download`) |
| Rodar y recuperarse | `dodging/roll_v1_still.jpeg` | generada |
| Esquivar un ataque | `dodging/dodge_v1_still.*` | **falta** |

La de esquiva falló en Flow dos veces ("Sorry, this image failed to generate.
You have not been charged for this generation") y luego el proyecto de Flow
desapareció ("Project not found") mientras la cuenta compartida cambiaba de
nombre visible. Sin gasto ni pérdida de lo ya descargado. Se puede reintentar
cuando haya un proyecto estable:

```powershell
node tools/flow_references/flow_references.mjs generate --type image `
  --authorize --budget 0 --only dodge_attack --variation dodge_v2 `
  --identity "F:\projects\Scar of Realities\AI_References\Characters\Player\identity\Player_reference_sprint_flow.jpg"
```

## Uso de herramientas

```powershell
# Estado de la sesión (lee plan/créditos; no gasta).
node tools/flow_references/flow_references.mjs status

# Plan de vídeo o de imagen (no gasta).
node tools/flow_references/flow_references.mjs plan --variations all
node tools/flow_references/flow_references.mjs plan --type image

# Generar vídeo SOLO tras autorización explícita (cuesta créditos).
node tools/flow_references/flow_references.mjs generate --authorize --budget 700 `
  --variations all --resolution 360p --duration 8 --max-credits 60

# Generar imágenes clave (0 créditos).
node tools/flow_references/flow_references.mjs generate --type image `
  --authorize --budget 0 --variations first `
  --identity "F:\projects\Scar of Realities\AI_References\Characters\Player\identity\Player_reference_sprint_flow.jpg" `
  --reference "asset:Player"

# Listar y descargar media ya existente en Flow (gratis, no regenera).
node tools/flow_references/flow_references.mjs assets
node tools/flow_references/flow_references.mjs download --project Player_hit_react_recover --assets "Alien character hit by punch"

# Reconstruir el inventario.
node tools/flow_references/build_manifest.mjs
```

Opciones de `generate`: `--type image|video`, `--variations first|all`,
`--variation <id>`, `--resolution 360p|720p`, `--duration 3..15`,
`--max-credits N`, `--only walk,run`, `--identity <asset:Nombre | ruta>`,
`--reference <asset:Nombre | ruta>` (repetible), `--allow-duplicate`.

## Garantías del orquestador

- No gasta créditos sin `--authorize` y `--budget`.
- Comprueba proyecto abierto y créditos antes de generar; en imágenes exige
  cotización de 0 créditos.
- Cada escena lleva `max_credits`: Flow omite la escena sin gastar si su
  presupuesto la supera.
- `0 = solo cotización, no genera nada` en `flow_generate`.
- Descarga automática, copia a la estructura final y **nunca sobrescribe** un
  archivo existente (usa `-2`, `-3`…).
- Guarda registro completo de cada ejecución en `_runs/`.
- Todas las variaciones son independientes (no se encadenan).
- `FLOW_MCP_TAB` fija la pestaña de Flow por ID de proyecto y `FLOW_MCP_PORT`
  permite un dueño separado si hace falta; `readAccount` y la lectura de la
  cotización tienen reintentos por cambios de UI de Flow (parches locales
  documentados en `docs/mcp-google-flow.md`).
