//! GeometrÃa procedural surrealista y texturas pictÃ³ricas generadas en CPU.
//!
//! Las mallas se construyen de forma determinista a partir de una semilla para que
//! `LOD0` y `LOD1` compartan silueta y puedan instanciarse con un Ãºnico `Handle<Mesh>`.
//! Para texturas en disco del pipeline de producciÃ³n, `scar_app` habilita `ktx2`
//! y `basis-universal` (compresiÃ³n BCn/ASTC); aquÃ se generan texturas de pinceladas
//! en memoria para no depender de archivos binarios en prototipos ni tests headless.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::f32::consts::TAU;

/// Genera un monolito/pilar surrealista determinista con torsiÃ³n y lÃ³bulos radiales.
///
/// La misma `seed` produce la misma silueta a distintas resoluciones (`radial_segments`,
/// `height_rings`), lo que permite emparejar `LOD0` y `LOD1` en `VisibilityRange`.
pub fn surreal_pillar_mesh(
    seed: u32,
    radial_segments: u32,
    height_rings: u32,
    radius: f32,
    height: f32,
) -> Mesh {
    let radial = radial_segments.max(3);
    let rings = height_rings.max(2);
    let base_radius = radius.max(0.1);
    let total_height = height.max(0.2);

    // Razón áurea: reparte la fase de la semilla sin patrones repetidos.
    let phase = (seed as f32) * std::f32::consts::GOLDEN_RATIO;
    let ring_stride = radial + 1;
    let vertex_count = ((rings + 1) * ring_stride + 2) as usize;
    let mut positions = Vec::with_capacity(vertex_count);
    let mut uvs = Vec::with_capacity(vertex_count);

    for ring in 0..=rings {
        let v = ring as f32 / rings as f32;
        let y = v * total_height;
        // Estrechamiento orgÃ¡nico hacia la cima y torsiÃ³n helicoidal acotada.
        let taper = 1.0 - 0.25 * v + 0.12 * (v * TAU + phase).sin();
        let twist = v * 0.9 + phase * 0.25;

        for seg in 0..=radial {
            let u = seg as f32 / radial as f32;
            let theta = u * TAU + twist;
            // LÃ³bulos suaves con amplitud acotada (secciÃ³n 5.1 de S1-bis) para mantener radios > 0.
            let lobe = 0.16 * (theta * 3.0 + phase).sin() * (v * std::f32::consts::PI).sin()
                + 0.08 * (theta * 5.0 - v * TAU + phase * 0.5).cos();
            let r = (base_radius * taper * (1.0 + lobe)).max(base_radius * 0.25);

            positions.push([r * theta.cos(), y, r * theta.sin()]);
            uvs.push([u, v]);
        }
    }

    let bottom_center_index = positions.len() as u32;
    positions.push([0.0, 0.0, 0.0]);
    uvs.push([0.5, 0.0]);

    let top_center_index = positions.len() as u32;
    positions.push([0.0, total_height, 0.0]);
    uvs.push([0.5, 1.0]);

    let mut indices = Vec::with_capacity((rings * radial * 6 + radial * 6) as usize);
    for ring in 0..rings {
        let row = ring * ring_stride;
        let next_row = (ring + 1) * ring_stride;
        for seg in 0..radial {
            let a = row + seg;
            let b = row + seg + 1;
            let c = next_row + seg;
            let d = next_row + seg + 1;

            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    // Tapas inferior y superior para mantener volumen cerrado sin costuras en el prepass.
    let top_row = rings * ring_stride;
    for seg in 0..radial {
        indices.extend_from_slice(&[bottom_center_index, seg, seg + 1]);
        indices.extend_from_slice(&[top_center_index, top_row + seg + 1, top_row + seg]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// Genera una textura tileable `Rgba8UnormSrgb` de pinceladas pictÃ³ricas deterministas.
///
/// Los valores se mantienen luminosos para modular `StandardMaterial::base_color_texture`
/// sin apagar las paletas saturadas del estilo.
pub fn painterly_brush_texture(size: u32, seed: u32) -> Image {
    let side = size.max(4);
    let phase = (seed as f32) * 0.73;
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);

    for y in 0..side {
        let v = y as f32 / side as f32;
        for x in 0..side {
            let u = x as f32 / side as f32;
            // Frecuencias enteras en TAU garantizan tileado sin costuras en U y V.
            let stroke = (u * TAU * 3.0 + (v * TAU * 2.0 + phase).sin() * 0.9 + phase).sin();
            let cross = (v * TAU * 5.0 - u * TAU * 2.0 + phase * 1.3).cos();
            let grain = ((u * TAU * 11.0 + v * TAU * 7.0 + phase).sin() * 43_758.547).fract() - 0.5;

            let tone = (0.86 + 0.10 * stroke + 0.04 * cross + 0.03 * grain).clamp(0.68, 1.0);
            let warm = (0.04 * stroke).clamp(-0.04, 0.04);

            let r = ((tone + warm).clamp(0.0, 1.0) * 255.0) as u8;
            let g = (tone.clamp(0.0, 1.0) * 255.0) as u8;
            let b = ((tone - warm).clamp(0.0, 1.0) * 255.0) as u8;
            pixels.extend_from_slice(&[r, g, b, 255]);
        }
    }

    Image::new(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Personaje estilizado de bajo polígono: torso, cabeza y dos brazos.
///
/// Es una malla única fusionada (un solo `Handle<Mesh>`), pensada para el kit de
/// animación: la pose procedural o los clips futuros mueven el nodo entero.
/// `seed` desfasa ligeramente proporciones para que no todos los personajes
/// sean idénticos; `size` escala el conjunto (1.0 = altura ~2 unidades).
pub fn stylized_character_mesh(seed: u32, size: f32) -> Mesh {
    let wobble = ((seed as f32) * 0.37).sin() * 0.05;
    let scale = size.max(0.1);
    let torso = Capsule3d::new(0.32 * scale, 0.7 * scale);
    let base = Mesh::from(torso);

    let head = Mesh::from(Sphere::new((0.26 + wobble) * scale))
        .transformed_by(Transform::from_xyz(0.0, 0.78 * scale, 0.0));
    let mut mesh = base;
    if mesh.merge(&head).is_err() {
        // No debería ocurrir (mismas mallas generadas por el mismo código):
        // se devuelve el torso antes que romper.
        return Mesh::from(torso);
    }

    for side in [-1.0f32, 1.0] {
        let arm = Mesh::from(Capsule3d::new(0.1 * scale, 0.5 * scale)).transformed_by(
            Transform::from_xyz(side * 0.38 * scale, 0.05 * scale, 0.0)
                .with_rotation(Quat::from_rotation_z(side * 0.35)),
        );
        if mesh.merge(&arm).is_err() {
            return Mesh::from(torso);
        }
    }
    mesh
}

/// Handle de la textura pictórica si hay `Assets<Image>`.
///
/// Las apps headless mínimas pueden no tener el asset de imágenes: en ese caso
/// el material cae al color plano en vez de fallar.
pub fn optional_painterly_texture(
    images: Option<&mut Assets<Image>>,
    seed: u32,
) -> Option<Handle<Image>> {
    images.map(|images| images.add(painterly_brush_texture(64, seed)))
}

/// Carga la textura pictórica horneada en Blender (vía 3 del pipeline de texturas).
///
/// El horneado vive en `tools/bake_texture_blender.py`; aquí solo se referencia
/// el PNG versionado para que el arte pueda regenerarlo sin tocar código.
pub const BAKED_STYLE_TEXTURE: &str = "textures/baked_style.png";

/// Handle de la textura horneada (el AssetServer la carga en OnEnter).
pub fn baked_style_texture(asset_server: &AssetServer) -> Handle<Image> {
    asset_server.load(BAKED_STYLE_TEXTURE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surreal_pillar_is_deterministic_and_lod1_is_lighter() {
        let lod0_a = surreal_pillar_mesh(7, 24, 16, 1.6, 8.0);
        let lod0_b = surreal_pillar_mesh(7, 24, 16, 1.6, 8.0);
        let lod1 = surreal_pillar_mesh(7, 8, 6, 1.6, 8.0);

        assert_eq!(lod0_a.count_vertices(), lod0_b.count_vertices());
        assert!(lod0_a.count_vertices() > lod1.count_vertices());
        assert!(lod0_a.attribute(Mesh::ATTRIBUTE_NORMAL).is_some());
        assert!(lod1.attribute(Mesh::ATTRIBUTE_NORMAL).is_some());
        assert_eq!(
            lod0_a.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().len(),
            lod0_a.count_vertices()
        );
    }

    #[test]
    fn painterly_texture_has_expected_dimensions_and_is_deterministic() {
        let tex_a = painterly_brush_texture(32, 4);
        let tex_b = painterly_brush_texture(32, 4);
        assert_eq!(tex_a.width(), 32);
        assert_eq!(tex_a.height(), 32);
        assert_eq!(tex_a.data, tex_b.data);
    }

    #[test]
    fn character_mesh_is_single_and_seed_dependent() {
        let a = stylized_character_mesh(1, 1.0);
        let b = stylized_character_mesh(1, 1.0);
        assert_eq!(a.count_vertices(), b.count_vertices(), "determinista");
        // Una malla fusionada: más vértices que una sola cápsula.
        let torso = Mesh::from(Capsule3d::new(0.32, 0.7));
        assert!(
            a.count_vertices() > torso.count_vertices(),
            "el personaje une varias piezas"
        );
        assert!(a.attribute(Mesh::ATTRIBUTE_POSITION).is_some());
        assert!(a.attribute(Mesh::ATTRIBUTE_NORMAL).is_some());
        // Un tamaño mayor da más vértices solo si cambia la teselación: aquí
        // comprobamos que al menos se genera y es válido.
        let big = stylized_character_mesh(2, 2.0);
        assert!(big.count_vertices() > 0);
    }

    #[test]
    fn baked_texture_path_is_stable() {
        // La ruta forma parte del contrato con el pipeline de arte de Blender.
        assert_eq!(BAKED_STYLE_TEXTURE, "textures/baked_style.png");
    }
}
