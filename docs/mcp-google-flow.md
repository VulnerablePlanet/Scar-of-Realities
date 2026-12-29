# MCP de Google Flow en Deep Harness

Integración de `flow-mcp` (https://github.com/GTAI-1/flow-mcp) para generar
referencias visuales con la cuenta de Google que el usuario usa en Brave.
`flow-mcp` abre su **propio** Chrome con un perfil dedicado
(`F:\tools\flow-mcp-home\chrome-profile`) y opera Flow como lo haría una
persona: no lee las cookies ni el perfil de Brave, y nunca ve la contraseña.

## Instalación (todo en F:, C: está lleno)

| Elemento | Ruta |
|---|---|
| Código compilado de flow-mcp | `F:\tools\flow-mcp` (`dist\index.js`) |
| Perfil de Chrome dedicado + token | `F:\tools\flow-mcp-home` |
| Descargas de Flow (`FLOW_MCP_OUTPUT`) | `F:\tools\flow-mcp-out` |
| Caché de npm usada al instalar | `F:\tmp\npm-cache` |
| Node / npm | `C:\nvm4w\nodejs` (ya instalado) |
| Chrome del sistema | `C:\Program Files\Google\Chrome\Application\chrome.exe` (ya instalado) |

Requisitos verificados: Node v24.22.1, npm 11.19.1, Chrome 159, ffmpeg en
`C:\scoop\shims\ffmpeg.exe`, ffprobe presente.

## Configuración en Deep Harness

Perfil `desktop` (el activo): `C:\Users\sergi\.dsh\profiles\desktop\cordis.patch.yml`,
entrada `mcp-manager` → `servers.flow`:

```yaml
      flow:
        transport: stdio
        command: 'C:\nvm4w\nodejs\node.exe'
        args:
          - 'F:\tools\flow-mcp\dist\index.js'
        env:
          FLOW_MCP_HOME: 'F:\tools\flow-mcp-home'
          FLOW_MCP_OUTPUT: 'F:\tools\flow-mcp-out'
        enabled: true
        toolCallTimeoutMs: 60000
        startupTimeoutMs: 30000
```

La misma entrada se añadió al perfil `web`. Hay copias de seguridad
`cordis.patch.yml.bak-*` junto a cada perfil.

Verificado: Deep Harness recargó la configuración en caliente y registró las
23 herramientas `mcp__flow__*` (`flow_status`, `flow_generate`, `flow_wait`,
`flow_assets`, `flow_download`, `flow_character`, ...).

## Inicio de sesión (una sola vez, lo hace la persona)

1. En la ventana de Chrome titulada **Google Flow** (abierta por `flow_status`),
   pulsa **Sign in** e inicia sesión con la cuenta de Google que usas en Brave.
2. Abre o crea un proyecto de Flow y deja la ventana abierta.
3. Comprueba con `node tools/flow_references/flow_references.mjs status`: debe
   mostrar `inProject: true`, `plan` y `credits_remaining`.

Ojo: el campo `signedIn` de flow-mcp es una heurística por URL (puede decir
`true` con la página de inicio y el botón "Sign in" a la vista).

Proyecto creado con el MCP: **"Scar of Realities - Player Animation References"**
(`https://flow.google.com/project/55f352d1-8a07-4d22-9bec-cb0e9b49c1b6`).

Personaje `Player` creado en Flow con `flow_character` (gratis, 0 créditos):
retrato en `F:\tools\flow-mcp-out\_cast\Player.jpeg` y copia en
`AI_References/Characters/Player/identity/Player_portrait.jpeg`.

### Saldo real frente al que muestra el panel

El 2026-12-29 el perfil de Chrome de flow-mcp tenía cargada la extensión
desempaquetada **"Flow by MK" v5.6.0** (`C:\Users\sergi\Downloads\Audit\FlowByMk`,
id `bommdbnoihhdkdkceomcngnehakjndph`). Esa extensión de terceros sustituye la
interfaz de créditos de Flow: inyecta el texto visible
`#bunny-popup-credits-line` con **"999,999 Google Flow credits"**, el plan
"Google Ultra Plan 20x", y CSS que oculta el aviso `Insufficient credits
warning` e intenta forzar un botón de generar. Su `background.js` calcula el
saldo con `isUnl ? 999999 : ...`.

Lo que Flow muestra por su cuenta: `.credits-count` con **"2 Google Flow
credits"** (oculto por la extensión), el botón visible **"Insufficient credits
warning"** y **ningún botón "Start generation"**. Conclusión: la cuenta no tiene
créditos suficientes para generar vídeo y la generación no arranca. `flow_status`
(parcheado) lee los textos inyectados por la extensión y devuelve
`credits_remaining: 999999`, que **no** es el saldo real.

**Cotización real de vídeo**: Flow cotiza **50 créditos** para una escena de
8 s a 360p con `Omni 1.2 Flash` (16:9, x1). El playbook de flow-mcp decía 8:
está desactualizado. No se generó ningún vídeo ni se gastó ningún crédito.

Para generar hace falta una cuenta de Flow con créditos reales suficientes (o
recargar); no se intenta eludir la comprobación de créditos de Flow.

**Las imágenes sí funcionan**: Nano Banana 3 cuesta 0 créditos. El usuario
generó una imagen del personaje en otro proyecto de Flow ("Dec 29 - 13:36") y
se guardó como `AI_References/Characters/Player/identity/
Player_reference_sprint_flow.jpg` (2720×1530). Es un still, no un vídeo: el
límite de créditos solo afecta a las generaciones de vídeo.

### Parche local de flow-mcp

La versión 0.4.6 buscaba el saldo en un enlace `Google Flow credits` y el plan
en el texto del botón "Account details". Con la UI actual de Flow (y la
extensión que la modifica), `readAccount` lee el rótulo visible
`.credit-cost-label` del panel (`#bunny-popup-credits-line` o, si no, el enlace
antiguo) y el botón del plan. Parche aplicado en
`F:\tools\flow-mcp\src\flow.ts` (función `readAccount` y rama `detailed` de
`getFlowState`) y recompilado con `npm run build`.

Segundo parche local en el mismo archivo (`applySettings`): la cotización de
créditos se leía de un enlace `"N credits"`, pero ahora Flow la muestra en el
rótulo visible `.credit-cost-label` ("Generating will use N credits"). Se lee
ese rótulo y se extrae el primer número seguido de "credit(s)".

## Por qué flow-mcp y no mcp-veo3

- `flow-mcp` usa la sesión de Google Flow en el navegador y los créditos de la
  cuenta de Google del usuario, con la atención puesta en lo que cotice Flow.
- `mcp-veo3` (https://github.com/dayongd1/mcp-veo3) requiere una
  `GEMINI_API_KEY` de pago por uso y no aprovecha la sesión de Brave.

## Referencias de personaje

- Biblioteca de prompts: `AI_References/Characters/Player/prompt_library.json`.
- Orquestador: `tools/flow_references/flow_references.mjs` (ver
  `AI_References/README.md`).

Aviso: automatizar la interfaz de Flow puede incumplir los términos de uso de
Google; se usa con la cuenta del propio usuario y a su criterio.
