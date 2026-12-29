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
`true` con la página de inicio y el botón "Sign in" a la vista); la verdadera
comprobación es que aparezca el plan y los créditos (`inProject: true`).

Proyecto creado con el MCP: **"Scar of Realities - Player Animation References"**
(`https://flow.google.com/project/55f352d1-8a07-4d22-9bec-cb0e9b49c1b6`).

Estado verificado el 2026-12-29: cuenta `BeatrizRocha@flowbymk.com`, plan
**Google Ultra Plan 20x**, **999 999 créditos** restantes. Personaje `Player`
creado en Flow con `flow_character` (gratis): retrato en
`F:\tools\flow-mcp-out\_cast\Player.jpeg` y copia en
`AI_References/Characters/Player/identity/Player_portrait.jpeg`.

**Cotización real de vídeo**: una escena de 8 s a 360p con `Omni 1.2 Flash`
(16:9, x1) costó 50 créditos según Flow (consulta con `max_credits: 0`, no se
generó nada). El playbook de flow-mcp decía 8 créditos: está desactualizado.

### Parche local de flow-mcp

La versión 0.4.6 buscaba el saldo en un enlace `Google Flow credits` y el plan
en el texto del botón "Account details". La UI actual de Flow los muestra
distinto: el saldo está en el `span` visible `#bunny-popup-credits-line`
("999,999 Google Flow credits") y el plan en un botón del panel ("Google Ultra
Plan 20x"); el texto "2 Google Flow credits" que aparece en el DOM es un
contador oculto. Por eso `flow_status` devolvía `plan: ""` y omitía
`credits_remaining`.

Parche aplicado en `F:\tools\flow-mcp\src\flow.ts` (función `readAccount` y rama
`detailed` de `getFlowState`) y recompilado con `npm run build`. Queda anotado
aquí para reaplicarlo si se actualiza flow-mcp con `git pull`.

Segundo parche local en el mismo archivo (`applySettings`): la cotización de
créditos se leía de un enlace `"N credits"`, pero ahora Flow la muestra en el
rótulo visible `.credit-cost-label` ("Generating will use N credits"). Se lee
ese rótulo y se extrae el primer número seguido de "credit(s)".

## Por qué flow-mcp y no mcp-veo3

- `flow-mcp` usa la sesión de Google Flow en el navegador y los **créditos
  gratuitos diarios** de la cuenta (50 créditos/día; los vídeos 360p cuestan 1
  crédito/s, 720p 3 créditos/s hasta 10 s).
- `mcp-veo3` (https://github.com/dayongd1/mcp-veo3) requiere una
  `GEMINI_API_KEY` de pago por uso y no aprovecha la cuenta de Brave.

## Referencias de personaje

- Biblioteca de prompts: `AI_References/Characters/Player/prompt_library.json`.
- Orquestador: `tools/flow_references/flow_references.mjs` (ver
  `AI_References/README.md`).

Aviso: automatizar la interfaz de Flow puede incumplir los términos de uso de
Google; se usa con la cuenta del propio usuario y a su criterio.
