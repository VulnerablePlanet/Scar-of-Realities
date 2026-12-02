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

/// Catálogo ordenado de archivos RON de niveles de la Dimensión 07.
pub const LEVEL_FILES: [&str; 4] = [
    "level_01.ron",
    "level_02.ron",
    "level_03.ron",
    "level_04.ron",
];

/// Cantidad total de niveles disponibles en el catálogo de la Dimensión 07.
pub const LEVEL_COUNT: usize = LEVEL_FILES.len();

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

/// Construye las rutas candidatas en disco para un archivo de nivel `file_name`.
///
/// Incluye primero la ruta relativa `assets/dims/dim_07/<file_name>` y, en
/// compilaciones con aserciones de depuración, la ruta equivalente relativa a
/// `CARGO_MANIFEST_DIR`.
pub fn candidate_paths_for_level(file_name: &str) -> Vec<PathBuf> {
    let mut candidates = vec![
        Path::new("assets")
            .join("dims")
            .join("dim_07")
            .join(file_name),
    ];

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
                .join(file_name),
        );
    }

    candidates
}

/// Intenta cargar un nivel desde `candidates` y recurre al respaldo embebido.
///
/// Recorre `candidates` en orden; si una ruta existe, intenta leerla y validarla
/// con [`load_level_from_path`]. Ante fallos emite `tracing::warn!` con ruta y
/// error, y si ninguno carga devuelve el nivel embebido [`DEFAULT_LEVEL_NAME`] y
/// [`DEFAULT_LEVEL_ASCII`].
pub fn load_level_with_fallback(
    candidates: &[PathBuf],
) -> Result<(Dim07LevelRon, Grid), GridError> {
    for path in candidates {
        if !path.exists() {
            continue;
        }
        match load_level_from_path(path) {
            Ok(loaded) => return Ok(loaded),
            Err(err) => {
                tracing::warn!(
                    ruta = %path.display(),
                    error = %err,
                    "Fallo al cargar el nivel RON de Dimensión 07; se intentará el siguiente candidato o el respaldo embebido"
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

/// Carga el nivel correspondiente a `index` (normalizado módulo [`LEVEL_COUNT`]).
pub fn load_level_by_index(index: usize) -> Result<(Dim07LevelRon, Grid), GridError> {
    let file_name = LEVEL_FILES[index % LEVEL_COUNT];
    let candidates = candidate_paths_for_level(file_name);
    load_level_with_fallback(&candidates)
}

/// Carga el nivel por defecto desde disco o recurre al respaldo embebido.
///
/// Delega en [`load_level_by_index(0)`].
pub fn load_default_level() -> Result<(Dim07LevelRon, Grid), GridError> {
    load_level_by_index(0)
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

    #[test]
    fn all_shipped_ron_levels_parse_and_are_solvable() {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let expected_counts = [(2usize, 2usize), (1, 1), (2, 2), (3, 3)];

        for (file_name, (expected_crates, expected_goals)) in
            LEVEL_FILES.iter().zip(expected_counts)
        {
            let asset_path = Path::new(manifest_dir)
                .join("..")
                .join("..")
                .join("..")
                .join("assets")
                .join("dims")
                .join("dim_07")
                .join(file_name);

            let (level, grid) = load_level_from_path(&asset_path)
                .unwrap_or_else(|err| panic!("no se pudo cargar {file_name}: {err}"));

            assert!(
                !level.name.trim().is_empty(),
                "{file_name} debe tener un nombre no vacío"
            );
            assert_eq!(
                grid.crate_count(),
                expected_crates,
                "{file_name} debe tener {expected_crates} cajas"
            );
            assert_eq!(
                grid.goal_count(),
                expected_goals,
                "{file_name} debe tener {expected_goals} metas"
            );
            assert!(!grid.is_solved(), "{file_name} no debe iniciar resuelto");
            assert!(
                grid.is_solvable(crate::SOLVABILITY_MAX_STATES),
                "{file_name} debe ser resoluble"
            );

            if *file_name == "level_04.ron" {
                let mut good_order = grid.clone();
                assert_eq!(good_order.player, (4, 5));
                assert!(good_order.try_move(-1, 0));
                assert_eq!(good_order.player, (3, 5));
                assert!(good_order.try_move(0, -1));
                assert_eq!(good_order.player, (3, 4));
                assert!(good_order.try_move(1, 0));
                assert_eq!(good_order.player, (4, 4));
                assert!(good_order.is_crate(5, 4));
                assert!(
                    good_order.is_solvable(crate::SOLVABILITY_MAX_STATES),
                    "empujar la caja (4,4)->(5,4) en level_04 debe mantener el nivel resoluble"
                );

                let mut bad_order = grid;
                assert_eq!(bad_order.player, (4, 5));
                assert!(bad_order.try_move(1, 0));
                assert_eq!(bad_order.player, (5, 5));
                assert!(bad_order.try_move(0, -1));
                assert_eq!(bad_order.player, (5, 4));
                assert!(bad_order.try_move(-1, 0));
                assert_eq!(bad_order.player, (4, 4));
                assert!(bad_order.is_crate(3, 4));
                assert!(
                    !bad_order.is_solvable(crate::SOLVABILITY_MAX_STATES),
                    "empujar la caja (4,4)->(3,4) en level_04 debe provocar un bloqueo irresoluble"
                );
            }
        }
    }

    #[test]
    fn corrupt_ron_file_falls_back_to_embedded_default_without_panicking() {
        let temp_dir = std::env::temp_dir();
        let pid = std::process::id();
        let corrupt_path = temp_dir.join(format!("dim07_corrupt_{pid}.ron"));
        let invalid_map_path = temp_dir.join(format!("dim07_invalid_map_{pid}.ron"));

        std::fs::write(&corrupt_path, "(name: \"Roto\", map: ###")
            .expect("debe escribir archivo RON corrupto temporal");
        std::fs::write(
            &invalid_map_path,
            "(\n    name: \"Sin jugador\",\n    map: \"#####\\n#.G.#\\n#####\\n\",\n)\n",
        )
        .expect("debe escribir archivo RON con mapa inválido temporal");

        let result = load_level_with_fallback(&[corrupt_path.clone(), invalid_map_path.clone()]);

        let _ = std::fs::remove_file(&corrupt_path);
        let _ = std::fs::remove_file(&invalid_map_path);

        let (fallback, grid) = result.expect("el respaldo embebido no debe fallar");
        assert_eq!(fallback.name, DEFAULT_LEVEL_NAME);
        assert!(grid.is_solvable(crate::SOLVABILITY_MAX_STATES));
    }
}
