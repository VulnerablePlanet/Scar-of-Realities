//! Kit reutilizable de escenario modular.
//!
//! Un kit no conoce dimensiones concretas: expone datos y sistemas que cada
//! dimensión compone. Depende solo de `scar_core` (+ `ron`/`serde` para datos).
//!
//! Idea: un escenario se describe como un [`SceneryModule`] (lista de piezas con
//! posición local, escala y tinte) y se coloca N veces con [`place_module`]. Las
//! piezas son datos puros: se pueden generar proceduralmente, escribir en RON o
//! sustituir por modelos de Blender sin cambiar la lógica de colocación.
//!
//! Todo es determinista: la misma semilla y el mismo módulo dan el mismo nivel.

use bevy::prelude::*;
use scar_core::states::CurrentDimension;
use serde::{Deserialize, Serialize};

/// Tipo de pieza: decide la forma y el material.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PieceKind {
    #[default]
    Floor,
    Wall,
    Prop,
    Decoration,
}

impl PieceKind {
    /// Color base del prototipo (el arte final lo sustituye).
    pub fn color(self) -> Color {
        match self {
            PieceKind::Floor => Color::srgb(0.18, 0.20, 0.25),
            PieceKind::Wall => Color::srgb(0.32, 0.35, 0.42),
            PieceKind::Prop => Color::srgb(0.72, 0.52, 0.28),
            PieceKind::Decoration => Color::srgb(0.55, 0.30, 0.75),
        }
    }
}

/// Una pieza dentro de un módulo, en coordenadas locales.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PieceDef {
    #[serde(default)]
    pub kind: PieceKind,
    /// Centro de la pieza respecto al origen del módulo.
    pub offset: [f32; 3],
    /// Dimensiones completas de la pieza.
    pub size: [f32; 3],
}

impl PieceDef {
    pub fn new(kind: PieceKind, offset: [f32; 3], size: [f32; 3]) -> Self {
        Self { kind, offset, size }
    }
}

/// Conjunto de piezas que forman una unidad colocable (una sala, un tramo...).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneryModule {
    pub name: String,
    /// Tamaño de la rejilla al que se alinean las piezas.
    #[serde(default = "default_cell")]
    pub cell: f32,
    pub pieces: Vec<PieceDef>,
}

fn default_cell() -> f32 {
    2.0
}

/// Error al cargar un módulo de escenario.
#[derive(Debug, thiserror::Error)]
pub enum SceneryError {
    #[error("no se pudo interpretar el RON del escenario: {0}")]
    Ron(#[from] ron::error::SpannedError),
    #[error("el módulo de escenario no tiene piezas")]
    Empty,
    #[error("el módulo tiene una pieza con tamaño no positivo")]
    InvalidSize,
}

impl SceneryModule {
    /// Valida el módulo antes de usarlo.
    pub fn validate(&self) -> Result<(), SceneryError> {
        if self.pieces.is_empty() {
            return Err(SceneryError::Empty);
        }
        if self
            .pieces
            .iter()
            .any(|piece| piece.size.iter().any(|extent| *extent <= 0.0))
        {
            return Err(SceneryError::InvalidSize);
        }
        Ok(())
    }

    /// Carga desde RON.
    pub fn from_ron(text: &str) -> Result<Self, SceneryError> {
        let module: SceneryModule = ron::from_str(text)?;
        module.validate()?;
        Ok(module)
    }

    /// Carga desde RON y, si falla, usa el módulo de respaldo (sin panic).
    pub fn from_ron_or(text: &str, fallback: Self) -> Self {
        Self::from_ron(text).unwrap_or(fallback)
    }
}

/// Pieza ya colocada en el mundo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedPiece {
    pub kind: PieceKind,
    /// Centro en coordenadas de mundo.
    pub translation: Vec3,
    pub size: Vec3,
    /// Rotación aplicada (solo Y).
    pub rotation: Quat,
}

/// Alinea una posición a la rejilla (evita huecos de coma flotante).
pub fn snap(position: Vec3, cell: f32) -> Vec3 {
    if cell <= 0.0 {
        return position;
    }
    Vec3::new(
        (position.x / cell).round() * cell,
        position.y,
        (position.z / cell).round() * cell,
    )
}

