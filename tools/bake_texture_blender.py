"""Hornea una textura pictórica en Blender para usarla en Bevy.

Requisitos: Blender abierto con el addon MCP conectado (localhost:9876).
Uso: lo ejecuta el agente a través de la herramienta MCP de Blender, no como
script suelto de Python, porque necesita `bpy`.

Pasos que realiza (verificado el 2026-11-26 con Blender 5.3):
1. Crea un plano con un material procedural (ruido -> rampa de color).
2. Asigna una imagen nueva 512x512 como destino del horneado.
3. Hornea con Cycles (EEVEE no soporta bake: "Current render engine does not
   support baking").
4. Guarda la imagen en assets/textures/baked_style.png.

En Bevy se carga con `scar_art_style::procedural::baked_style_texture`.
"""

BAKE_SCRIPT = r'''
import bpy

# Escena de horneado: plano con material pictórico procedural.
for obj in list(bpy.data.objects):
    if obj.type == 'MESH':
        bpy.data.objects.remove(obj, do_unlink=True)

bpy.ops.mesh.primitive_plane_add(size=2, location=(0, 0, 0))
plane = bpy.context.active_object
plane.name = 'BakePlane'

mat = bpy.data.materials.new('PainterlyBake')
mat.use_nodes = True
nt = mat.node_tree
nodes, links = nt.nodes, nt.links
bsdf = nodes['Principled BSDF']

tex = nodes.new('ShaderNodeTexCoord')
noise = nodes.new('ShaderNodeTexNoise')
noise.inputs['Scale'].default_value = 4.0
noise.inputs['Detail'].default_value = 6.0
ramp = nodes.new('ShaderNodeValToRGB')
ramp.color_ramp.elements[0].color = (0.12, 0.03, 0.25, 1.0)
ramp.color_ramp.elements[1].color = (0.95, 0.45, 0.85, 1.0)
links.new(tex.outputs['Generated'], noise.inputs['Vector'])
links.new(noise.outputs['Fac'], ramp.inputs['Fac'])
links.new(ramp.outputs['Color'], bsdf.inputs['Base Color'])
plane.data.materials.append(mat)

img = bpy.data.images.new('BakedStyle', width=512, height=512)
tex_node = nodes.new('ShaderNodeTexImage')
tex_node.image = img
nodes.active = tex_node

# Cycles es el único motor del build que soporta bake.
scene = bpy.context.scene
scene.render.engine = 'CYCLES'
scene.cycles.samples = 16
scene.cycles.device = 'CPU'

bpy.ops.object.select_all(action='DESELECT')
plane.select_set(True)
bpy.context.view_layer.objects.active = plane
scene.render.bake.use_pass_direct = False
scene.render.bake.use_pass_indirect = False
scene.render.bake.use_pass_color = True
bpy.ops.object.bake(type='DIFFUSE', margin=4, use_clear=True)

img.filepath_raw = r'F:\projects\Scar of Realities\assets\textures\baked_style.png'
img.file_format = 'PNG'
img.save()
print('baked y guardado:', img.filepath_raw, img.size[:])
'''

if __name__ == "__main__":
    print("Este script se ejecuta a través del MCP de Blender (herramienta execute_blender_code).")
    print(BAKE_SCRIPT)
