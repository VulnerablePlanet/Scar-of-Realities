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
      _incoming/                medios aún sin clasificar (p. ej. vídeos de Gemini)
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

### Imágenes clave (stills): 14 de 14 generadas gratis

Las imágenes cuestan **0 créditos**, así que se generaron las **14 referencias**
(7 acciones × 2 variaciones) con Nano Banana 3, usando la imagen de identidad
del usuario y `asset:Player`. Todas son JPEG de 2720×1530 y costaron 0 créditos:

| Acción | Variación 1 | Variación 2 |
|---|---|---|
| Caminar | `locomotion/walk_v1_still.jpeg` | `locomotion/walk_v2_still.jpeg` |
| Correr | `locomotion/run_v1_still.jpeg` | `locomotion/run_v2_still.jpeg` |
| Saltar y aterrizar | `jumping/jump_land_v1_still.jpeg` | `jumping/jump_land_v2_still.jpeg` |
| Perder el equilibrio y caer | `falling/fall_v1_still.jpeg` | `falling/fall_v2_still.jpeg` |
| Recibir un golpe y reaccionar | `impacts/hit_v1_still.jpeg` | `impacts/hit_v2_still.jpeg` |
| Rodar y recuperarse | `dodging/roll_v1_still.jpeg` | `dodging/roll_v2_still.jpeg` |
| Esquivar un ataque | `dodging/dodge_v1_still.jpeg` | `dodging/dodge_v2_still.jpeg` |

Notas del proceso: la primera tanda se hizo en el proyecto
`55f352d1-8a07-4d22-9bec-cb0e9b49c1b6`, que desapareció después ("Project not
found") mientras la cuenta compartida seguía en uso. Se creó el proyecto
`95e4f837-0719-4f79-8393-e7efef09d26a`, se recreó `Player` con `flow_character`
(gratis) y se generaron las restantes. Varias descargas automáticas fallaron
("Flow's tile menu did not open"); los tiles ya generados se recuperaron gratis
con `flow_download`. Al final el contador real de Flow marcaba 0 créditos, lo que
no impidió las imágenes (0 créditos).

### Prompts de vídeo para Gemini

- `VIDEO_PROMPTS.md`: los 14 prompts de vídeo listos para copiar en Gemini,
  con la imagen de referencia (`identity/Player_reference_sprint_flow.jpg`), el
  negative prompt sugerido y la descripción del personaje.
- `video_prompts.json`: los mismos datos en JSON
  (id, acción, carpeta, variación, settings, prompt, referencia).
- Se regeneran con `node tools/flow_references/build_video_prompts.mjs`.

### Vídeos generados con Gemini

- `locomotion/walk_v1.mp4` (copia del original
  `C:\Users\sergi\Downloads\gemini_generated_video_ace4191a.mp4`):
  **1280×720, 24 fps, 10,03 s, H.264 + AAC 48 kHz estéreo, 2 949 058 bytes**,
  SHA-256 `bba634d6…d540`. Con su `walk_v1.json` de metadatos (ffprobe, hash,
  origen y prompt de referencia).
- El usuario confirmó que corresponde a **"caminar"**; se registra como
  `walk_v1` (primera variación). El MP4 no incrusta el prompt, así que el
  prompt de la biblioteca para `walk_v1` queda guardado como referencia. Si en
  realidad era la segunda variación, se renombra a `walk_v2.mp4`.
- Generado con Gemini fuera de flow-mcp: no consumió créditos de Flow.
- Convención para futuros vídeos de Gemini: dejarlos en `_incoming/` y luego
  clasificarlos como `<carpeta>/<id>.mp4` (por ejemplo `locomotion/walk_v2.mp4`,
  `jumping/jump_land_v1.mp4`, `dodging/dodge_v1.mp4`).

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

# Crear proyecto y personaje en Flow (gratis, 0 créditos).
node tools/flow_references/flow_references.mjs new-project --title "Scar of Realities - Player Animation References"
node tools/flow_references/flow_references.mjs character --name Player

# Reconstruir el inventario y el paquete de prompts de vídeo.
node tools/flow_references/build_manifest.mjs
node tools/flow_references/build_video_prompts.mjs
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