/// Coloca un módulo en `origin` con rotación en Y.
///
/// Solo se alinea el **origen** a la rejilla: alinear cada pieza por separado
/// deformaría el módulo (un muro a 3.0 saltaría a 4.0 mientras el suelo no).
pub fn place_module(module: &SceneryModule, origin: Vec3, rotation_y: f32) -> Vec<PlacedPiece> {
    let rotation = Quat::from_rotation_y(rotation_y);
    let origin = snap(origin, module.cell);
    module
        .pieces
        .iter()
        .map(|piece| {
            let local = Vec3::from_array(piece.offset);
            let rotated = rotation * local;
            PlacedPiece {
                kind: piece.kind,
                translation: origin + rotated,
                size: Vec3::from_array(piece.size),
                rotation,
            }
        })
        .collect()
}

/// Módulo de ejemplo: una sala de 3x3 celdas con muros en el borde y una columna.
pub fn room_module() -> SceneryModule {
    let cell = 2.0;
    let mut pieces = vec![PieceDef::new(
        PieceKind::Floor,
        [0.0, -0.1, 0.0],
        [cell * 3.0, 0.2, cell * 3.0],
    )];
    // Muros del borde (norte y sur).
    for index in -1..=1 {
        pieces.push(PieceDef::new(
            PieceKind::Wall,
            [index as f32 * cell, 1.0, -cell * 1.5],
            [cell, 2.0, 0.2],
        ));
        pieces.push(PieceDef::new(
            PieceKind::Wall,
            [index as f32 * cell, 1.0, cell * 1.5],
            [cell, 2.0, 0.2],
        ));
    }
    // Columna central.
    pieces.push(PieceDef::new(
        PieceKind::Decoration,
        [0.0, 1.0, 0.0],
        [0.3, 2.0, 0.3],
    ));
    SceneryModule {
        name: "sala".to_string(),
        cell,
        pieces,
    }
}

/// Plugin del kit, atado al estado de una dimensión.
pub struct SceneryKitPlugin {
    pub state: CurrentDimension,
}

impl SceneryKitPlugin {
    pub fn for_dimension(state: CurrentDimension) -> Self {
        Self { state }
    }
}

impl Plugin for SceneryKitPlugin {
    fn build(&self, app: &mut App) {
        let _state = self.state;
        app.init_resource::<SceneryMaterials>();
    }
}
impl scar_core::plugins::SharedKitPlugin for SceneryKitPlugin {
    fn register_systems(&self, _app: &mut App) {
        // Sus sistemas no dependen de una dimensión concreta: basta una vez.
    }
}

/// Materiales compartidos por tipo de pieza.
#[derive(Resource, Debug, Default)]
pub struct SceneryMaterials {
    pub handles: std::collections::HashMap<PieceKind, Handle<StandardMaterial>>,
}

impl SceneryMaterials {
    /// Crea (una vez) el material de un tipo de pieza.
    pub fn get_or_create(
        &mut self,
        kind: PieceKind,
        materials: &mut Assets<StandardMaterial>,
        painterly: Option<Handle<Image>>,
    ) -> Handle<StandardMaterial> {
        if let Some(handle) = self.handles.get(&kind) {
            return handle.clone();
        }
        let handle = materials.add(StandardMaterial {
            base_color: kind.color(),
            base_color_texture: painterly,
            perceptual_roughness: 0.85,
            ..default()
        });
        self.handles.insert(kind, handle.clone());
        handle
    }
}

