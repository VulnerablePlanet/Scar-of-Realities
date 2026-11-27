//! Captura determinista de la escena de estilo para el test visual (ADR 0008).
//!
//! Se ejecuta como proceso (no como sistema del test) porque el bucle de eventos
//! de winit debe correr en el hilo principal.
//!
//! Uso: `cargo run -p scar_app --bin visual_capture`
//! Salida: `target/visual/style_scene_actual.png`

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, WindowResolution};
use scar_art_style::{ArtStyle, StyleMaterial, style_material};

/// ResoluciÃƒÂ³n fija de la prueba (pequeÃƒÂ±a para que la referencia pese poco).
const WIDTH: u32 = 640;
const HEIGHT: u32 = 360;
/// Frames de calentamiento antes de capturar (compilaciÃƒÂ³n de pipelines, streaming).
const WARMUP_FRAMES: u32 = 300;
/// Frames que se espera tras pedir la captura para que se escriba en disco.
/// La espera es fija (no "si el archivo existe") porque un archivo de una
/// ejecuciÃƒÂ³n anterior harÃƒÂ­a salir antes de que la captura estuviera lista.
const POST_CAPTURE_FRAMES: u32 = 30;
/// Ruta de la imagen actual (artefacto, no versionada).
/// Raíz del workspace: el binario corre con el directorio del paquete, no el
/// del workspace, así que las rutas de artefactos se anclan aquí.
pub fn workspace_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Ruta absoluta de la imagen actual (artefacto, no versionada).
pub fn actual_path() -> std::path::PathBuf {
    workspace_root().join("target/visual/style_scene_actual.png")
}

#[derive(Resource, Default)]
struct FrameCounter {
    frames: u32,
    captured: bool,
    frames_after_capture: u32,
}

fn main() {
    // Un resto de una ejecuciÃƒÂ³n anterior falsearÃƒÂ­a la espera.
    std::fs::remove_file(actual_path()).ok();

    App::new()
        .add_plugins(
            DefaultPlugins
                // Misma raÃƒÂ­z de assets que el juego (ver `plugins::workspace_asset_path`).
                .set(AssetPlugin {
                    file_path: format!("{}/../../assets", env!("CARGO_MANIFEST_DIR")),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "visual_capture".into(),
                        resolution: WindowResolution::new(WIDTH, HEIGHT),
                        present_mode: PresentMode::AutoNoVsync,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(scar_art_style::ArtStylePlugin)
        .init_resource::<FrameCounter>()
        .add_systems(Startup, setup_scene)
        .add_systems(Update, drive_capture)
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StyleMaterial>>,
    style: Res<ArtStyle>,
) {
    // CÃƒÂ¡mara fija: cualquier cambio aquÃƒÂ­ invalida la referencia.
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Transform::from_xyz(0.0, 5.0, 14.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.6, 0.5, 0.0)),
    ));
    // Suelo.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(30.0, 30.0))),
        MeshMaterial3d(materials.add(style_material(
            StandardMaterial {
                base_color: Color::srgb(0.2, 0.35, 0.25),
                ..default()
            },
            &style.params,
        ))),
    ));
    // Objetos en posiciones fijas (sin tiempo ni aleatoriedad).
    let colors = [
        Color::srgb(0.55, 0.22, 0.78),
        Color::srgb(0.9, 0.35, 0.2),
        Color::srgb(0.2, 0.6, 0.9),
    ];
    for i in 0..3 {
        let mut params = style.params.clone();
        params.seed = i as f32 * 1.37;
        let mesh = if i % 2 == 0 {
            meshes.add(Sphere::new(0.9))
        } else {
            meshes.add(Cuboid::new(1.4, 1.4, 1.4))
        };
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(materials.add(style_material(
                StandardMaterial {
                    base_color: colors[i as usize],
                    perceptual_roughness: 0.6,
                    ..default()
                },
                &params,
            ))),
            Transform::from_xyz((i as f32 - 1.0) * 3.0, 1.0, 3.0),
        ));
    }
}

fn drive_capture(
    mut commands: Commands,
    mut counter: ResMut<FrameCounter>,
    mut exit: MessageWriter<AppExit>,
) {
    counter.frames += 1;
    if counter.frames < WARMUP_FRAMES {
        return;
    }
    if !counter.captured {
        counter.captured = true;
        std::fs::create_dir_all(actual_path().parent().expect("carpeta")).ok();
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(actual_path()));
        return;
    }
    counter.frames_after_capture += 1;
    if counter.frames_after_capture >= POST_CAPTURE_FRAMES {
        exit.write(AppExit::Success);
    }
}
