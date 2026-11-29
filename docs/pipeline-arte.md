# Pipeline de arte: Blender → textura → Bevy

Cómo producir una textura pictórica para el juego sin tocar código.
Herramientas: **Blender** (3D y horneado), **Krita** (pintura 2D).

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
