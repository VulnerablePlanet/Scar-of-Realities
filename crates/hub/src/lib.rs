//! Hub espacial: vuelo libre, planetas y entrada a dimensiones.
//!
//! El Hub es el único crate (además de `app`) que conoce todas las dimensiones:
//! las dimensiones nunca dependen del Hub.
//!
//! Flujo del bucle central (Fase 1):
//! Hub (vuelo libre) -> acercarse a un planeta -> Interact -> dimensión ->
//! `DimensionCompleted` -> vuelta al Hub con el Eco aplicado.
//!
//! Progresión por anillos (3-4-3): un anillo se abre al completar `RING_GATE`
//! dimensiones del anillo anterior. Ningún Eco es requisito para avanzar: los
//! Ecos amplifican, solo las dimensiones completadas desbloquean anillos.

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::{DimensionCompleted, DockPrompt, EchoId, PlayerModifiers};
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_combat::{Player, Velocity};

/// Radio de la nave en el Hub.
pub const HUB_SHIP_RADIUS: f32 = 1.0;
/// Distancia a la que se puede entrar a un planeta.
pub const DOCK_DISTANCE: f32 = 6.0;
/// Límite del espacio del Hub.
pub const HUB_LIMIT: f32 = 60.0;
/// Velocidad de la nave en el Hub.
pub const HUB_SPEED: f32 = 18.0;
/// Desplazamiento de la cámara respecto a la nave.
pub const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 14.0, 28.0);
/// Rigidez del seguimiento de cámara (más alto, más pegada).
pub const CAMERA_STIFFNESS: f32 = 6.0;
/// Altura del cristal del Eco en el Hub (sobre el suelo del kit de sala).
pub const CRYSTAL_HEIGHT: f32 = 3.2;
/// Velocidad de giro del cristal (radianes por segundo).
pub const CRYSTAL_SPIN: f32 = 0.8;
/// Altura del orbe que orbita el cristal.
pub const ORB_HEIGHT: f32 = 4.2;
/// Radio de la órbita del orbe.
pub const ORBIT_RADIUS: f32 = 1.8;
/// Velocidad angular del orbe (radianes por segundo).
pub const ORBIT_SPEED: f32 = 0.9;

/// Avance del seguimiento de cámara con amortiguación independiente del frame.
///
/// `1 - e^(-k·dt)` da el mismo resultado a cualquier FPS (dos pasos de medio
/// frame equivalen a uno entero), a diferencia de un `lerp` con factor fijo.
pub fn follow_camera(current: Vec3, target: Vec3, dt: f32, stiffness: f32) -> Vec3 {
    let factor = 1.0 - (-stiffness.max(0.0) * dt.max(0.0)).exp();
    current.lerp(target, factor.clamp(0.0, 1.0))
}
/// Dimensiones que hay que completar del anillo anterior para abrir el siguiente.
pub const RING_GATE: usize = 2;

/// Planeta del Hub que abre una dimensión.
#[derive(Component, Debug, Clone, Copy)]
pub struct Planet {
    pub dimension: CurrentDimension,
    pub radius: f32,
}

/// Entrada de cada dimensión: planeta + Eco que otorga + anillo (0, 1 o 2).
pub const PLANETS: [(CurrentDimension, EchoId, f32, u8); 10] = [
    (CurrentDimension::Dim01, EchoId::Dash, 2.5, 0),
    (CurrentDimension::Dim02, EchoId::Magnet, 2.5, 0),
    (CurrentDimension::Dim03, EchoId::Glide, 2.5, 0),
    (CurrentDimension::Dim04, EchoId::SlowTime, 3.0, 1),
    (CurrentDimension::Dim05, EchoId::Shield, 3.0, 1),
    (CurrentDimension::Dim06, EchoId::Magnet, 3.0, 1),
    (CurrentDimension::Dim07, EchoId::Glide, 3.5, 1),
    (CurrentDimension::Dim08, EchoId::Dash, 3.5, 2),
    (CurrentDimension::Dim09, EchoId::SlowTime, 4.0, 2),
    (CurrentDimension::Dim10, EchoId::Shield, 4.0, 2),
];

