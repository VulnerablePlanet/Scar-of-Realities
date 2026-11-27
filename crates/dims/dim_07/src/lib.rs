//! Dimension 07: stub del contrato de dimension.
//!
//! Cada dimension real rellena este esqueleto. No depende del Hub ni de otras
//! dimensiones: solo de `scar_core` y, cuando haga falta, de kits.

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::states::{CurrentDimension, InGameState};

pub struct Dim07Plugin;

impl Dimension for Dim07Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim07;

    type Assets = Dim07Assets;

    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(CurrentDimension::Dim07),
            spawn_root.in_set(DimensionLifecycle::Load),
        )
        .add_systems(Update, tick.run_if(in_state(CurrentDimension::Dim07)));
    }
}

/// Handles fuertes de la dimension: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim07Assets {
    pub placeholder: Option<Handle<Image>>,
}

fn spawn_root(mut commands: Commands) {
    commands.spawn((
        Name::new(concat!("dim_", stringify!(Dim07Plugin))),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
}

fn tick() {}

/// Punto de entrada para la app y para las pruebas de la dimension aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim07Plugin>(app);
    Dim07Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::states::AppState;

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        register(&mut app);
        app
    }

    #[test]
    fn entering_and_leaving_dimension_cleans_up() {
        let mut app = headless_app();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Dimension);
        app.update();
        assert!(app.world().get_resource::<Dim07Assets>().is_some());

        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim07Assets>().is_none());
        let roots = app
            .world_mut()
            .query_filtered::<Entity, With<DespawnOnExit<InGameState>>>()
            .iter(app.world())
            .count();
        assert_eq!(roots, 0, "la raiz de la dimension debe despawnearse");
    }
}
