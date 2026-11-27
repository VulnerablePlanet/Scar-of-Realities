//! Contrato de dimensión.
//!
//! Cada `dim_XX` implementa [`Dimension`] y se registra con [`add_dimension`].
//! El contrato garantiza, sin que la dimensión pueda olvidarlo:
//! - su resource de assets (`Assets`) existe al entrar y se suelta al salir,
//! - las entidades se marcan con `DespawnOnExit(InGameState::Dimension)`.
//!
//! Los sistemas de cada dimensión se filtran por su estado con
//! `run_if(in_state(D::ID))`.

use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::prelude::*;

use crate::states::{CurrentDimension, InGameState};

/// Conjunto ordenado para la limpieza al salir de una dimensión.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DimensionCleanup;

/// Fases del ciclo de vida de una dimensión dentro de `OnEnter`.
///
/// Los sistemas que cargan assets deben ir en [`DimensionLifecycle::Load`]:
/// el contrato reinicializa el resource de assets en [`DimensionLifecycle::Setup`],
/// que corre antes.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DimensionLifecycle {
    Setup,
    Load,
}

/// Implementado por el plugin de cada dimensión.
pub trait Dimension {
    /// Dimensión que controla este plugin.
    const ID: CurrentDimension;

    /// Resource con los handles fuertes de la dimensión. Debe implementar
    /// `Default` y contener todos los `Handle` que la dimensión retiene.
    type Assets: Resource + Default;

    /// Registra sistemas. Los recursos de assets los gestiona el contrato.
    fn build(&self, app: &mut App);
}

/// Registra una dimensión con las garantías del contrato.
///
/// `D::ID` es un `const`, así que se usa el tipo como parámetro genérico.
pub fn add_dimension<D: Dimension + 'static>(app: &mut App) {
    app.init_resource::<D::Assets>()
        // Orden dentro de la entrada: primero el resource, después la carga.
        .configure_sets(
            OnEnter(D::ID),
            DimensionLifecycle::Setup.before(DimensionLifecycle::Load),
        )
        .configure_sets(OnExit(D::ID), DimensionCleanup)
        // Reinicializa en cada entrada: una transición a la misma variante
        // dispara OnExit + OnEnter (verificado en Bevy 0.20.1) y no debe dejar
        // la dimensión sin su resource de assets.
        .add_systems(
            OnEnter(D::ID),
            ensure_assets::<D>.in_set(DimensionLifecycle::Setup),
        )
        // OnExit(variante): cambio de dimensión dentro de InGameState::Dimension.
        .add_systems(OnExit(D::ID), release_assets::<D>.in_set(DimensionCleanup))
        // OnExit(estado padre): verificado que OnExit del SubState NO corre al
        // salir del padre; sin esto los handles quedarían retenidos.
        .add_systems(OnExit(InGameState::Dimension), release_assets::<D>);
}

fn ensure_assets<D: Dimension>(mut commands: Commands) {
    commands.init_resource::<D::Assets>();
}

/// Al salir, el resource de assets se elimina: ningún handle queda retenido.
fn release_assets<D: Dimension>(mut commands: Commands) {
    commands.remove_resource::<D::Assets>();
}

/// Marcador de la raíz de una dimensión.
#[derive(Component, Debug, Default)]
pub struct DimensionRoot;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::states::AppState;
    use bevy::asset::Handle;
    use bevy::mesh::Mesh;
    use bevy::state::app::StatesPlugin;

    struct DummyPlugin;

    #[derive(Resource, Default)]
    struct DummyAssets {
        handle: Option<Handle<Mesh>>,
    }

    impl Dimension for DummyPlugin {
        const ID: CurrentDimension = CurrentDimension::Dim01;

        type Assets = DummyAssets;

        fn build(&self, app: &mut App) {
            app.add_systems(
                OnEnter(Self::ID),
                load_dummy_assets.in_set(DimensionLifecycle::Load),
            );
        }
    }

    fn load_dummy_assets(mut assets: ResMut<DummyAssets>) {
        assets.handle = Some(Handle::default());
    }

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        add_dimension::<DummyPlugin>(&mut app);
        DummyPlugin.build(&mut app);
        app
    }

    fn enter_dim01(app: &mut App) {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Dimension);
        app.update();
    }

    #[test]
    fn entering_dimension_loads_assets() {
        let mut app = headless_app();
        enter_dim01(&mut app);
        assert!(app.world().get_resource::<DummyAssets>().is_some());
        assert!(app.world().resource::<DummyAssets>().handle.is_some());
    }

    #[test]
    fn leaving_dimension_releases_assets() {
        let mut app = headless_app();
        enter_dim01(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        // El contrato elimina el resource de assets al salir del estado padre.
        assert!(app.world().get_resource::<DummyAssets>().is_none());
    }

    #[test]
    fn same_state_transition_keeps_assets() {
        let mut app = headless_app();
        enter_dim01(&mut app);
        // `set` con la misma variante dispara OnExit + OnEnter: el contrato
        // debe reinicializar el resource, no dejarlo eliminado.
        app.world_mut()
            .resource_mut::<NextState<CurrentDimension>>()
            .set(CurrentDimension::Dim01);
        app.update();
        assert!(app.world().get_resource::<DummyAssets>().is_some());
    }
}
