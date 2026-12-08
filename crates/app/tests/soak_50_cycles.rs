//! Soak test de 50 ciclos Hub -> dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n -> Hub (criterio de salida de Fase 1).
//!
//! Detecta fugas comparando, tras cada ciclo, entidades vivas y assets cargados
//! con la lÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢nea base del ciclo 1. Un crecimiento sostenido falla el test.
//!
//! Nota: `World::entities().len()` incluye slots liberados, asÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ que las entidades
//! se cuentan con queries filtradas por marcador, nunca con `len()`.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use scar_core::input::KeyboardActionPlugin;
use scar_core::messages::{DimensionCompleted, DimensionFailed, EchoUnlocked, PlayerModifiers};
use scar_core::states::{AppState, CurrentDimension, InGameState};
use scar_hub::{HubPlugin, HubShip, Planet};
use scar_kit_combat::{Bullet, Meteor, Player};

/// Ciclos del soak (criterio de Fase 1).
const CYCLES: usize = 50;
/// Tolerancia por recurso de assets entre ciclo 1 y ciclo 50.
const ASSET_TOLERANCE: usize = 4;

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

fn complete_dimension(app: &mut App) {
    app.world_mut().write_message(DimensionCompleted {
        dimension: CurrentDimension::Dim01,
        success: true,
    });
    app.update();
    app.update();
}

/// Cuenta entidades vivas por marcador (no slots de `Entities`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Counts {
    hub_ships: usize,
    planets: usize,
    players: usize,
    meteors: usize,
    bullets: usize,
    meshes: usize,
    materials: usize,
}

fn counts(app: &mut App) -> Counts {
    let hub_ships = app
        .world_mut()
        .query_filtered::<Entity, With<HubShip>>()
        .iter(app.world())
        .count();
    let planets = app
        .world_mut()
        .query_filtered::<Entity, With<Planet>>()
        .iter(app.world())
        .count();
    let players = app
        .world_mut()
        .query_filtered::<Entity, With<Player>>()
        .iter(app.world())
        .count();
    let meteors = app
        .world_mut()
        .query_filtered::<Entity, With<Meteor>>()
        .iter(app.world())
        .count();
    let bullets = app
        .world_mut()
        .query_filtered::<Entity, With<Bullet>>()
        .iter(app.world())
        .count();
    let meshes = app.world().resource::<Assets<Mesh>>().len();
    let materials = app.world().resource::<Assets<StandardMaterial>>().len();
    Counts {
        hub_ships,
        planets,
        players,
        meteors,
        bullets,
        meshes,
        materials,
    }
}

#[test]
fn fifty_cycles_without_leaks() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);

    // Ciclo de calentamiento: la primera entrada/salida puede inicializar
    // estructuras perezosas de Bevy. La lÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢nea base se toma despuÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â©s.
    park_ship_at_planet(&mut app, CurrentDimension::Dim01);
    press_interact(&mut app);
    complete_dimension(&mut app);
    let baseline = counts(&mut app);

    let mut samples = Vec::with_capacity(CYCLES);
    for cycle in 1..=CYCLES {
        park_ship_at_planet(&mut app, CurrentDimension::Dim01);
        press_interact(&mut app);
        assert_eq!(
            *app.world().resource::<State<InGameState>>().get(),
            InGameState::Dimension,
            "ciclo {cycle}: debe entrar a la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n"
        );
        // Unos frames jugando para que spawnen meteoros y se disparen proyectiles.
        for _ in 0..10 {
            app.update();
        }
        complete_dimension(&mut app);
        assert_eq!(
            *app.world().resource::<State<InGameState>>().get(),
            InGameState::Hub,
            "ciclo {cycle}: debe volver al Hub"
        );
        let current = counts(&mut app);
        samples.push(current.clone());
        assert_eq!(
            current.hub_ships, baseline.hub_ships,
            "ciclo {cycle}: la nave del Hub debe ser ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Âºnica"
        );
        assert_eq!(
            current.planets, baseline.planets,
            "ciclo {cycle}: los planetas del Hub no deben duplicarse"
        );
        assert_eq!(
            current.players, baseline.players,
            "ciclo {cycle}: el jugador de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n no debe quedar vivo"
        );
        assert_eq!(
            current.meteors, 0,
            "ciclo {cycle}: no deben quedar meteoros"
        );
        assert_eq!(
            current.bullets, 0,
            "ciclo {cycle}: no deben quedar proyectiles"
        );
    }

    // Los assets no deben crecer de forma sostenida con los ciclos.
    let first = &samples[0];
    let last = &samples[CYCLES - 1];
    assert!(
        last.meshes <= first.meshes + ASSET_TOLERANCE,
        "fuga de meshes: ciclo 1={} ciclo {CYCLES}={}",
        first.meshes,
        last.meshes
    );
    assert!(
        last.materials <= first.materials + ASSET_TOLERANCE,
        "fuga de materiales: ciclo 1={} ciclo {CYCLES}={}",
        first.materials,
        last.materials
    );
    println!(
        "{CYCLES} ciclos OK | meshes {} -> {} | materials {} -> {}",
        first.meshes, last.meshes, first.materials, last.materials
    );
}