/// Dimensiones completadas en esta sesión (se persiste vía save).
///
/// Se siembra desde `CurrentSave` al entrar al Hub, así que reiniciar el juego
/// conserva los anillos ya abiertos. Al cargar otra partida (`SaveLoaded::Ok`)
/// el Hub la resincroniza con reset + restore (COR-05 de la auditoría).
#[derive(Resource, Debug, Default)]
pub struct CompletedDimensions {
    pub completed: std::collections::BTreeSet<CurrentDimension>,
    /// COR-04: `GameCompleted` sólo se emite en la transición de "no todo
    /// completo" a "todo completo"; repetir una dimensión no re-emite el final.
    ending_emitted: bool,
}

impl CompletedDimensions {
    pub fn mark(&mut self, dimension: CurrentDimension) {
        self.completed.insert(dimension);
    }

    /// ¿El final del juego ya se emitió en esta partida?
    pub fn ending_emitted(&self) -> bool {
        self.ending_emitted
    }

    /// Latcha la emisión del final (COR-04).
    pub fn mark_ending_emitted(&mut self) {
        self.ending_emitted = true;
    }

    /// Reconstruye el progreso desde un save.
    ///
    /// **Une**, no borra: el save puede estar desactualizado en el mismo frame
    /// en que se completa una dimensión y `clear()` perdía ese progreso recién
    /// ganado. Para empezar partida nueva se usa [`Self::reset`]; para cargar
    /// otra ranura, `reset` + `restore_from` (lo hace `resync_progress_on_save_loaded`).
    pub fn restore_from(&mut self, data: &scar_save::SaveData) {
        for progress in &data.dimensions {
            if !progress.completed {
                continue;
            }
            if let Some(dimension) = PLANETS
                .iter()
                .find(|(current, _, _, _)| current.id() == progress.dimension)
                .map(|(current, _, _, _)| *current)
            {
                self.completed.insert(dimension);
            }
        }
    }

    /// Vacía el progreso (partida nueva).
    pub fn reset(&mut self) {
        self.completed.clear();
        self.ending_emitted = false;
    }

    pub fn count_in_ring(&self, ring: u8) -> usize {
        PLANETS
            .iter()
            .filter(|(dimension, _, _, planet_ring)| {
                *planet_ring == ring && self.completed.contains(dimension)
            })
            .count()
    }

    /// ¿Está el anillo abierto? El anillo 0 siempre; el resto requiere `RING_GATE`
    /// dimensiones del anillo anterior.
    pub fn is_ring_unlocked(&self, ring: u8) -> bool {
        ring == 0 || self.count_in_ring(ring - 1) >= RING_GATE
    }

    /// Anillo más alto abierto (para la UI).
    pub fn unlocked_rings(&self) -> u8 {
        (0..3).filter(|ring| self.is_ring_unlocked(*ring)).count() as u8
    }

    /// Todas las dimensiones del juego completadas: el bucle se cierra.
    pub fn all_completed(&self) -> bool {
        PLANETS
            .iter()
            .all(|(dimension, _, _, _)| self.completed.contains(dimension))
    }
}

/// Planeta más cercano dentro del rango de entrada.
#[derive(Resource, Debug, Default)]
pub struct DockTarget {
    /// Dimensión a la que se puede entrar (`None` si no hay ninguna al alcance).
    pub dimension: Option<CurrentDimension>,
    /// Último aviso enviado a la UI: evita repetirlo cada frame.
    last_prompt: Option<(CurrentDimension, bool)>,
}

/// Marcador de la nave del Hub.
#[derive(Component, Debug, Default)]
pub struct HubShip;

/// Marcador de la cámara del Hub (sigue a la nave).
#[derive(Component, Debug, Default)]
pub struct HubCamera;

/// Cristal del Eco que flota en el centro del Hub.
#[derive(Component, Debug, Default)]
pub struct EcoCrystal;

/// Orbe que orbita el cristal del Eco.
#[derive(Component, Debug, Default)]
pub struct HubOrb {
    /// Ángulo actual de la órbita, en radianes.
    pub angle: f32,
}

pub struct HubPlugin;

