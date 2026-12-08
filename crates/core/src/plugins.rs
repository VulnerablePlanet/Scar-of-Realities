//! Instalación de plugins compartidos entre dominios.
//!
//! Un kit puede usarse desde varias dimensiones (combate en 1 y 9, plataformas
//! en 3 y 10, carreras en 4 y 8). Bevy panickea si el mismo plugin se añade dos
//! veces ("plugin was already added in application"), así que la instalación
//! pasa siempre por [`add_shared_plugin`].
//!
//! Distinción clave: los **recursos y mensajes** del kit se comparten y se
//! instalan una sola vez, pero los **sistemas** deben registrarse para CADA
//! dimensión (van filtrados por su estado). Si se dedujera todo por tipo de
//! plugin, la segunda dimensión que usa un kit se quedaría sin sistemas.

use bevy::prelude::*;

/// Plugin de kit que separa la parte compartida de la parte por dimensión.
pub trait SharedKitPlugin: Plugin {
    /// Añade los sistemas atados a la dimensión de este plugin.
    ///
    /// Se llama **siempre**, aunque el plugin ya esté instalado: dos
    /// dimensiones que comparten kit necesitan cada una sus sistemas.
    fn register_systems(&self, app: &mut App);
}

/// Instala `plugin`: registra sus sistemas y añade el plugin (una vez).
///
/// Devuelve `&mut App` para poder encadenar como `app.add_plugins(..)`.
pub fn add_shared_plugin<P: SharedKitPlugin>(app: &mut App, plugin: P) -> &mut App {
    // Los sistemas primero: van por dimensión y no se deduplican.
    plugin.register_systems(app);
    if app.is_plugin_added::<P>() {
        app
    } else {
        app.add_plugins(plugin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default, PartialEq, Debug)]
    struct Counter(u32);

    #[derive(Resource, Default, PartialEq, Debug)]
    struct Registrations(Vec<u8>);

    struct SharedPlugin(u8);

    impl Plugin for SharedPlugin {
        fn build(&self, app: &mut App) {
            // Parte compartida: solo debe ejecutarse una vez.
            if !app.world().contains_resource::<Counter>() {
                app.init_resource::<Counter>();
            }
        }
    }

    impl SharedKitPlugin for SharedPlugin {
        fn register_systems(&self, app: &mut App) {
            // Parte por dimensión: una entrada por registro.
            let id = self.0;
            app.add_systems(Update, move || {
                let _ = id;
            });
            app.world_mut().resource_mut::<Registrations>().0.push(id);
        }
    }

    #[test]
    fn shared_plugin_registers_systems_per_dimension_once() {
        let mut app = App::new();
        app.init_resource::<Registrations>();
        add_shared_plugin(&mut app, SharedPlugin(1));
        // El segundo registro no panickea (el directo sí lo haría)...
        add_shared_plugin(&mut app, SharedPlugin(2));
        assert!(app.is_plugin_added::<SharedPlugin>());
        // ...y ambos estados registraron sus sistemas.
        assert_eq!(
            app.world().resource::<Registrations>().0,
            vec![1, 2],
            "cada dimensión necesita sus sistemas"
        );
        assert_eq!(app.world().resource::<Counter>(), &Counter::default());
    }
}
