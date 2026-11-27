//! Spike S3: ¿Skein inserta componentes definidos en los extras del glTF?
//!
//! Carga `assets/models/skein_probe.gltf`, cuyo nodo raíz lleva
//! `extras.skein = [{ "skein_spike::PlayerShip": { "speed": 4.5 } }]`, y
//! comprueba que la entidad resultante tiene el componente `PlayerShip`
//! con el valor serializado en el archivo.
//!
//! Este spike valida el mecanismo (extras -> componente por reflexión) sin
//! Blender. El tramo Blender -> glTF se valida en el spike con Blender abierto.

use bevy::gltf::GltfPlugin;
use bevy::mesh::MeshPlugin;
use bevy::prelude::*;
use bevy::scene::ScenePlugin;
use bevy::world_serialization::WorldSerializationPlugin;
use bevy_skein::SkeinPlugin;

#[derive(Component, Reflect, Debug, PartialEq)]
#[reflect(Component)]
struct PlayerShip {
    speed: f32,
}

#[derive(Resource)]
struct Probe {
    seen_frames: u32,
}

fn main() {
    // Los assets viven en la raíz del workspace; el ejecutable corre desde target/.
    let workspace_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    // SAFETY: se ejecuta antes de crear hilos y el proceso no comparte entorno.
    unsafe {
        std::env::set_var("BEVY_ASSET_ROOT", workspace_root);
    }
    App::new()
        .add_plugins(MinimalPlugins)
        .add_plugins(AssetPlugin::default())
        // Skein necesita GltfExtensionHandlers (lo registra GltfPlugin), el
        // ScenePlugin para el spawn de escenas y la serialización de mundo
        // para el tipo WorldAsset. Este orden es obligatorio.
        .add_plugins(MeshPlugin)
        .add_plugins(GltfPlugin::default())
        .add_plugins(ScenePlugin)
        .add_plugins(WorldSerializationPlugin)
        .add_plugins(SkeinPlugin { handle_brp: false })
        .register_type::<PlayerShip>()
        .insert_resource(Probe { seen_frames: 0 })
        .add_systems(Startup, load_scene)
        .add_systems(Update, check_component)
        .run();
}

/// Modelo a probar: por defecto el glTF mínimo; `SKEIN_MODEL` permite usar el
/// exportado desde Blender (`models/ship_from_blender.glb`).
fn model_path() -> String {
    std::env::var("SKEIN_MODEL").unwrap_or_else(|_| "models/skein_probe.gltf".into())
}

fn load_scene(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(WorldAssetRoot(
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(model_path())),
    ));
}

fn check_component(
    mut probe: ResMut<Probe>,
    ships: Query<&PlayerShip>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Ok(ship) = ships.single() {
        let expected = std::env::var("SKEIN_EXPECTED")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(4.5);
        let report = format!(
            "skein_spike: componente insertado speed={} esperado={expected} ok={}\n",
            ship.speed,
            (ship.speed - expected).abs() < 1e-6
        );
        std::fs::write("skein_results.txt", &report).expect("write results");
        print!("{report}");
        exit.write(AppExit::Success);
        return;
    }
    probe.seen_frames += 1;
    if probe.seen_frames > 10_000 {
        let report = "skein_spike: FAIL, el componente no aparecio\n";
        std::fs::write("skein_results.txt", report).expect("write results");
        print!("{report}");
        exit.write(AppExit::error());
    }
}