impl Plugin for HubPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DockTarget>()
            .init_resource::<CompletedDimensions>()
            .add_systems(OnEnter(InGameState::Hub), spawn_hub)
            .add_systems(
                Update,
                // Sale de la dimensión al completarla: NO debe ir dentro de
                // `run_if(in_state(InGameState::Hub))` o nunca se ejecutaría.
                hub_on_dimension_completed.run_if(in_state(InGameState::Dimension)),
            )
            .add_systems(
                Update,
                (
                    hub_flight,
                    hub_clamp_position,
                    hub_camera_follow,
                    hub_spin_crystal,
                    hub_orbit_orb,
                    hub_update_dock_target,
                    hub_enter_dimension,
                )
                    .chain()
                    .run_if(in_state(InGameState::Hub))
                    // En pausa no se vuela ni se entra a una dimensión.
                    .run_if(scar_core::time::game_not_paused),
            )
            // Sin filtro de estado: el mensaje llega desde el menú.
            .add_systems(Update, handle_new_game_progress)
            // COR-05: al cargar otra partida, el progreso del Hub se
            // resincroniza (reset + restore) en vez de arrastrar el de la
            // sesión anterior.
            .add_systems(Update, resync_progress_on_save_loaded)
            .add_systems(OnExit(InGameState::Hub), despawn_hub);
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "sistema Bevy: cada parametro es un recurso distinto"
)]
fn spawn_hub(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut progress: ResMut<CompletedDimensions>,
    // Opcional: el Hub funciona sin el plugin de guardado (tests aislados).
    current: Option<Res<scar_save::CurrentSave>>,
    // Opcional: sin AssetServer (tests mínimos) no se carga el cristal.
    asset_server: Option<Res<AssetServer>>,
    // Opcional: `load` panickea si el tipo de asset no está inicializado, así que
    // solo se carga la escena cuando existe `Assets<WorldAsset>`.
    scene_assets: Option<Res<Assets<bevy::world_serialization::WorldAsset>>>,
) {
    // Arte: textura pictórica del proyecto como base (se tiñe con `base_color`).
    // Si no hay Assets<Image> (tests mínimos), se cae al color plano.
    let painterly = images
        .as_mut()
        .map(|images| images.add(scar_art_style::painterly_brush_texture(64, 3)));
    // Restaura el progreso persistido antes de decidir qué anillos están abiertos.
    if let Some(data) = current.as_ref().and_then(|current| current.data.as_ref()) {
        progress.restore_from(data);
    }
    // `DockTarget` se elimina al salir del Hub: se recrea en cada entrada.
    commands.init_resource::<DockTarget>();
    commands.insert_resource(HubState);
    commands.spawn((
        Name::new("hub_root"),
        Transform::default(),
        Visibility::default(),
        DespawnOnExit(InGameState::Hub),
    ));
    commands.spawn((
        Name::new("hub_camera"),
        HubCamera,
        Camera3d::default(),
        Transform::from_xyz(0.0, 14.0, 34.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(InGameState::Hub),
    ));
    commands.spawn((
        Name::new("hub_light"),
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0)),
        DespawnOnExit(InGameState::Hub),
    ));

    // Nave del Hub.
    commands.spawn((
        Name::new("hub_ship"),
        HubShip,
        Player,
        Velocity::default(),
        Mesh3d(meshes.add(Sphere::new(HUB_SHIP_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.9, 0.75, 0.2),
            emissive: LinearRgba::new(1.2, 0.9, 0.2, 1.0),
            base_color_texture: painterly.clone(),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 6.0),
        DespawnOnExit(InGameState::Hub),
    ));

    // Planetas en anillo, ordenados por anillos concéntricos.
    for (index, (dimension, _echo, radius, ring)) in PLANETS.iter().enumerate() {
        let in_ring = PLANETS
            .iter()
            .filter(|(_, _, _, other)| other == ring)
            .count();
        let position_in_ring = PLANETS[..index]
            .iter()
            .filter(|(_, _, _, other)| other == ring)
            .count();
        let angle = position_in_ring as f32 / in_ring as f32 * std::f32::consts::TAU;
        // Anillo 0 cerca, anillo 2 lejos: la distancia comunica la progresión.
        let distance = 18.0 + *ring as f32 * 10.0;
        let position = Vec3::new(
            angle.cos() * distance,
            (position_in_ring as f32 - (in_ring as f32 - 1.0) * 0.5) * 1.6,
            angle.sin() * distance,
        );
        let locked = !progress.is_ring_unlocked(*ring);
        let completed = progress.completed.contains(dimension);
        let (color, emissive) = planet_appearance(index, locked, completed);
        commands.spawn((
            Name::new(format!("planet_{:?}", dimension)),
            Planet {
                dimension: *dimension,
                radius: *radius,
            },
            Mesh3d(meshes.add(Sphere::new(*radius))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                emissive,
                perceptual_roughness: 0.8,
                base_color_texture: painterly.clone(),
                ..default()
            })),
            Transform::from_translation(position),
            DespawnOnExit(InGameState::Hub),
        ));
    }

    // Santuario central: base modular (Sculta), cristal encima y orbe orbitando.
    if let (Some(asset_server), Some(_)) = (asset_server.as_deref(), scene_assets.as_deref()) {
        let load_scene = |file: &str| {
            WorldAssetRoot(
                asset_server
                    .load(GltfAssetLabel::Scene(0).from_asset(format!("models/{file}.glb"))),
            )
        };
        commands.spawn((
            Name::new("hub_room_kit"),
            load_scene("room_kit"),
            Transform::default(),
            DespawnOnExit(InGameState::Hub),
        ));
        commands.spawn((
            Name::new("hub_eco_crystal"),
            EcoCrystal,
            load_scene("eco_crystal"),
            Transform::from_xyz(0.0, CRYSTAL_HEIGHT, 0.0),
            DespawnOnExit(InGameState::Hub),
        ));
        commands.spawn((
            Name::new("hub_orb"),
            HubOrb::default(),
            load_scene("pickup_orb"),
            Transform::from_xyz(ORBIT_RADIUS, ORB_HEIGHT, 0.0),
            DespawnOnExit(InGameState::Hub),
        ));
    }
}

