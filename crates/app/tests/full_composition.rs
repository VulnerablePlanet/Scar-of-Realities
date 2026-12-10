//! TST-01 de la auditoría: smoke test de la composición COMPLETA que se envía
//! a producción.
//!
//! Antes de este test ninguna prueba instanciaba todo el grupo de plugins del
//! juego: `menu_boot_flow` componía Core+Save+Ui+Boot (sin Hub, sin
//! dimensiones, sin audio, sin estilo) y `hub_cycle`/`soak` componían
//! Hub+dim_01 sin Save. Aquí se componen TODOS los plugins del juego en modo
//! headless (sin ventana ni GPU: se omiten `DefaultPlugins` y
//! `ScreenOutlinePlugin`, que necesitan render) y se verifica el arranque
//! real: Boot -> Menu -> "Jugar" -> Hub con sus 10 planetas -> entrada a una
//! dimensión por el contrato (`add_dimension` + `DimensionLifecycle`).

use std::path::PathBuf;
use std::time::Duration;

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use scar_app::boot::BootPlugin;
use scar_app::bridge::AudioBridgePlugin;
use scar_app::dimensions::DimensionsPlugin;
use scar_core::CorePlugin;
use scar_core::states::{AppState, CurrentDimension, InGameState};
use scar_hub::{HubShip, Planet};
use scar_save::SaveSettings;

fn temp_save_dir(suffix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "scar_full_composition_test_{}_{}_{}",
        std::process::id(),
        suffix,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ))
}

/// Todos los plugins del juego salvo `DefaultPlugins` (ventana/GPU) y
/// `ScreenOutlinePlugin` (render). Mismo orden que `ScarPlugins` ("el orden
/// importa: Core primero").
fn headless_scar_app(save_dir: PathBuf) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f32(1.0 / 60.0),
        ))
        .insert_resource(SaveSettings {
            directory: save_dir,
            ..Default::default()
        })
        // En la app real lo aporta el InputSystem de Bevy; headless hace falta
        // inicializarlo para que `KeyboardActionPlugin` lea teclas.
        .init_resource::<ButtonInput<KeyCode>>()
        // Assets que en la app real aporta el render/plugin de assets.
        .add_plugins(AssetPlugin::default())
        // El Hub carga una escena GLB: el tipo de asset WorldAsset debe existir
        // (en la app real viene en DefaultPlugins).
        .add_plugins(bevy::world_serialization::WorldSerializationPlugin)
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .init_asset::<scar_art_style::StyleMaterial>()
        .add_plugins(CorePlugin)
        .add_plugins(scar_art_style::ArtStylePlugin)
        .add_plugins(scar_ui::UiPlugin)
        .add_plugins(scar_audio::AudioPlugin)
        .add_plugins(scar_save::SavePlugin)
        .add_plugins(AudioBridgePlugin)
        .add_plugins(scar_hub::HubPlugin)
        .add_plugins(DimensionsPlugin)
        .add_plugins(BootPlugin);
    app
}

/// Pulsa Enter (acción `Interact`) durante un frame. Con `KeyboardActionPlugin`
/// compuesto hay que pasar por `ButtonInput<KeyCode>`: el plugin recalcula
/// `PlayerActions` desde el hardware en cada `PreUpdate`.
fn tap_interact(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::Enter);
    app.update();
}

#[test]
fn full_composition_boots_menu_then_hub_and_dimension() {
    let dir = temp_save_dir("boot");
    let mut app = headless_scar_app(dir.clone());
    app.update(); // Startup: Boot -> Menu
    app.update();

    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Menu,
        "la composición completa debe arrancar hasta Menu sin pánico"
    );
    let options = app
        .world_mut()
        .query_filtered::<Entity, With<scar_ui::menus::MainMenuOption>>()
        .iter(app.world())
        .count();
    assert!(
        options >= 3,
        "el menú principal muestra sus opciones: {options}"
    );

    // "Jugar" (índice 0, sin save previo) -> InGame(Hub).
    tap_interact(&mut app);
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::InGame
    );
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Hub
    );
    let planets = app
        .world_mut()
        .query_filtered::<Entity, With<Planet>>()
        .iter(app.world())
        .count();
    assert_eq!(planets, 10, "el Hub debe tener sus 10 planetas");

    // Entrada a dim_01 por el flujo real: acercar la nave al planeta y confirmar.
    let planet_position = {
        let mut query = app.world_mut().query::<(&Transform, &Planet)>();
        query
            .iter(app.world())
            .find(|(_, planet)| planet.dimension == CurrentDimension::Dim01)
            .map(|(transform, _)| transform.translation)
            .expect("el planeta de Dim01 existe")
    };
    let ship = app
        .world_mut()
        .query_filtered::<Entity, With<HubShip>>()
        .single(app.world_mut())
        .expect("la nave del Hub existe");
    app.world_mut()
        .entity_mut(ship)
        .insert(Transform::from_translation(
            planet_position + Vec3::new(0.0, 0.0, 4.0),
        ));
    app.update(); // hub_update_dock_target detecta el planeta
    tap_interact(&mut app);

    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Dimension,
        "la dimensión debe ser alcanzable desde la composición completa"
    );
    assert_eq!(
        *app.world().resource::<State<CurrentDimension>>().get(),
        CurrentDimension::Dim01
    );
    assert!(
        app.world()
            .get_resource::<scar_dim_01::Dim01Assets>()
            .is_some(),
        "el contrato de dimensión cargó sus assets (DimensionLifecycle::Load)"
    );

    std::fs::remove_dir_all(dir).ok();
}
