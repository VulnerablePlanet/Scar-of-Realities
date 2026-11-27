# ADR 0007: pipeline Blender -> glTF -> Bevy con Skein

- Estado: aceptado y verificado (2026-11-26)
- Fecha: 2026-11-26

## Contexto

Los artistas trabajan en Blender y necesitan que los datos de juego
(componentes ECS) viajen con el modelo, sin editar el glTF a mano.

## Decisión

- Exportación: Blender -> glTF 2.0 binario (`.glb`) con `export_extras=True`.
- Inserción de componentes: `bevy_skein = 0.7.0` (requiere `bevy ^0.20`), que lee
  `extras.skein` del glTF e inserta componentes vía reflexión.
- `bevy_gltf_components` queda prohibido: su última versión soporta Bevy 0.14.

## Regla crítica de autoría (verificada)

En Blender, el extra `skein` debe asignarse como **estructura nativa**, no texto:

```python
# CORRECTO: lista de dicts -> el exportador escribe JSON anidado
objeto['skein'] = [{"mi_crate::PlayerShip": {"speed": 7.5}}]

# INCORRECTO: string -> se exporta como string y Skein lo ignora
objeto['skein'] = '[{"mi_crate::PlayerShip": {"speed": 7.5}}]'
```

## Convenciones

- El nombre del componente en los extras es el `type_path` completo de Rust
  (`crate::Tipo`), el mismo que muestra el registro de tipos.
- El componente debe derivar `Reflect` con `#[reflect(Component)]` y registrarse
  con `app.register_type::<T>()`.
- Los materiales del `.glb` (`StandardMaterial`) se sustituyen en runtime por
  `StyleMaterial` sin tocar el modelo.
- Cada dimensión tiene su carpeta `assets/dims/dim_XX/` y su `dim_XX.assets.ron`.

## Requisitos de app mínima (spike sin DefaultPlugins)

`AssetPlugin`, `MeshPlugin`, `GltfPlugin`, `ScenePlugin`,
`WorldSerializationPlugin` y `SkeinPlugin`, en ese orden.

## Consecuencias

- El flujo fue validado de punta a punta: componente `PlayerShip { speed: 7.5 }`
  insertado en Bevy desde un `.glb` exportado en Blender 5.3.
- El addon de Blender y el crate evolucionan por separado; se fijan ambos por fase.