/// Gira el cristal del Eco despacio para que se sienta vivo.
fn hub_spin_crystal(time: Res<Time>, mut crystals: Query<&mut Transform, With<EcoCrystal>>) {
    for mut transform in &mut crystals {
        transform.rotate_y(CRYSTAL_SPIN * time.delta_secs());
    }
}

/// Hace orbitar el orbe alrededor del cristal.
fn hub_orbit_orb(time: Res<Time>, mut orbs: Query<(&mut HubOrb, &mut Transform)>) {
    let delta = ORBIT_SPEED * time.delta_secs();
    for (mut orb, mut transform) in &mut orbs {
        orb.angle += delta;
        transform.translation = Vec3::new(
            orb.angle.cos() * ORBIT_RADIUS,
            ORB_HEIGHT,
            orb.angle.sin() * ORBIT_RADIUS,
        );
        transform.rotate_y(delta);
    }
}

/// Aspecto de un planeta: color base y emisión según su estado.
///
/// Tres estados legibles de un vistazo, sin texto:
/// - bloqueado: apagado (su anillo aún no está abierto),
/// - disponible: color vivo por índice,
/// - completado: halo brillante y estable.
pub fn planet_appearance(index: usize, locked: bool, completed: bool) -> (Color, LinearRgba) {
    if completed {
        // Halo: se ve que ya está hecho aunque esté lejos.
        return (
            Color::srgb(0.45, 0.95, 0.75),
            LinearRgba::new(0.5, 2.2, 1.6, 1.0),
        );
    }
    let base = Color::hsl((index as f32) * 36.0, 0.85, 0.55);
    if locked {
        // Un anillo cerrado se ve apagado: el jugador sabe que falta progreso.
        (
            base.mix(&Color::srgb(0.25, 0.25, 0.3), 0.75),
            LinearRgba::new(0.05, 0.05, 0.06, 1.0),
        )
    } else {
        (base, base.to_linear() * 0.35)
    }
}

/// Estado propio del Hub (se elimina al salir).
#[derive(Resource, Debug, Default)]
pub struct HubState;

/// Controla la nave con acciones, no con teclas.
fn hub_flight(
    actions: Res<PlayerActions>,
    // El eje vertical tiene acciones propias: reutilizar Interact/Boost hacía
    // que pulsar Enter para entrar a una dimensión también moviera la nave.
    mut query: Query<&mut Velocity, With<HubShip>>,
) {
    let forward = actions.axis(PlayerAction::MoveForward, PlayerAction::MoveBack);
    let right = actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft);
    let up = actions.axis(PlayerAction::TurnRight, PlayerAction::TurnLeft);
    for mut velocity in &mut query {
        velocity.0 = Vec3::new(right, up, -forward).clamp_length_max(1.0) * HUB_SPEED;
    }
}

/// Integra la posición de la nave dentro del Hub.
fn hub_clamp_position(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Velocity), With<HubShip>>,
) {
    for (mut transform, velocity) in &mut query {
        transform.translation = (transform.translation + velocity.0 * time.delta_secs())
            .clamp(-Vec3::splat(HUB_LIMIT), Vec3::splat(HUB_LIMIT));
        if velocity.0.length_squared() > 0.0001 {
            transform.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.0.normalize());
        }
    }
}

