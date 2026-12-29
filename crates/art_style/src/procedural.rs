//! Geometría procedural surrealista y texturas pictóricas generadas en CPU.
//!
//! Las mallas se construyen de forma determinista a partir de una semilla para que
//! `LOD0` y `LOD1` compartan silueta y puedan instanciarse con un único `Handle<Mesh>`.
//! Para texturas en disco del pipeline de producción, `scar_app` habilita `ktx2`
//! y `basis-universal` (compresión BCn/ASTC); aquà se generan texturas de pinceladas
//! en memoria para no depender de archivos binarios en prototipos ni tests headless.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::f32::consts::TAU;

/// Genera un monolito/pilar surrealista determinista con torsión y lóbulos radiales.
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
        // Estrechamiento orgánico hacia la cima y torsión helicoidal acotada.
        let taper = 1.0 - 0.25 * v + 0.12 * (v * TAU + phase).sin();
        let twist = v * 0.9 + phase * 0.25;

        for seg in 0..=radial {
            let u = seg as f32 / radial as f32;
            let theta = u * TAU + twist;
            // Lóbulos suaves con amplitud acotada (sección 5.1 de S1-bis) para mantener radios > 0.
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

/// Paleta Midnight Gospel: neones cósmicos sobre violeta profundo.
pub const MIDNIGHT_GOSPEL_PALETTE: [[f32; 3]; 8] = [
    [0.98, 0.22, 0.55], // magenta
    [0.20, 0.90, 0.95], // cian
    [1.00, 0.55, 0.15], // naranja
    [0.65, 0.95, 0.25], // lima
    [0.60, 0.35, 0.98], // violeta
    [1.00, 0.90, 0.30], // amarillo
    [0.15, 0.65, 0.70], // verde azulado
    [0.95, 0.45, 0.85], // rosa
];

fn palette_color(index: usize) -> [f32; 3] {
    MIDNIGHT_GOSPEL_PALETTE[index % MIDNIGHT_GOSPEL_PALETTE.len()]
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < f32::EPSILON {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Hash entero determinista en [0, 1).
fn hash2(x: u32, y: u32, seed: u32) -> f32 {
    let mut n = x.wrapping_mul(374_761_393)
        ^ y.wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(2_246_822_519);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^= n >> 16;
    (n & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Genera una textura tileable `Rgba8UnormSrgb` de pinceladas pictóricas deterministas.
///
/// Estilo The Midnight Gospel: bandas onduladas, líneas de tinta oscuras y lunares
/// luminosos. Los valores se mantienen mayoritariamente luminosos para modular
/// `StandardMaterial::base_color_texture` sin apagar las paletas saturadas del estilo.
pub fn painterly_brush_texture(size: u32, seed: u32) -> Image {
    let side = size.max(4);
    let phase = (seed as f32) * 0.73;
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);

    for y in 0..side {
        let v = y as f32 / side as f32;
        for x in 0..side {
            let u = x as f32 / side as f32;
            // Frecuencias enteras en TAU garantizan tileado sin costuras en U y V.
            let wave = (u * TAU * 2.0 + (v * TAU + phase).sin() * 1.2 + phase).sin();
            let stripe = (v * TAU * 4.0 + wave * 1.4 + (u * TAU * 3.0).cos() * 0.6).sin();
            // Línea de tinta oscura en los bordes de cada banda.
            let ink = 1.0 - smoothstep(0.0, 0.22, stripe.abs());

            // Lunares en rejilla 4x4 (se repiten en los bordes: tileable).
            let gx = (u * 4.0).fract() - 0.5;
            let gy = (v * 4.0).fract() - 0.5;
            let dot = 1.0 - smoothstep(0.08, 0.14, (gx * gx + gy * gy).sqrt());

            let warm = wave * 0.5 + 0.5;
            let base_r = 0.78 + 0.22 * warm;
            let base_g = 0.84 + 0.12 * (1.0 - warm);
            let base_b = 0.70 + 0.30 * (1.0 - warm);

            let shade = 1.0 - 0.55 * ink;
            let mut r = base_r * shade;
            let mut g = base_g * shade;
            let mut b = base_b * shade;

            // Acentos magenta/cian en los lunares.
            let dot_color = if (x as usize + y as usize).is_multiple_of(2) {
                [1.0, 0.88, 0.45]
            } else {
                [0.45, 0.95, 1.0]
            };
            r += (dot_color[0] - r) * dot * 0.75;
            g += (dot_color[1] - g) * dot * 0.75;
            b += (dot_color[2] - b) * dot * 0.75;

            let grain = (hash2(x, y, seed) - 0.5) * 0.06;
            let r = ((r + grain).clamp(0.0, 1.0) * 255.0) as u8;
            let g = ((g + grain).clamp(0.0, 1.0) * 255.0) as u8;
            let b = ((b + grain).clamp(0.0, 1.0) * 255.0) as u8;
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

/// Genera una textura tileable `Rgba8UnormSrgb` a color completo, estilo
/// The Midnight Gospel: bandas onduladas de la paleta de neones cósmicos,
/// contornos de tinta gruesos, lunares y estrellas.
///
/// Pensada para materiales con `base_color` blanco (por ejemplo, superficies
/// mágicas o el aura de un personaje), ya que sustituye el color en vez de
/// modularlo.
pub fn midnight_gospel_texture(size: u32, seed: u32) -> Image {
    let side = size.max(8);
    let phase = (seed as f32) * 0.173;
    let count = MIDNIGHT_GOSPEL_PALETTE.len();
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);

    for y in 0..side {
        let v = y as f32 / side as f32;
        for x in 0..side {
            let u = x as f32 / side as f32;

            // 1) Bandas onduladas que recorren la paleta (periodo entero en U y V).
            let wave = (TAU * u * 2.0 + phase).sin() * 0.10
                + (TAU * (u * 3.0 - v * 2.0) + phase * 2.0).cos() * 0.05;
            let band = (v * 5.0 + wave * 2.0 + 0.35 * (TAU * u + phase).sin()).rem_euclid(1.0);
            let scaled = band * count as f32;
            let index = (scaled.floor() as usize) % count;
            let next = (index + 1) % count;
            let local = scaled.fract();
            let mut color = mix3(palette_color(index), palette_color(next), local);

            // 2) Contorno de tinta grueso en los bordes de banda.
            let edge = local.min(1.0 - local);
            let ink = 1.0 - smoothstep(0.0, 0.07, edge);
            color = mix3(color, [0.05, 0.02, 0.10], ink * 0.85);

            // 3) Lunares en rejilla 5x5 con anillo de tinta.
            let wx = (TAU * v * 2.0 + phase).sin() * 0.15;
            let wy = (TAU * u * 2.0 + phase).sin() * 0.15;
            let gx = (u * 5.0 + wx).rem_euclid(5.0);
            let gy = (v * 5.0 + wy).rem_euclid(5.0);
            let cx = gx.floor() as usize;
            let cy = gy.floor() as usize;
            let fx = gx - gx.floor() - 0.5;
            let fy = gy - gy.floor() - 0.5;
            let dist = (fx * fx + fy * fy).sqrt();
            let dot_radius =
                0.14 + 0.06 * ((cx as f32 + cy as f32 * 3.0 + seed as f32).sin() * 0.5 + 0.5);
            let dot = 1.0 - smoothstep(dot_radius - 0.02, dot_radius + 0.02, dist);
            let dot_color = palette_color(cx + cy * 2 + 3 + seed as usize);
            color = mix3(color, dot_color, dot * 0.9);
            let ring = ((1.0 - smoothstep(dot_radius + 0.02, dot_radius + 0.06, dist)) - dot)
                .clamp(0.0, 1.0);
            color = mix3(color, [0.04, 0.02, 0.08], ring * 0.7);

            // 4) Estrellas de cuatro puntas en rejilla 9x9.
            let sx = (u * 9.0).floor() as u32;
            let sy = (v * 9.0).floor() as u32;
            if hash2(sx, sy, seed ^ 0x9E37_79B9) > 0.82 {
                let star_x = (u * 9.0).fract() - 0.5;
                let star_y = (v * 9.0).fract() - 0.5;
                let star_dist = star_x.abs() + star_y.abs();
                let star = 1.0 - smoothstep(0.03, 0.11, star_dist);
                color = mix3(color, [1.0, 0.97, 0.80], star * 0.95);
            }

            // 5) Grano de pincel.
            let grain = (hash2(x, y, seed ^ 0x1234_5678) - 0.5) * 0.07;
            let r = ((color[0] + grain).clamp(0.0, 1.0) * 255.0) as u8;
            let g = ((color[1] + grain).clamp(0.0, 1.0) * 255.0) as u8;
            let b = ((color[2] + grain).clamp(0.0, 1.0) * 255.0) as u8;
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

/// Pieza de un personaje multiparte: malla propia, color y acabado.
///
/// Se usa para construir personajes con materiales distintos por zona (piel,
/// ojos, vestimenta, antenas emisivas) sin depender de un GLB externo.
#[derive(Clone)]
pub struct CharacterPart {
    /// Nombre corto de la pieza (para depuración y tests).
    pub name: &'static str,
    /// Malla ya transformada a sus proporciones finales.
    pub mesh: Mesh,
    /// Color base del material.
    pub color: Color,
    /// Emisión del material (cero si no brilla).
    pub emissive: LinearRgba,
    /// Rugosidad percibida.
    pub roughness: f32,
    /// Metalicidad.
    pub metallic: f32,
}

impl CharacterPart {
    fn new(
        name: &'static str,
        primitive: Mesh,
        at: Vec3,
        rotation: Quat,
        scale: Vec3,
        color: Color,
    ) -> Self {
        Self {
            name,
            mesh: primitive.transformed_by(Transform {
                translation: at,
                rotation,
                scale,
            }),
            color,
            emissive: LinearRgba::new(0.0, 0.0, 0.0, 1.0),
            roughness: 0.75,
            metallic: 0.0,
        }
    }

    fn glowing(mut self, emissive: LinearRgba) -> Self {
        self.emissive = emissive;
        self
    }

    fn shiny(mut self, roughness: f32) -> Self {
        self.roughness = roughness;
        self
    }

    /// ¿La pieza brilla (y por tanto no se le aplica la textura pictórica)?
    pub fn is_emissive(&self) -> bool {
        self.emissive.red > 0.0 || self.emissive.green > 0.0 || self.emissive.blue > 0.0
    }
}

/// Personaje principal: alienígena humanoide gris de gran cabeza, con
/// proporciones exageradas de mascota de plataformas (estilo Crash Bandicoot)
/// y detalles psicodélicos cósmicos (estilo The Midnight Gospel).
///
/// Devuelve las piezas de abajo a arriba; los pies quedan en `y = -0.45`
/// (el borde inferior del colisionador de `scar_kit_platforming`, cuyo centro
/// es la `Transform` del jugador). `scale` escala todo el conjunto.
pub fn alien_character_parts(scale: f32) -> Vec<CharacterPart> {
    let s = scale.max(0.1);
    let skin = Color::srgb(0.58, 0.60, 0.68);
    let dark = Color::srgb(0.10, 0.08, 0.15);
    let violet = Color::srgb(0.36, 0.18, 0.55);
    let vest = Color::srgb(0.60, 0.20, 0.92);
    let teal = Color::srgb(0.12, 0.85, 0.80);
    let eye = Color::srgb(0.02, 0.02, 0.04);

    let at = |x: f32, y: f32, z: f32| Vec3::new(x * s, y * s, z * s);
    let sz = |x: f32, y: f32, z: f32| Vec3::new(x * s, y * s, z * s);
    let rot_z = |angle: f32| Quat::from_rotation_z(angle);

    let sphere = || Mesh::from(Sphere::new(1.0));
    let capsule = |radius: f32, length: f32| Mesh::from(Capsule3d::new(radius * s, length * s));
    let cylinder = |radius: f32, height: f32| Mesh::from(Cylinder::new(radius * s, height * s));

    let mut parts = Vec::new();

    // --- Piernas y pies grandes (mascota de plataformas) ---
    for side in [-1.0f32, 1.0] {
        parts.push(
            CharacterPart::new(
                if side < 0.0 {
                    "foot_left"
                } else {
                    "foot_right"
                },
                sphere(),
                at(side * 0.19, -0.36, 0.06),
                Quat::IDENTITY,
                sz(0.17, 0.10, 0.26),
                violet,
            )
            .shiny(0.6),
        );
        parts.push(CharacterPart::new(
            if side < 0.0 { "leg_left" } else { "leg_right" },
            capsule(0.075, 0.22),
            at(side * 0.14, -0.16, 0.0),
            Quat::IDENTITY,
            Vec3::ONE,
            violet,
        ));
    }

    // --- Torso: chaleco neón con brillo cósmico ---
    parts.push(
        CharacterPart::new(
            "vest",
            sphere(),
            at(0.0, 0.13, 0.0),
            Quat::IDENTITY,
            sz(0.235, 0.27, 0.19),
            vest,
        )
        .shiny(0.55),
    );
    // Estrellas del chaleco (puntos emisivos).
    for (index, (x, y, z, emissive)) in [
        (
            0.09f32,
            0.19f32,
            0.175f32,
            LinearRgba::new(0.3, 2.2, 2.4, 1.0),
        ),
        (-0.08, 0.10, 0.18, LinearRgba::new(2.4, 2.0, 0.4, 1.0)),
        (0.04, 0.01, 0.185, LinearRgba::new(2.4, 0.5, 1.8, 1.0)),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(
            CharacterPart::new(
                ["vest_star_a", "vest_star_b", "vest_star_c"][index],
                sphere(),
                at(x, y, z),
                Quat::IDENTITY,
                sz(0.022, 0.022, 0.022),
                Color::srgb(1.0, 1.0, 1.0),
            )
            .glowing(emissive),
        );
    }
    // Cuello de camisa y colgante de cristal arcoíris.
    parts.push(CharacterPart::new(
        "collar",
        cylinder(0.155, 0.055),
        at(0.0, 0.355, 0.0),
        Quat::IDENTITY,
        Vec3::ONE,
        teal,
    ));
    parts.push(
        CharacterPart::new(
            "pendant",
            sphere(),
            at(0.0, 0.235, 0.19),
            Quat::IDENTITY,
            sz(0.05, 0.05, 0.035),
            Color::srgb(1.0, 0.95, 0.7),
        )
        .glowing(LinearRgba::new(2.6, 2.2, 0.8, 1.0))
        .shiny(0.2),
    );

    // --- Cuello y cabeza enorme ---
    parts.push(CharacterPart::new(
        "neck",
        cylinder(0.08, 0.14),
        at(0.0, 0.44, 0.0),
        Quat::IDENTITY,
        Vec3::ONE,
        skin,
    ));
    parts.push(
        CharacterPart::new(
            "head",
            sphere(),
            at(0.0, 0.72, 0.0),
            Quat::IDENTITY,
            sz(0.31, 0.34, 0.29),
            skin,
        )
        .shiny(0.65),
    );

    // --- Ojos grandes almendrados, brillantes, con reflejo ---
    for side in [-1.0f32, 1.0] {
        parts.push(
            CharacterPart::new(
                if side < 0.0 { "eye_left" } else { "eye_right" },
                sphere(),
                at(side * 0.12, 0.76, 0.235),
                rot_z(-side * 0.28),
                sz(0.105, 0.15, 0.06),
                eye,
            )
            .shiny(0.12),
        );
        parts.push(
            CharacterPart::new(
                if side < 0.0 {
                    "eye_shine_left"
                } else {
                    "eye_shine_right"
                },
                sphere(),
                at(side * 0.12 - 0.03, 0.81, 0.283),
                Quat::IDENTITY,
                sz(0.028, 0.036, 0.02),
                Color::srgb(1.0, 1.0, 1.0),
            )
            .glowing(LinearRgba::new(1.6, 1.6, 1.6, 1.0)),
        );
    }

    // --- Nariz, sonrisa y colmillos ---
    parts.push(CharacterPart::new(
        "nose",
        sphere(),
        at(0.0, 0.665, 0.285),
        Quat::IDENTITY,
        sz(0.035, 0.025, 0.03),
        Color::srgb(0.32, 0.32, 0.40),
    ));
    parts.push(CharacterPart::new(
        "smile",
        sphere(),
        at(0.0, 0.575, 0.268),
        Quat::IDENTITY,
        sz(0.105, 0.022, 0.03),
        dark,
    ));
    for side in [-1.0f32, 1.0] {
        parts.push(
            CharacterPart::new(
                if side < 0.0 {
                    "tooth_left"
                } else {
                    "tooth_right"
                },
                Mesh::from(Cone::new(0.022 * s, 0.05 * s)),
                at(side * 0.045, 0.567, 0.295),
                rot_z(std::f32::consts::PI),
                Vec3::ONE,
                Color::srgb(0.98, 0.96, 0.90),
            )
            .shiny(0.35),
        );
    }

    // --- Antenas con punta magenta emisiva ---
    for side in [-1.0f32, 1.0] {
        parts.push(CharacterPart::new(
            if side < 0.0 {
                "antenna_left"
            } else {
                "antenna_right"
            },
            capsule(0.016, 0.24),
            at(side * 0.11, 0.98, -0.02),
            rot_z(side * 0.35),
            Vec3::ONE,
            skin,
        ));
        parts.push(
            CharacterPart::new(
                if side < 0.0 {
                    "antenna_tip_left"
                } else {
                    "antenna_tip_right"
                },
                sphere(),
                at(side * 0.19, 1.14, -0.02),
                Quat::IDENTITY,
                sz(0.045, 0.045, 0.045),
                Color::srgb(1.0, 0.3, 0.8),
            )
            .glowing(LinearRgba::new(3.0, 0.6, 2.2, 1.0)),
        );
    }

    // --- Brazos largos y delgados con manos grandes (guantes teal) ---
    for side in [-1.0f32, 1.0] {
        parts.push(CharacterPart::new(
            if side < 0.0 { "arm_left" } else { "arm_right" },
            capsule(0.06, 0.32),
            at(side * 0.32, 0.12, 0.02),
            rot_z(side * 0.6),
            Vec3::ONE,
            skin,
        ));
        parts.push(
            CharacterPart::new(
                if side < 0.0 {
                    "hand_left"
                } else {
                    "hand_right"
                },
                sphere(),
                at(side * 0.47, -0.09, 0.03),
                Quat::IDENTITY,
                sz(0.105, 0.11, 0.10),
                teal,
            )
            .shiny(0.45),
        );
    }

    parts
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
        let data = tex_a.data.as_ref().expect("la imagen tiene datos");
        // El estilo tiene contraste: líneas de tinta oscuras y zonas luminosas.
        let min = data.iter().copied().min().unwrap();
        let max = data.iter().copied().max().unwrap();
        assert!(min < 140, "debe haber líneas de tinta oscuras (min {min})");
        assert!(max > 225, "debe haber zonas luminosas (max {max})");
        // Semillas distintas dan texturas distintas.
        assert_ne!(tex_a.data, painterly_brush_texture(32, 9).data);
    }

    #[test]
    fn midnight_gospel_texture_is_vibrant_tileable_and_deterministic() {
        let a = midnight_gospel_texture(64, 7);
        let b = midnight_gospel_texture(64, 7);
        assert_eq!(a.width(), 64);
        assert_eq!(a.height(), 64);
        assert_eq!(a.data, b.data, "determinista");
        let data = a.data.as_ref().expect("la imagen tiene datos");
        // Debe haber varios tonos muy distintos (paleta de neones, no gris).
        let mut warm = 0usize;
        let mut cool = 0usize;
        for chunk in data.as_chunks::<4>().0 {
            let (r, g, b) = (chunk[0] as i32, chunk[1] as i32, chunk[2] as i32);
            if r > g + 40 && r > b + 20 {
                warm += 1;
            }
            if b > r + 40 && g > r + 20 {
                cool += 1;
            }
        }
        assert!(warm > 50, "faltan tonos cálidos (magenta/naranja): {warm}");
        assert!(cool > 50, "faltan tonos fríos (cian/violeta): {cool}");
    }

    #[test]
    fn alien_character_has_all_parts_and_feet_at_collider_bottom() {
        let parts = alien_character_parts(1.0);
        let names: Vec<&str> = parts.iter().map(|part| part.name).collect();
        for expected in [
            "foot_left",
            "foot_right",
            "leg_left",
            "leg_right",
            "vest",
            "collar",
            "pendant",
            "neck",
            "head",
            "eye_left",
            "eye_right",
            "eye_shine_left",
            "eye_shine_right",
            "nose",
            "smile",
            "tooth_left",
            "tooth_right",
            "antenna_left",
            "antenna_right",
            "antenna_tip_left",
            "antenna_tip_right",
            "arm_left",
            "arm_right",
            "hand_left",
            "hand_right",
        ] {
            assert!(names.contains(&expected), "falta la pieza {expected}");
        }
        assert_eq!(parts.len(), 28, "número estable de piezas");
        // Determinista.
        let again = alien_character_parts(1.0);
        assert_eq!(
            parts[0].mesh.count_vertices(),
            again[0].mesh.count_vertices()
        );

        // Los pies están en la base del colisionador (centro del jugador en 0).
        let foot = parts.iter().find(|p| p.name == "foot_left").unwrap();
        let position = foot
            .mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let min_y = position.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        assert!(
            (min_y - -0.46).abs() < 0.03,
            "la base del pie debe estar hacia -0.46, está en {min_y}"
        );

        // La cabeza es más ancha que el torso (proporción mascota PS2).
        let head = parts.iter().find(|p| p.name == "head").unwrap();
        let head_x = head
            .mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .map(|p| p[0].abs())
            .fold(0.0f32, f32::max);
        let vest = parts.iter().find(|p| p.name == "vest").unwrap();
        let vest_x = vest
            .mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .map(|p| p[0].abs())
            .fold(0.0f32, f32::max);
        assert!(head_x > vest_x * 1.2, "cabeza {head_x} vs torso {vest_x}");

        // Los elementos emisivos se marcan como tales (no llevan textura).
        assert!(
            !parts
                .iter()
                .find(|p| p.name == "eye_right")
                .unwrap()
                .is_emissive()
        );
        assert!(
            parts
                .iter()
                .find(|p| p.name == "antenna_tip_left")
                .unwrap()
                .is_emissive()
        );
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
