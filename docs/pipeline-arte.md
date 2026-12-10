# Pipeline de arte: Blender → textura → Bevy

Cómo producir una textura pictórica para el juego sin tocar código.
Herramientas: **Blender** (3D y horneado), **Krita** (pintura 2D) y
**Sculta** (modelado headless en Rust, opcional).

## Sculta frente a Blender

[Sculta](https://github.com/wrong-nebula/sculta) es un motor de modelado 3D
headless en Rust puro (CLI + MCP) pensado para agentes: lenguaje declarativo
`Sculta-Pipe`, booleanos, exportación GLB/OBJ/STL/STEP y previsualización PNG.

| Uso | Herramienta |
|---|---|
| Modelado de props y personajes por texto | **Sculta** (rápido, 1,7 MB, sin GUI) |
| Horneado de texturas (Cycles) | **Blender** (Sculta no hornea texturas) |
| Rigging y animación de clips | **Blender** |
| Pintura manual de texturas | **Krita** |

Ejemplo verificado (genera `assets/models/eco_crystal.glb`):

```powershell
# Los fuentes viven en assets_src/sculta y los GLB generados se versionan.
$env:SCULTA_BIN = 'C:\ruta\sculta.exe'   # o tener sculta en PATH
.\tools\sculta\generate_assets.ps1
```

El script, por cada `.sculta` de `assets_src/sculta`:

1. exporta a `assets/models/<nombre>.glb` con `eval --strict --scene`,
2. inspecciona el GLB con `inspect --json`,
3. **falla** si la malla no es watertight o tiene aristas no manifold.

Fuentes actuales: `props/eco_crystal`, `props/pickup_orb` (3 LODs en un GLB) y
`kits/room_kit` (suelo + 4 pilares). El resultado se verifica además con
`sculta inspect <archivo>`: malla watertight, genus, volumen y caja.

Además del CLI, Sculta ofrece un servidor MCP; añadirlo a la sesión es
configuración del perfil de DSH (la hace la persona usuaria).

## Por qué dos programas

Blender y Krita no se ejecutan uno dentro del otro: son aplicaciones
separadas que comparten archivos de imagen.

- **Krita** pinta (trazos irregulares, manchas, detalle a mano).
- **Blender** modela, compone nodos procedurales y hornea el resultado.
- **Bevy** carga el PNG final desde `assets/textures/`.

## Flujo

1. **Pintar en Krita** (opcional)
   - Lienzo cuadrado de 512 o 1024 px, PNG RGBA.
   - Guardar en `assets/textures/source/` (las fuentes sí se versionan).

2. **Componer y hornear en Blender**
   - Plano con UVs y un material con nodos:
     - la imagen pintada (`ShaderNodeTexImage`),
     - ruido / rampa de color para variación (`ShaderNodeTexNoise`),
     - una imagen destino vacía (`ShaderNodeTexImage` nueva) como nodo activo.
   - Motor **Cycles** (EEVEE no soporta bake: "Current render engine does not
     support baking"). Samples bajos (16) bastan para color plano.
   - `bpy.ops.object.bake(type='DIFFUSE', margin=4)` con los passes directo e
     indirecto desactivados y el de color activado.
   - Guardar la imagen destino como PNG.

3. **Cargar en Bevy**
   ```rust
   // En la dimensión, al entrar:
   let texture = scar_art_style::procedural::baked_style_texture(&asset_server);
   ```
   `BAKED_STYLE_TEXTURE` es la ruta estable (`textures/baked_style.png`).

## Script reproducible

`tools/bake_texture_blender.py` contiene el script exacto (crear plano,
material procedural, hornear con Cycles, guardar). Se ejecuta a través del MCP
de Blender, no como script suelto de Python, porque necesita `bpy`.

## Reglas

- El estilo global vive en `scar_art_style`; las texturas puntuales vienen de
  este pipeline cuando aportan lo que el shader no puede dar.
- Las fuentes (`assets/textures/source/`) se versionan; los horneados se
  regeneran.
- Formato final: PNG para prototipo, KTX2/BCn en producción (la app ya tiene
  `ktx2` y `basis-universal` habilitados).