/// La cámara sigue a la nave: sin esto la nave puede salir de pantalla volando.
fn hub_camera_follow(
    time: Res<Time>,
    ship: Query<&Transform, (With<HubShip>, Without<HubCamera>)>,
    mut camera: Query<&mut Transform, With<HubCamera>>,
) {
    let (Ok(ship), Ok(mut camera)) = (ship.single(), camera.single_mut()) else {
        return;
    };
    let desired = ship.translation + CAMERA_OFFSET;
    camera.translation = follow_camera(
        camera.translation,
        desired,
        time.delta_secs(),
        CAMERA_STIFFNESS,
    );
    camera.look_at(ship.translation, Vec3::Y);
}

/// Calcula el planeta más cercano dentro de `DOCK_DISTANCE` y avisa a la UI
/// cuando cambia.
///
/// Los planetas de anillos cerrados también se reportan (con `locked = true`):
/// así el jugador entiende por qué no puede entrar, en vez de no recibir nada.
fn hub_update_dock_target(
    ship: Query<&Transform, With<HubShip>>,
    planets: Query<(&Transform, &Planet), Without<HubShip>>,
    progress: Res<CompletedDimensions>,
    mut target: ResMut<DockTarget>,
    mut prompt: MessageWriter<DockPrompt>,
) {
    let Ok(ship) = ship.single() else {
        return;
    };
    let mut best: Option<(f32, CurrentDimension, bool)> = None;
    for (transform, planet) in &planets {
        let locked = !progress.is_ring_unlocked(ring_of(planet.dimension));
        let distance = ship.translation.distance(transform.translation) - planet.radius;
        if distance <= DOCK_DISTANCE && best.is_none_or(|(current, _, _)| distance < current) {
            best = Some((distance, planet.dimension, locked));
        }
    }
    // Solo se puede entrar si no está bloqueado.
    target.dimension = best.and_then(|(_, dimension, locked)| (!locked).then_some(dimension));
    let prompt_state = best.map(|(_, dimension, locked)| (dimension, locked));
    // Solo se avisa al cambiar: la UI no repinta cada frame.
    if target.last_prompt != prompt_state {
        target.last_prompt = prompt_state;
        prompt.write(DockPrompt {
            dimension: prompt_state.map(|(dimension, _)| dimension),
            locked: prompt_state.is_some_and(|(_, locked)| locked),
        });
    }
}

/// Anillo al que pertenece una dimensión.
pub fn ring_of(dimension: CurrentDimension) -> u8 {
    PLANETS
        .iter()
        .find(|(planet_dim, _, _, _)| *planet_dim == dimension)
        .map(|(_, _, _, ring)| *ring)
        .unwrap_or(0)
}

/// Entra a la dimensión del planeta más cercano al pulsar Interact.
fn hub_enter_dimension(
    target: Res<DockTarget>,
    actions: Res<PlayerActions>,
    mut next: ResMut<NextState<InGameState>>,
    mut dimension: ResMut<NextState<CurrentDimension>>,
) {
    if let Some(dimension_id) = target.dimension
        && actions.just_pressed(PlayerAction::Interact)
    {
        dimension.set(dimension_id);
        next.set(InGameState::Dimension);
    }
}

/// Vuelve al Hub al completar una dimensión y aplica su Eco.
///
/// También vuelve al Hub si la dimensión falla: sin esto el jugador quedaba
/// atrapado dentro (el mensaje de fallo se emitía y nadie lo escuchaba).
fn hub_on_dimension_completed(
    mut completed: MessageReader<DimensionCompleted>,
    mut failed: MessageReader<scar_core::messages::DimensionFailed>,
    mut unlocked: MessageWriter<scar_core::messages::EchoUnlocked>,
    mut game_completed: MessageWriter<scar_core::messages::GameCompleted>,
    mut modifiers: ResMut<PlayerModifiers>,
    mut progress: ResMut<CompletedDimensions>,
    mut next: ResMut<NextState<InGameState>>,
) {
    // Un fallo no da Eco ni marca progreso, solo devuelve al Hub.
    if failed.read().count() > 0 {
        next.set(InGameState::Hub);
    }
    for message in completed.read() {
        if !message.success {
            next.set(InGameState::Hub);
            continue;
        }
        progress.mark(message.dimension);
        let echo = PLANETS
            .iter()
            .find(|(dimension, _, _, _)| *dimension == message.dimension)
            .map(|(_, echo, _, _)| *echo);
        if let Some(echo) = echo {
            unlocked.write(scar_core::messages::EchoUnlocked { echo });
            modifiers.apply(echo);
        }
        // Con las 10 dimensiones rescatadas se cierra el bucle: la UI muestra
        // el final sobre el Hub y el jugador decide cuándo volver al menú.
        // COR-04: sólo en la transición a "todo completo"; repetir una
        // dimensión ya completada no re-emite `GameCompleted`.
        if progress.all_completed() && !progress.ending_emitted() {
            progress.mark_ending_emitted();
            game_completed.write(scar_core::messages::GameCompleted);
        }
        next.set(InGameState::Hub);
    }
}

