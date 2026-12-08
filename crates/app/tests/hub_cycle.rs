//! Test de integraciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n del bucle central (Fase 1) sin ventana ni GPU.
//!
//! Hub -> entrar a la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n -> completar -> volver al Hub con el Eco aplicado.
//! Comprueba ademÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡s que no queden entidades de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n al volver.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use scar_core::input::KeyboardActionPlugin;
use scar_core::messages::{DimensionCompleted, DimensionFailed, EchoUnlocked, PlayerModifiers};
use scar_core::states::{AppState, CurrentDimension, InGameState};
use scar_hub::{HubPlugin, HubShip, Planet};
use scar_kit_combat::Meteor;

/// App mÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢nima con los estados, el Hub y la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n 1.
fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .add_plugins(KeyboardActionPlugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .init_resource::<Time>()
        .init_resource::<PlayerModifiers>()
        .add_message::<DimensionCompleted>()
        .add_message::<scar_core::messages::NewGameRequested>()
        .add_message::<scar_core::messages::GameCompleted>()
        .add_message::<DimensionFailed>()
        .add_message::<scar_audio::SfxRequest>()
        .add_message::<scar_core::messages::DockPrompt>()
        .add_message::<EchoUnlocked>()
        .init_state::<AppState>()
        .add_sub_state::<InGameState>()
        .add_sub_state::<CurrentDimension>()
        .add_plugins(AssetPlugin::default())
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>();
    scar_dim_01::register(&mut app);
    app.add_plugins(HubPlugin);
    app
}

fn goto(app: &mut App, state: AppState) {
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(state);
    app.update();
}

/// Coloca la nave junto al planeta de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n indicada.
fn park_ship_at_planet(app: &mut App, dimension: CurrentDimension) {
    let planet_position = {
        let mut query = app.world_mut().query::<(&Transform, &Planet)>();
        query
            .iter(app.world())
            .find(|(_, planet)| planet.dimension == dimension)
            .map(|(transform, _)| transform.translation)
            .expect("el planeta existe")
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
    app.update();
}

/// Pulsa Enter durante un frame (acciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n Interact).
fn press_interact(app: &mut App) {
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
fn hub_cycle_enter_complete_return_with_echo() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);

    // Estamos en el Hub: existen la nave y los 10 planetas.
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Hub
    );
    let planets = app
        .world_mut()
        .query_filtered::<Entity, With<Planet>>()
        .iter(app.world())
        .count();
    assert_eq!(planets, 10);

    // Acercarse al planeta de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n 1 y pulsar Enter.
    park_ship_at_planet(&mut app, CurrentDimension::Dim01);
    press_interact(&mut app);

    // Estamos dentro de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n.
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Dimension
    );
    assert_eq!(
        *app.world().resource::<State<CurrentDimension>>().get(),
        CurrentDimension::Dim01
    );

    // La dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n se completa (en juego lo emite su sistema de victoria).
    app.world_mut().write_message(DimensionCompleted {
        dimension: CurrentDimension::Dim01,
        success: true,
    });
    app.update();
    app.update();

    // De vuelta al Hub y con el Eco de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n 1 aplicado.
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Hub
    );
    assert!(
        app.world().resource::<PlayerModifiers>().dash,
        "el Eco Dash debe estar activo tras completar dim 1"
    );
}

#[test]
fn leaving_dimension_leaves_no_dimension_entities() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    park_ship_at_planet(&mut app, CurrentDimension::Dim01);
    press_interact(&mut app);
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Dimension
    );

    app.world_mut().write_message(DimensionCompleted {
        dimension: CurrentDimension::Dim01,
        success: true,
    });
    app.update();
    app.update();

    let meteors = app
        .world_mut()
        .query_filtered::<Entity, With<Meteor>>()
        .iter(app.world())
        .count();
    assert_eq!(
        meteors, 0,
        "no deben quedar meteoros al salir de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n"
    );
}

