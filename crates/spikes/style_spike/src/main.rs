//! Spike S1: viabilidad y costo del estilo visual.
//!
//! Abre una ventana, instancia N mallas con `StyleMaterial` (contorno irregular y
//! textura pictorica), mide frame times durante una ventana de captura, guarda una
//! captura de pantalla y sale. Imprime p50/p95/p99 para comparar con el presupuesto.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use scar_art_style::{
    ArtStyle, OutlineSettings, ScreenOutlinePlugin, StyleMaterial, style_material,
};

/// Numero de objetos del estilo en pantalla (se puede sobreescribir con SPIKE_OBJECTS).
const OBJECTS: usize = 60;
/// Frames de calentamiento antes de medir.
const WARMUP: u32 = 60;
/// Frames medidos.
const MEASURED: u32 = 300;

#[derive(Resource)]
struct SpikeConfig {
    frames: u32,
    samples: Vec<f32>,
    captured: bool,
    frames_after_capture: u32,
}

fn main() {
    // Los assets viven en la raiz del workspace; el ejecutable corre desde target/.
    let workspace_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    // SAFETY: se ejecuta antes de crear hilos y el proceso no comparte entorno.
    unsafe {
        std::env::set_var("BEVY_ASSET_ROOT", workspace_root);
    }
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Style spike".into(),
                resolution: UVec2::new(1280, 720).into(),
                // Sin vsync para medir el costo real del shader.
                present_mode: bevy::window::PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(scar_art_style::ArtStylePlugin)
        .add_plugins(ScreenOutlinePlugin)
        .add_systems(Startup, setup)
        .add_systems(Update, (measure, rotate))
        .run();
}

fn env_f32(name: &str, fallback: f32) -> f32 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(fallback)
}

fn env_usize(name: &str, fallback: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(fallback)
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StyleMaterial>>,
    style: Res<ArtStyle>,
) {
    let outline_enabled = std::env::var("SPIKE_OUTLINE_PASS").is_ok_and(|value| value == "1");
    let mut camera = commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 6.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
        // MSAA off: el contorno lee el prepass con textureLoad y necesita
        // texturas de 1 sample. Se mantiene igual en todas las variantes A/B
        // para que la comparaciÃ³n sea justa (ver docs/s1-bis.md).
        Msaa::Off,
    ));
    // El contorno geomÃ©trico necesita prepass; se activa solo cuando se mide.
    if outline_enabled {
        camera.insert((
            bevy::core_pipeline::prepass::DepthPrepass,
            bevy::core_pipeline::prepass::NormalPrepass,
            OutlineSettings::enabled(),
        ));
    }
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.5, 0.0)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(40.0, 40.0))),
        MeshMaterial3d(materials.add(style_material(
            StandardMaterial {
                base_color: Color::srgb(0.15, 0.35, 0.2),
                ..default()
            },
            &style.params,
        ))),
    ));

    // Permite comparar capturas con el estilo activado/desactivado desde el entorno.
    let mut params = style.params.clone();
    params.painterly_strength = env_f32("SPIKE_PAINTERLY", params.painterly_strength);
    params.outline_width = env_f32("SPIKE_OUTLINE", params.outline_width);
    params.ink_threshold = env_f32("SPIKE_INK_THRESHOLD", params.ink_threshold);
    params.ink_jitter = env_f32("SPIKE_INK_JITTER", params.ink_jitter);
    params.fbm_octaves = env_f32("SPIKE_OCTAVES", params.fbm_octaves as f32) as u8;
    params.ink_strength = env_f32("SPIKE_INK_STRENGTH", params.ink_strength);
    let material = materials.add(style_material(
        StandardMaterial {
            base_color: Color::srgb(0.55, 0.22, 0.78),
            perceptual_roughness: 0.6,
            ..default()
        },
        &params,
    ));

    let objects = env_usize("SPIKE_OBJECTS", OBJECTS);
    for i in 0..objects {
        let x = (i % 10) as f32 * 2.2 - 10.0;
        let z = (i / 10) as f32 * 2.2 - 6.0;
        let seed = i as f32 * 1.37;
        let mesh = if i % 2 == 0 {
            meshes.add(Sphere::new(0.7))
        } else {
            meshes.add(Cuboid::new(1.2, 1.2, 1.2))
        };
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(x, 0.8, z),
            Rotator(seed),
        ));
    }

    commands.insert_resource(SpikeConfig {
        frames: 0,
        samples: Vec::with_capacity(MEASURED as usize),
        captured: false,
        frames_after_capture: 0,
    });
}

#[derive(Component)]
struct Rotator(f32);

fn rotate(mut query: Query<(&mut Transform, &Rotator)>) {
    // Un paso fijo por frame: la captura es reproducible entre ejecuciones.
    for (mut transform, rotator) in &mut query {
        transform.rotate_y(0.01 * (0.5 + rotator.0 % 1.0));
    }
}

fn measure(mut commands: Commands, time: Res<Time>, mut config: ResMut<SpikeConfig>) {
    config.frames += 1;
    if config.frames <= WARMUP {
        return;
    }

    let ms = time.delta_secs() * 1000.0;
    if config.samples.len() < MEASURED as usize {
        config.samples.push(ms);
        return;
    }

    if !config.captured {
        config.captured = true;
        let file = std::env::var("SPIKE_PNG").unwrap_or_else(|_| "spike_style.png".into());
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(file));
        return;
    }

    // Espera a que la captura se escriba en disco antes de salir.
    config.frames_after_capture += 1;
    if config.frames_after_capture < 30 {
        return;
    }

    let mut sorted = config.samples.clone();
    sorted.sort_by(f32::total_cmp);
    let percentile = |q: f32| sorted[((sorted.len() - 1) as f32 * q) as usize];
    let objects = env_usize("SPIKE_OBJECTS", OBJECTS);
    let report = format!(
        "style_spike: objects={objects} frames={} p50={:.2}ms p95={:.2}ms p99={:.2}ms max={:.2}ms\n",
        sorted.len(),
        percentile(0.50),
        percentile(0.95),
        percentile(0.99),
        sorted[sorted.len() - 1]
    );
    let capture_name =
        std::env::var("SPIKE_CAPTURE").unwrap_or_else(|_| "spike_results.txt".into());
    std::fs::write(&capture_name, &report).expect("write results");
    print!("{report}");
    use std::io::Write;
    std::io::stdout().flush().ok();
    // Spike: salida forzada; en el juego real se usa AppExit.
    std::process::exit(0);
}
