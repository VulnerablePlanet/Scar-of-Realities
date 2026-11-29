//! Carga y validación de niveles RON para la Dimensión 07.
//!
//! Define el esquema serializable de un nivel de puzle deslizante y ofrece
//! una carga resiliente con respaldo embebido cuando el archivo no existe o
//! resulta inválido.

use std::path::{Path, PathBuf};

use scar_kit_puzzle::{Grid, GridError};

/// Nombre del nivel por defecto de la Dimensión 07.
pub const DEFAULT_LEVEL_NAME: &str = "Santuario de Prismas";

/// Mapa ASCII del nivel por defecto de la Dimensión 07.
pub const DEFAULT_LEVEL_ASCII: &str = "#######\n#..G..#\n#.C.C.#\n#..S..#\n#..G..#\n#######\n";

/// Ruta relativa estándar del primer nivel en el directorio de recursos.
const DEFAULT_LEVEL_REL_PATH: &str = "assets/dims/dim_07/level_01.ron";

/// Representación RON de un nivel de la Dimensión 07.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Dim07LevelRon {
    /// Nombre visible del nivel.
    pub name: String,
    /// Mapa ASCII de la rejilla (`#` muro, `.` suelo, `G` meta, `C` caja, `S` jugador).
    pub map: String,
}

/// Errores posibles al leer, deserializar o validar un nivel de la Dimensión 07.
#[derive(Debug, thiserror::Error)]
pub enum LevelLoadError {
    /// Error de entrada/salida al leer el archivo desde disco.
    #[error("no se pudo leer el archivo de nivel: {0}")]
    Io(#[from] std::io::Error),
    /// Error de sintaxis o estructura al deserializar el documento RON.
    #[error("no se pudo interpretar el RON del nivel: {0}")]
    Ron(#[from] ron::error::SpannedError),
    /// Error de validación al construir la rejilla del puzle.
    #[error("el mapa del nivel no es válido: {0}")]
    Grid(#[from] GridError),
}

/// Interpreta una cadena RON y construye la rejilla validada asociada.
pub fn parse_level_ron(ron_str: &str) -> Result<(Dim07LevelRon, Grid), LevelLoadError> {
    let level: Dim07LevelRon = ron::from_str(ron_str)?;
    let grid = Grid::from_ascii(&level.map)?;
    Ok((level, grid))
}

/// Lee un archivo RON desde `path` y construye la rejilla validada asociada.
pub fn load_level_from_path(path: &Path) -> Result<(Dim07LevelRon, Grid), LevelLoadError> {
    let contents = std::fs::read_to_string(path)?;
    parse_level_ron(&contents)
}

/// Carga el nivel por defecto desde disco o recurre al respaldo embebido.
///
/// Intenta primero la ruta relativa `assets/dims/dim_07/level_01.ron` y, en
/// compilaciones con aserciones de depuración, la ruta equivalente relativa a
/// `CARGO_MANIFEST_DIR`. Si un archivo existente falla al leerse o validarse,
/// registra una advertencia con `tracing::warn!` y devuelve el nivel embebido.
pub fn load_default_level() -> Result<(Dim07LevelRon, Grid), GridError> {
    let mut candidates = vec![PathBuf::from(DEFAULT_LEVEL_REL_PATH)];

    if cfg!(debug_assertions)
        && let Some(manifest_dir) = option_env!("CARGO_MANIFEST_DIR")
    {
        candidates.push(
            Path::new(manifest_dir)
                .join("..")
                .join("..")
                .join("..")
                .join("assets")
                .join("dims")
                .join("dim_07")
                .join("level_01.ron"),
        );
    }

    for path in candidates {
        if !path.exists() {
            continue;
        }
        match load_level_from_path(&path) {
            Ok(loaded) => return Ok(loaded),
            Err(err) => {
                tracing::warn!(
                    ruta = %path.display(),
                    error = %err,
                    "Fallo al cargar el nivel RON de Dimensión 07; se usará el nivel por defecto embebido"
                );
            }
        }
    }

    let fallback_level = Dim07LevelRon {
        name: DEFAULT_LEVEL_NAME.to_string(),
        map: DEFAULT_LEVEL_ASCII.to_string(),
    };
    let grid = Grid::from_ascii(DEFAULT_LEVEL_ASCII)?;
    Ok((fallback_level, grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ascii_level_is_valid_and_solvable() {
        let grid = Grid::from_ascii(DEFAULT_LEVEL_ASCII)
            .expect("el mapa ASCII por defecto debe ser válido");
        assert_eq!(grid.width, 7);
        assert_eq!(grid.height, 6);
        assert_eq!(grid.crate_count(), 2);
        assert_eq!(grid.goal_count(), 2);
        assert!(!grid.is_solved());
        assert!(
            grid.is_solvable(50_000),
            "el nivel por defecto debe ser resoluble"
        );
    }

    #[test]
    fn parses_valid_ron_level() {
        let ron_src = "(\n\
            name: \"Santuario de Prismas\",\n\
            map: \"#######\\n#..G..#\\n#.C.C.#\\n#..S..#\\n#..G..#\\n#######\\n\",\n\
        )";

        let (level, grid) = parse_level_ron(ron_src).expect("el RON válido debe parsearse");
        assert_eq!(level.name, DEFAULT_LEVEL_NAME);
        assert_eq!(level.map, DEFAULT_LEVEL_ASCII);
        assert_eq!(grid.player, (3, 3));
        assert!(grid.is_solvable(50_000));
    }

    #[test]
    fn rejects_invalid_ron_or_map_without_panicking() {
        let bad_ron = "(name: \"Incompleto\", map: ";
        assert!(matches!(
            parse_level_ron(bad_ron),
            Err(LevelLoadError::Ron(_))
        ));

        let no_player = "(\n\
            name: \"Sin jugador\",\n\
            map: \"#####\\n#.G.#\\n#####\\n\",\n\
        )";
        assert!(matches!(
            parse_level_ron(no_player),
            Err(LevelLoadError::Grid(GridError::NoPlayer))
        ));

        let unknown_char = "(\n\
            name: \"Carácter inválido\",\n\
            map: \"#####\\n#SXG#\\n#####\\n\",\n\
        )";
        assert!(matches!(
            parse_level_ron(unknown_char),
            Err(LevelLoadError::Grid(GridError::UnknownChar('X')))
        ));

        let missing = Path::new("ruta/que/no/existe/dim07_level_inexistente.ron");
        assert!(matches!(
            load_level_from_path(missing),
            Err(LevelLoadError::Io(_))
        ));

        let (fallback, grid) =
            load_default_level().expect("la carga por defecto debe devolver un respaldo válido");
        assert_eq!(fallback.name, DEFAULT_LEVEL_NAME);
        assert!(grid.is_solvable(50_000));
    }

    #[test]
    fn loads_shipped_ron_asset_from_workspace() {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let asset_path = Path::new(manifest_dir)
            .join("..")
            .join("..")
            .join("..")
            .join("assets")
            .join("dims")
            .join("dim_07")
            .join("level_01.ron");

        let (level, grid) = load_level_from_path(&asset_path)
            .expect("debe cargar el asset RON incluido en el workspace");
        assert_eq!(level.name, DEFAULT_LEVEL_NAME);
        assert_eq!(level.map, DEFAULT_LEVEL_ASCII);
        assert_eq!(grid.crate_count(), 2);
        assert_eq!(grid.goal_count(), 2);
        assert!(grid.is_solvable(50_000));
    }
}
