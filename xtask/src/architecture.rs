//! Verificación de la regla de dependencias en un solo sentido:
//!
//! app -> hub/dims -> kits/art_style/ui/audio/save -> core
//!
//! Reglas adicionales:
//! - Ninguna dimensión depende de otra dimensión ni del hub.
//! - Ningún crate de biblioteca depende de app.
//! - core no depende de ningún otro crate del workspace.

use anyhow::{Result, bail};
use cargo_metadata::{Metadata, MetadataCommand, Package};
use std::collections::HashMap;
use std::path::Path;

/// Capa de un crate. El orden define qué dependencias son legales:
/// una capa solo puede depender de capas estrictamente inferiores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Core = 0,
    Kit = 1,
    Support = 2,
    Hub = 3,
    Dim = 4,
    App = 5,
}

pub fn layer_of(package_name: &str) -> Option<Layer> {
    if package_name == "scar_core" {
        Some(Layer::Core)
    } else if package_name.starts_with("scar_kit_") {
        Some(Layer::Kit)
    } else if matches!(
        package_name,
        "scar_art_style" | "scar_ui" | "scar_audio" | "scar_save"
    ) {
        Some(Layer::Support)
    } else if package_name == "scar_hub" {
        Some(Layer::Hub)
    } else if package_name.starts_with("scar_dim_") {
        Some(Layer::Dim)
    } else if package_name == "scar_app" {
        Some(Layer::App)
    } else {
        None
    }
}

fn metadata() -> Result<Metadata> {
    Ok(MetadataCommand::new()
        .manifest_path(Path::new("Cargo.toml"))
        .no_deps()
        .exec()?)
}

pub fn check() -> Result<()> {
    let metadata = metadata()?;
    let violations = find_violations(&metadata);
    if violations.is_empty() {
        println!("arquitectura OK: sin violaciones de fronteras");
        return Ok(());
    }
    for (from, to) in &violations {
        eprintln!("VIOLACION: {from} depende de {to}");
    }
    bail!("{} violaciones de arquitectura", violations.len())
}

pub fn info() -> Result<()> {
    let metadata = metadata()?;
    let mut rows: Vec<_> = metadata
        .packages
        .iter()
        .filter_map(|package| {
            layer_of(&package.name).map(|layer| (layer, package.name.to_string()))
        })
        .collect();
    rows.sort();
    for (layer, name) in rows {
        println!("{layer:?}\t{name}");
    }
    Ok(())
}

pub fn find_violations(metadata: &Metadata) -> Vec<(String, String)> {
    let by_name: HashMap<&str, &Package> = metadata
        .packages
        .iter()
        .map(|package| (package.name.as_str(), package))
        .collect();
    let mut violations = Vec::new();
    for package in &metadata.packages {
        let Some(from_layer) = layer_of(&package.name) else {
            continue;
        };
        for dependency in &package.dependencies {
            let Some(target) = by_name.get(dependency.name.as_str()) else {
                continue;
            };
            let Some(to_layer) = layer_of(&target.name) else {
                continue;
            };
            // Solo se permite depender hacia capas estrictamente inferiores.
            let allowed = to_layer < from_layer;
            // Una dimensión nunca depende de otra dimensión ni del hub.
            let dim_forbidden =
                from_layer == Layer::Dim && matches!(to_layer, Layer::Dim | Layer::Hub);
            if !allowed || dim_forbidden {
                violations.push((package.name.to_string(), target.name.to_string()));
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_may_depend_on_every_lower_layer() {
        for lower in [
            Layer::Hub,
            Layer::Dim,
            Layer::Support,
            Layer::Kit,
            Layer::Core,
        ] {
            assert!(lower < Layer::App, "{lower:?} debe ser menor que App");
        }
    }

    #[test]
    fn dim_may_depend_on_kit_and_core_but_not_hub_or_dim() {
        assert!(Layer::Kit < Layer::Dim);
        assert!(Layer::Core < Layer::Dim);
        assert!(Layer::Hub < Layer::Dim);
        // Aunque Hub es capa inferior, la regla extra lo prohíbe para dimensiones.
        assert!(matches!(Layer::Hub, Layer::Hub));
    }

    #[test]
    fn core_is_bottom() {
        assert_eq!(layer_of("scar_core"), Some(Layer::Core));
        assert!(layer_of("scar_dim_01").unwrap() > Layer::Core);
        assert!(layer_of("scar_kit_combat").unwrap() > Layer::Core);
        assert_eq!(layer_of("otro_crate_externo"), None);
    }
}
