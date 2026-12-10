# Sculta aplicada al proyecto (investigación)

Auditado: Sculta v0.4.6, licencia **GPL-3.0-or-later**, clon en `%TEMP%\sculta-review`.
Método: lectura de docs/ejemplos/tests/código y ejecución real del CLI.

## Veredicto

**Sculta no sustituye a Blender.** Es un *compilador de geometría* headless,
determinista y diminuto (CLI + MCP + WASM): sirve para props, kits modulares,
LODs, UVs, vertex colors y validación geométrica. No hace rigging, animación,
horneado de texturas ni escenas.

Reparto de herramientas:

| Necesidad | Herramienta |
|---|---|
| Props, kits modulares, LODs, UVs, validación | **Sculta** |
| Horneado de texturas, rigging, clips de animación | **Blender** |
| Pintura manual de texturas | **Krita** |
| Runtime del juego | **Bevy** (Sculta nunca se distribuye con el juego) |

## Licencia: GPL-3.0

Los GLB generados por el CLI son salida de una herramienta y se pueden usar en
el juego. Pero **enlazar `sculta-core`/`sculta-lang` dentro del juego propietario
o distribuir el binario con él** abriría obligaciones GPL. Decisión: Sculta es
solo herramienta de autoría (proceso separado), nunca dependencia de runtime.

## Capacidades que nos sirven (verificadas)

| Capacidad | Aporte | Límite |
|---|---|---|
| Kernel poliédrico watertight (`WT=ok`, genus, volumen) | Mallas listas para Bevy sin caras abiertas | Es malla, no B-rep real |
| Booleanos BVH con `at=[...]` en lote | Detalle mecánico y tallados | Máx. 512 posiciones por lote |
| Bevel semántico, shell, inset, subsurf con crease | Biseles legibles sin índices de vértice | Bevel excesivo se recorta en silencio |
| Patrones lineales/radiales, `revolve`, `loft`, `sweep`, `text3d` | Sets, columnatas, anillos, perfiles | `text3d` solo A-Z/0-9/sin acentos |
| `decimate` QEM | LODs y proxies | **Descarta UVs, tangentes y COLOR_0**: decimar antes de `unwrap`/`vcolor` |
| `unwrap` LSCM + tangentes | Necesario para que la textura pictórica funcione en props | Sin control manual de seams |
| `vcolor` -> `COLOR_0` | Sombreado barato, muy afín al estilo pictórico | Bevy lo consume si el material lo usa |
| Escena mult-part con `group`/`inst`/`pivot` | Kits con jerarquía y origen en la base | Una malla/material por prototipo |
| Export GLB/STEP/3MF/STL/OBJ/SVG/PNG | Assets, planos e imprimibles | `.blend` requiere Blender local |
| `lint`, contactos, `clearance`, `section`, `features` | Puerta de calidad en CI | No hay `assert`: hay que parsear el JSON |
| Import GLB/OBJ/STL | Limpiar/variar assets existentes | **Pierde texturas, UVs, normales, skin y animaciones** |

## Mejoras priorizadas para el juego

| # | Prioridad | Mejora | Nota |
|---|---|---|---|
| 1 | P0 | Kits modulares de escenario con jerarquía y pivotes | `scar_kit_scenery` ya es data-driven y espera modelos |
| 2 | P0 | Props hero recurrentes (cristal Eco, orbe, checkpoint, meta) | `--render` de preview para documentarlos |
| 3 | P0 | Cadena de LODs desde una sola fuente | `decimate(faces=N)` y luego `unwrap`/`vcolor` |
| 4 | P1 | UVs + vertex colors para la textura pictórica | Requisito para `base_color_texture` en props |
| 5 | P1 | Avatar jerárquico tipo puppet con pivotes | Sin skinning: Bevy solo anima `Transform` de nodos |
| 6 | P1 | Validación geométrica en CI de props | `sculta lint --json` + `inspect --json` |
| 7 | P1 | Editar/limpiar GLB existentes | Ojo: pierde el look del original |
| 8 | P2 | Iconos de UI y planos técnicos | PNG sin alfa |
| 9 | P2 | Piezas imprimibles (STEP/3MF) | Fuera del juego |

## Límites frente a Blender

Rigging y pesos de huesos, animación de clips y morph targets, horneado y
pintura de texturas, materiales con nodos, escenas con luces y cámaras,
sculpting orgánico, B-rep con historial CAD, render fotorrealista y texto con
acentos. Para el juego: Sculta puede generar la mayoría de props y módulos, pero
el personaje animado, las texturas y el look final siguen pasando por
Blender/Krita.

## Integración propuesta

```text
assets_src/sculta/
  props/eco_crystal.sculta
  kits/room_kit.sculta
assets/models/            # GLB generados y versionados
tools/sculta/generate_assets.ps1
```

`generate_assets.ps1` por cada script: `sculta eval --strict --scene --out ...`,
luego `sculta inspect --json` y abortar si `watertight=false` o hay bordes no
manifold. En CI eso convierte el arte en algo verificable.

MCP (opcional, cuando se configure en el perfil): `sculta-mcp` con `--root`
confinado a `assets/`. No se añade al juego.

## Riesgos

- **Licencia GPL** si se enlaza o distribuye el binario: usar solo como herramienta.
- **Compatibilidad glTF con Bevy**: el GLB es estándar Y-up en metros y ya carga
  el cristal del Hub, pero no trae `extras.skein`: los componentes de juego se
  añaden en Rust por nombre de nodo.
- **Correctitud silenciosa**: `--strict` no detecta todo, así que siempre se
  valida con `inspect`/`lint`, no solo con el código de salida.
- **Pinear la versión** (0.x): guardar los scripts `.sculta` y el binario o usar
  una versión fija de npm.