/// Empezar partida nueva vacía el progreso de anillos.
fn handle_new_game_progress(
    mut requests: MessageReader<scar_core::messages::NewGameRequested>,
    mut progress: ResMut<CompletedDimensions>,
) {
    if requests.read().count() > 0 {
        progress.reset();
    }
}

/// COR-05 de la auditoría: `SaveLoaded::Ok` (arranque con partida o cambio de
/// ranura) re-siembra el progreso del Hub desde el save cargado. Sin esto, la
/// sesión anterior conservaba anillos abiertos que no pertenecen a la partida
/// recién cargada.
fn resync_progress_on_save_loaded(
    mut loaded: MessageReader<scar_save::SaveLoaded>,
    mut progress: ResMut<CompletedDimensions>,
) {
    for message in loaded.read() {
        if let scar_save::SaveLoaded::Ok(data) = message {
            progress.reset();
            progress.restore_from(data);
        }
    }
}

fn despawn_hub(mut commands: Commands) {
    // DespawnOnExit(InGameState::Hub) cubre las entidades; aquí se liberan resources.
    commands.remove_resource::<HubState>();
    commands.remove_resource::<DockTarget>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_zero_is_always_unlocked() {
        let progress = CompletedDimensions::default();
        assert!(progress.is_ring_unlocked(0));
        assert!(!progress.is_ring_unlocked(1));
    }

    #[test]
    fn ring_opens_after_gate() {
        let mut progress = CompletedDimensions::default();
        progress.mark(CurrentDimension::Dim01);
        assert!(!progress.is_ring_unlocked(1), "1 de 2 no basta");
        progress.mark(CurrentDimension::Dim02);
        assert!(progress.is_ring_unlocked(1), "2 de 2 abre el anillo 1");
        assert!(!progress.is_ring_unlocked(2));
    }

    #[test]
    fn echoes_never_gate_rings() {
        // La progresión solo depende de dimensiones completadas, no de Ecos.
        let mut progress = CompletedDimensions::default();
        for dimension in [
            CurrentDimension::Dim01,
            CurrentDimension::Dim02,
            CurrentDimension::Dim03,
        ] {
            progress.mark(dimension);
        }
        assert!(progress.is_ring_unlocked(1));
        assert_eq!(progress.unlocked_rings(), 2);
    }

    #[test]
    fn rings_are_3_4_3() {
        let mut counts = [0; 3];
        for (_, _, _, ring) in PLANETS {
            counts[ring as usize] += 1;
        }
        assert_eq!(counts, [3, 4, 3]);
    }

    #[test]
    fn completed_planet_is_brighter_than_locked() {
        let brightness = |glow: LinearRgba| glow.red + glow.green + glow.blue;

        let (available_color, available_glow) = planet_appearance(2, false, false);
        let (locked_color, locked_glow) = planet_appearance(2, true, false);
        let (done_color, done_glow) = planet_appearance(2, false, true);

        assert_ne!(available_color, locked_color, "bloqueado se distingue");
        assert!(
            brightness(locked_glow) < brightness(available_glow),
            "el bloqueado es más apagado"
        );
        assert!(
            brightness(done_glow) > brightness(available_glow),
            "el completado brilla más que el disponible"
        );
        assert_ne!(done_color, available_color);
    }

    #[test]
    fn camera_follow_converges_and_is_frame_rate_independent() {
        let target = Vec3::new(10.0, 0.0, -5.0);
        let start = Vec3::ZERO;

        // Converge hacia el objetivo sin pasarse.
        let mut position = start;
        for _ in 0..120 {
            position = follow_camera(position, target, 1.0 / 60.0, CAMERA_STIFFNESS);
        }
        assert!(position.distance(target) < 0.01, "converge: {position:?}");

        // Dos pasos de medio frame ≈ un paso de frame entero.
        let one = follow_camera(start, target, 1.0 / 30.0, CAMERA_STIFFNESS);
        let half_a = follow_camera(start, target, 1.0 / 60.0, CAMERA_STIFFNESS);
        let two = follow_camera(half_a, target, 1.0 / 60.0, CAMERA_STIFFNESS);
        assert!(
            one.distance(two) < 1.0e-3,
            "independiente del frame: {one:?} vs {two:?}"
        );

        // dt cero no mueve la cámara.
        assert_eq!(follow_camera(start, target, 0.0, CAMERA_STIFFNESS), start);
    }

    #[test]
    fn all_completed_only_with_the_ten_dimensions() {
        let mut progress = CompletedDimensions::default();
        for (dimension, _, _, _) in PLANETS.iter().take(9) {
            progress.mark(*dimension);
        }
        assert!(!progress.all_completed(), "9 de 10 no cierra el juego");
        progress.mark(CurrentDimension::Dim10);
        assert!(progress.all_completed());
    }

    #[test]
    fn progress_is_restored_from_save() {
        use scar_save::{SaveData, data::DimensionProgress};

        let mut save = SaveData::default();
        save.dimension_mut(scar_core::states::DimensionId::Dim01)
            .completed = true;
        save.dimension_mut(scar_core::states::DimensionId::Dim03)
            .completed = true;
        // Una dimensión no completada no debe abrir nada.
        save.dimension_mut(scar_core::states::DimensionId::Dim05);
        let progress_list: Vec<DimensionProgress> = save.dimensions.clone();

        let mut progress = CompletedDimensions::default();
        progress.restore_from(&save);
        assert_eq!(progress.completed.len(), 2);
        assert!(progress.is_ring_unlocked(1), "2 dimensiones del anillo 0");
        assert!(!progress.is_ring_unlocked(2));
        assert_eq!(
            progress_list.len(),
            3,
            "el save conserva también la no completada"
        );
    }

    /// COR-04: el latch del final sólo se reinicia con partida nueva.
    #[test]
    fn ending_latch_survives_replays_and_resets_on_new_game() {
        let mut progress = CompletedDimensions::default();
        for dimension in CurrentDimension::ALL {
            progress.mark(dimension);
        }
        assert!(progress.all_completed());
        assert!(!progress.ending_emitted());
        progress.mark_ending_emitted();
        assert!(progress.ending_emitted());
        // Repetir una dimensión no cambia el latch: el final no se re-emite.
        progress.mark(CurrentDimension::Dim03);
        assert!(progress.ending_emitted());
        // Partida nueva: el latch se reinicia.
        progress.reset();
        assert!(!progress.ending_emitted());
    }

    /// COR-05: cargar otra partida resincroniza el progreso de la sesión.
    #[test]
    fn save_loaded_resyncs_session_progress() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::state::app::StatesPlugin)
            .init_resource::<CompletedDimensions>()
            .add_message::<scar_save::SaveLoaded>()
            .add_systems(Update, resync_progress_on_save_loaded);

        // Progreso de sesión del "slot A": dos dimensiones del anillo 0.
        app.world_mut()
            .resource_mut::<CompletedDimensions>()
            .mark(CurrentDimension::Dim01);
        app.world_mut()
            .resource_mut::<CompletedDimensions>()
            .mark(CurrentDimension::Dim02);
        assert!(
            app.world()
                .resource::<CompletedDimensions>()
                .is_ring_unlocked(1),
            "el anillo 1 estaba abierto con el slot A"
        );

        // Se carga el "slot B" (sólo dim_05 completada).
        let mut save_b = scar_save::SaveData::default();
        save_b
            .dimension_mut(scar_core::states::DimensionId::Dim05)
            .completed = true;
        app.world_mut()
            .write_message(scar_save::SaveLoaded::Ok(save_b));
        app.update();

        let progress = app.world().resource::<CompletedDimensions>();
        assert_eq!(progress.completed.len(), 1, "el progreso viejo se descartó");
        assert!(
            !progress.is_ring_unlocked(1),
            "el anillo 1 se cierra de nuevo con la partida cargada"
        );
    }
}