/// Crea las entidades de un módulo ya colocado.
///
/// `mesh` es un cubo unitario: la escala de cada pieza la dan sus dimensiones.
/// Devuelve las entidades creadas para poder medirlas o liberarlas.
pub fn spawn_module(
    commands: &mut Commands,
    placed: &[PlacedPiece],
    mesh: &Handle<Mesh>,
    materials: &mut SceneryMaterials,
    material_assets: &mut Assets<StandardMaterial>,
    painterly: Option<Handle<Image>>,
) -> Vec<Entity> {
    placed
        .iter()
        .map(|piece| {
            let material = materials.get_or_create(piece.kind, material_assets, painterly.clone());
            commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform {
                        translation: piece.translation,
                        rotation: piece.rotation,
                        scale: piece.size,
                    },
                ))
                .id()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_aligns_to_cell() {
        assert_eq!(
            snap(Vec3::new(1.1, 0.0, -1.1), 2.0),
            Vec3::new(2.0, 0.0, -2.0)
        );
        // 0.9 está más cerca de 0 que de 2.
        assert_eq!(snap(Vec3::new(0.9, 0.0, 0.9), 2.0), Vec3::ZERO);
        // Celda inválida no rompe nada.
        let p = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(snap(p, 0.0), p);
    }

    #[test]
    fn place_module_applies_rotation_and_is_deterministic() {
        let module = room_module();
        let a = place_module(&module, Vec3::ZERO, 0.0);
        let b = place_module(&module, Vec3::ZERO, 0.0);
        assert_eq!(a, b, "determinista");
        assert_eq!(a.len(), module.pieces.len());

        // Primer muro: offset local (-2, 1, -3).
        let wall_original = module
            .pieces
            .iter()
            .position(|piece| piece.kind == PieceKind::Wall)
            .expect("hay muros");
        assert_eq!(a[wall_original].translation, Vec3::new(-2.0, 1.0, -3.0));

        // A 90 grados: (x, z) -> (z, -x) => (-3, 2). Comparación aproximada por
        // el error de coma flotante de la rotación.
        let rotated = place_module(&module, Vec3::ZERO, std::f32::consts::FRAC_PI_2);
        assert!(
            (rotated[wall_original].translation.x - -3.0).abs() < 1.0e-4,
            "{:?}",
            rotated[wall_original].translation
        );
        assert!((rotated[wall_original].translation.z - 2.0).abs() < 1.0e-4);
    }

    #[test]
    fn place_module_keeps_origin_height() {
        let module = room_module();
        let placed = place_module(&module, Vec3::new(0.0, 10.0, 0.0), 0.0);
        // El suelo está 0.1 por debajo del origen.
        let floor = placed
            .iter()
            .find(|piece| piece.kind == PieceKind::Floor)
            .expect("hay suelo");
        assert!((floor.translation.y - 9.9).abs() < 1.0e-5);
    }

    #[test]
    fn ron_roundtrip_and_validation() {
        let module = room_module();
        let text = ron::ser::to_string_pretty(&module, ron::ser::PrettyConfig::default())
            .expect("serializa");
        let parsed = SceneryModule::from_ron(&text).expect("parsea");
        assert_eq!(parsed, module);
    }

    #[test]
    fn invalid_ron_uses_fallback_without_panicking() {
        let fallback = room_module();
        let result = SceneryModule::from_ron_or("esto no es ron", fallback.clone());
        assert_eq!(result, fallback);

        // Un módulo sin piezas se rechaza.
        let empty = SceneryModule {
            name: "vacío".to_string(),
            cell: 2.0,
            pieces: Vec::new(),
        };
        let text = ron::ser::to_string(&empty).unwrap();
        assert!(matches!(
            SceneryModule::from_ron(&text),
            Err(SceneryError::Empty)
        ));

        // Tamaño no positivo también.
        let bad = SceneryModule {
            name: "malo".to_string(),
            cell: 2.0,
            pieces: vec![PieceDef::new(PieceKind::Wall, [0.0; 3], [0.0, 1.0, 1.0])],
        };
        let text = ron::ser::to_string(&bad).unwrap();
        assert!(matches!(
            SceneryModule::from_ron(&text),
            Err(SceneryError::InvalidSize)
        ));
    }

    #[test]
    fn materials_are_reused_per_kind() {
        let mut materials = Assets::<StandardMaterial>::default();
        let mut cache = SceneryMaterials::default();
        let a = cache.get_or_create(PieceKind::Wall, &mut materials, None);
        let b = cache.get_or_create(PieceKind::Wall, &mut materials, None);
        assert_eq!(a, b);
        let floor = cache.get_or_create(PieceKind::Floor, &mut materials, None);
        assert_ne!(a, floor);
        assert_eq!(materials.len(), 2, "un material por tipo");
    }

    #[derive(Resource)]
    struct TestMesh(Handle<Mesh>);

    fn spawn_test_scene(
        mut commands: Commands,
        mesh: Res<TestMesh>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut cache: ResMut<SceneryMaterials>,
    ) {
        let placed = place_module(&room_module(), Vec3::ZERO, 0.0);
        spawn_module(
            &mut commands,
            &placed,
            &mesh.0,
            &mut cache,
            &mut materials,
            None,
        );
    }

    #[test]
    fn spawn_module_creates_one_entity_per_piece() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(AssetPlugin::default())
            .init_resource::<SceneryMaterials>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>();
        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::default());
        app.insert_resource(TestMesh(mesh));
        app.add_systems(Update, spawn_test_scene);
        app.update();
        let count = app
            .world_mut()
            .query_filtered::<Entity, With<Mesh3d>>()
            .iter(app.world())
            .count();
        assert_eq!(count, room_module().pieces.len());
    }
}