#[test]
fn vertical_slice_dim04_completes_unlocks_echo_and_persists_save() {
    use scar_art_style::{ArtStyle, ArtisticIntensity, StyleMaterial, StyleQuality};
    use scar_core::noise::MultiverseNoise;
    use scar_core::states::DimensionId;
    use scar_dim_04::{PlayerRacer, TrackSegment};
    use scar_save::{CurrentSave, SavePlugin, SaveSettings, read_save};

    let dir = std::env::temp_dir().join(format!(
        "scar_vertical_slice_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .add_plugins(KeyboardActionPlugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .init_resource::<Time>()
        .init_resource::<PlayerModifiers>()
        .init_resource::<MultiverseNoise>()
        .init_resource::<ArtStyle>()
        .init_resource::<StyleQuality>()
        .init_resource::<ArtisticIntensity>()
        .insert_resource(SaveSettings {
            directory: dir.clone(),
            ..Default::default()
        })
        .add_message::<DimensionCompleted>()
        .add_message::<scar_core::messages::NewGameRequested>()
        .add_message::<scar_core::messages::GameCompleted>()
        .add_message::<scar_audio::SfxRequest>()
        .add_message::<scar_core::messages::DockPrompt>()
        .add_message::<EchoUnlocked>()
        .init_state::<AppState>()
        .add_sub_state::<InGameState>()
        .add_sub_state::<CurrentDimension>()
        .add_plugins(AssetPlugin::default())
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<StyleMaterial>()
        .add_plugins(SavePlugin);
    scar_dim_04::register(&mut app);
    app.add_plugins(HubPlugin);

    goto(&mut app, AppState::InGame);

    // ProgresiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n por anillos: dim 4 pertenece al anillo 1, cerrado al empezar.
    // Acercarse a un planeta bloqueado no debe ofrecer entrada.
    park_ship_at_planet(&mut app, CurrentDimension::Dim04);
    press_interact(&mut app);
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Hub,
        "el anillo 1 estÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡ bloqueado sin progreso"
    );

    // Completar dos dimensiones del anillo 0 abre el anillo 1.
    // (Sin transiciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n de estado: `spawn_hub` re-sembrarÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢a el progreso desde el save.)
    {
        let mut progress = app
            .world_mut()
            .resource_mut::<scar_hub::CompletedDimensions>();
        progress.mark(CurrentDimension::Dim01);
        progress.mark(CurrentDimension::Dim02);
    }

    park_ship_at_planet(&mut app, CurrentDimension::Dim04);
    press_interact(&mut app);

    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Dimension
    );
    assert_eq!(
        *app.world().resource::<State<CurrentDimension>>().get(),
        CurrentDimension::Dim04
    );

    app.world_mut().write_message(DimensionCompleted {
        dimension: CurrentDimension::Dim04,
        success: true,
    });
    app.update();
    app.update();
    app.update();

    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Hub
    );
    assert!(
        app.world().resource::<PlayerModifiers>().slow_time,
        "el Eco SlowTime debe quedar activo tras completar dim 4"
    );

    let racers = app
        .world_mut()
        .query_filtered::<Entity, Or<(With<PlayerRacer>, With<TrackSegment>)>>()
        .iter(app.world())
        .count();
    assert_eq!(
        racers, 0,
        "no deben quedar entidades de dim_04 al volver al Hub"
    );

    let save_in_memory = app
        .world()
        .resource::<CurrentSave>()
        .data
        .as_ref()
        .expect("el save en memoria debe estar inicializado");
    assert!(
        save_in_memory
            .dimension(DimensionId::Dim04)
            .is_some_and(|p| p.completed && p.times_completed == 1)
    );

    let saved_disk = read_save(app.world().resource::<SaveSettings>())
        .expect("lectura de save sin error")
        .expect("el archivo slot_0.ron debe haberse escrito");
    assert!(saved_disk.dimension(DimensionId::Dim04).unwrap().completed);

    std::fs::remove_dir_all(dir).ok();
}
