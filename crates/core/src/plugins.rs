//! Instalación de plugins compartidos entre dominios.
//!
//! Un kit puede usarse desde varias dimensiones (combate en 1 y 9, puzle en 2
//! y 7, carreras en 4 y 8). Bevy panickea si el mismo plugin se añade dos veces
//! ("plugin was already added in application"), así que la instalación pasa
//! siempre por [`add_shared_plugin`].

use bevy::prelude::*;

/// Añade `plugin` solo si su tipo no está ya instalado.
///
/// Devuelve `&mut App` para poder encadenar como `app.add_plugins(..)`.
///
/// La comprobación es por tipo: el estado de la primera dimensión que lo instala
/// queda como configuración del kit. Los kits son sin estado por dimensión, así
/// que eso es correcto; si un kit necesitara configuración por dimensión, debe
/// usar un resource propio en lugar del plugin.
pub fn add_shared_plugin<P: Plugin>(app: &mut App, plugin: P) -> &mut App {
    if app.is_plugin_added::<P>() {
        return app;
    }
    app.add_plugins(plugin)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SharedPlugin;

    impl Plugin for SharedPlugin {
        fn build(&self, app: &mut App) {
            app.init_resource::<Counter>();
        }
    }

    #[derive(Resource, Default, PartialEq, Debug)]
    struct Counter(u32);

    #[test]
    fn shared_plugin_is_added_once() {
        let mut app = App::new();
        add_shared_plugin(&mut app, SharedPlugin);
        // El segundo registro no panickea (el directo sí lo haría).
        add_shared_plugin(&mut app, SharedPlugin);
        assert!(app.is_plugin_added::<SharedPlugin>());
        assert_eq!(app.world().resource::<Counter>(), &Counter::default());
    }
}
