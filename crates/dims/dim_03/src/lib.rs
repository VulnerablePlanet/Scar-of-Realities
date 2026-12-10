//! Dimension 03: plataformas con fÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šsica (kit de plataformas).
//!
//! Contrato de dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim03)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::messages::DimensionCompleted;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_animation::{AnimInput, AnimationKitPlugin, CharacterAnimator};
use scar_kit_platforming::{
    Goal, JumpState, Platform, PlatformPlayer, PlatformVelocity, PlatformingKitPlugin,
};
use scar_kit_scenery::{SceneryMaterials, place_module, room_module, spawn_module};

/// PosiciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n de inicio del jugador.
pub const START: Vec3 = Vec3::new(0.0, 6.0, 0.0);
/// ExtensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n del plano de suelo.
pub const GROUND_HALF: Vec3 = Vec3::new(12.0, 0.5, 4.0);
/// Altura a la que se coloca la meta.
pub const GOAL_HEIGHT: f32 = 5.0;
/// Distancia a la meta para completar.
pub const GOAL_RADIUS: f32 = 1.2;

pub struct Dim03Plugin;

impl Dimension for Dim03Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim03;

    type Assets = Dim03Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(
            app,
            PlatformingKitPlugin::for_dimension(CurrentDimension::Dim03),
        );
        add_shared_plugin(
            app,
            AnimationKitPlugin::for_dimension(CurrentDimension::Dim03),
        );
        add_shared_plugin(
            app,
            scar_kit_scenery::SceneryKitPlugin::for_dimension(CurrentDimension::Dim03),
        );
        app.init_resource::<Dim03Run>()
            .add_systems(
                OnEnter(CurrentDimension::Dim03),
                spawn_dim03.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                OnExit(InGameState::Dimension),
                dim03_clear_scenery_materials,
            )
            .add_systems(
                Update,
                (
                    dim03_fall_reset,
                    dim03_reach_goal,
                    dim03_timer,
                    dim03_jump_sfx,
                    // Alimenta la animación antes de que el kit la evalúe.
                    dim03_feed_anim_input.before(scar_kit_animation::update_animators),
                )
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim03)),
            );
    }
}

/// Handles fuertes de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim03Assets {
    pub player_mesh: Option<Handle<Mesh>>,
    pub player_material: Option<Handle<StandardMaterial>>,
    pub platform_mesh: Option<Handle<Mesh>>,
    pub platform_material: Option<Handle<StandardMaterial>>,
    pub goal_mesh: Option<Handle<Mesh>>,
    pub goal_material: Option<Handle<StandardMaterial>>,
}

/// Progreso de la partida actual.
#[derive(Resource, Debug, Default)]
pub struct Dim03Run {
    pub elapsed: f32,
    pub completed: bool,
    pub falls: u32,
}

fn spawn_dim03(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut assets: ResMut<Dim03Assets>,
    mut scenery: ResMut<SceneryMaterials>,
) {
    commands.insert_resource(Dim03Run::default());
    // Arte: textura pictórica del proyecto (opcional si no hay Assets<Image>).
    let painterly =
        scar_art_style::procedural::optional_painterly_texture(images.as_deref_mut(), 33);

    // Personaje fusionado (cuerpo, cabeza y brazos) en vez de una cápsula.
    assets.player_mesh =
        Some(meshes.add(scar_art_style::procedural::stylized_character_mesh(3, 1.0)));
    assets.player_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.78),
        base_color_texture: painterly.clone(),
        ..default()
    }));
    assets.platform_mesh = Some(meshes.add(Cuboid::new(1.0, 1.0, 1.0)));
    assets.platform_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.55, 0.35),
        ..default()
    }));
    assets.goal_mesh = Some(meshes.add(Sphere::new(1.0)));
    assets.goal_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.85, 0.2),
        emissive: LinearRgba::new(2.5, 2.0, 0.3, 1.0),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_03_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_03_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 8.0, 18.0).looking_at(Vec3::new(0.0, 3.0, 0.0), Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_03_light"),
        DirectionalLight {
            illuminance: 11_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.4, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));

    let (Some(platform_mesh), Some(platform_material)) = (
        assets.platform_mesh.clone(),
        assets.platform_material.clone(),
    ) else {
        return;
    };

    // Suelo.
    commands.spawn((
        Name::new("dim_03_ground"),
        Platform {
            half_extents: GROUND_HALF,
        },
        Mesh3d(platform_mesh.clone()),
        MeshMaterial3d(platform_material.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(GROUND_HALF * 2.0),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Escalones de plataformas: suben hacia la meta.
    let steps = [
        (Vec3::new(3.0, 2.0, 0.0), Vec3::new(1.5, 0.3, 1.5)),
        (Vec3::new(-2.5, 3.5, 0.0), Vec3::new(1.5, 0.3, 1.5)),
        (Vec3::new(2.0, 5.0, 0.0), Vec3::new(1.5, 0.3, 1.5)),
    ];
    for (index, (position, half)) in steps.iter().enumerate() {
        commands.spawn((
            Name::new(format!("dim_03_platform_{index}")),
            Platform {
                half_extents: *half,
            },
            Mesh3d(platform_mesh.clone()),
            MeshMaterial3d(platform_material.clone()),
            Transform::from_translation(*position).with_scale(*half * 2.0),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    // Meta encima de la ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Âºltima plataforma.
    if let (Some(goal_mesh), Some(goal_material)) =
        (assets.goal_mesh.clone(), assets.goal_material.clone())
    {
        commands.spawn((
            Name::new("dim_03_goal"),
            Goal,
            Mesh3d(goal_mesh),
            MeshMaterial3d(goal_material),
            Transform::from_xyz(6.0, GOAL_HEIGHT, 0.0),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    // Jugador: entidad de gameplay + hijo visual animado.
    //
    // La animación escribe la Transform del hijo, no la del jugador: si
    // compartieran entidad, la pose pisaría el movimiento del kit.
    let (Some(player_mesh), Some(player_material)) =
        (assets.player_mesh.clone(), assets.player_material.clone())
    else {
        return;
    };
    let player = commands
        .spawn((
            Name::new("dim_03_player"),
            PlatformPlayer,
            PlatformVelocity::default(),
            JumpState::default(),
            Transform::from_translation(START),
            Visibility::default(),
            DespawnOnExit(InGameState::Dimension),
        ))
        .id();
    commands.spawn((
        Name::new("dim_03_player_visual"),
        ChildOf(player),
        AnimInput::default(),
        CharacterAnimator::default(),
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Escenario modular decorativo detrás de la zona jugable.
    let cube = meshes.add(Cuboid::default());
    let placed = place_module(&room_module(), Vec3::new(0.0, 0.0, -8.0), 0.0);
    let spawned = spawn_module(
        &mut commands,
        &placed,
        &cube,
        &mut scenery,
        &mut materials,
        painterly.clone(),
    );
    // Las piezas deben morir al salir de la dimensión: sin esto se acumulaban
    // en cada ciclo entrar/salir.
    for entity in spawned {
        commands
            .entity(entity)
            .insert(DespawnOnExit(InGameState::Dimension));
    }
}

/// Libera los materiales del escenario al salir (si no, retienen sus handles).
fn dim03_clear_scenery_materials(mut scenery: ResMut<SceneryMaterials>) {
    scenery.handles.clear();
}

/// Alimenta la animación del hijo visual con el estado del jugador.
fn dim03_feed_anim_input(
    players: Query<(&PlatformVelocity, &JumpState)>,
    mut visuals: Query<(&ChildOf, &mut AnimInput)>,
) {
    for (parent, mut input) in &mut visuals {
        let Ok((velocity, jump)) = players.get(parent.parent()) else {
            continue;
        };
        input.speed = Vec2::new(velocity.linear.x, velocity.linear.z).length();
        input.grounded = jump.grounded;
    }
}

/// Si el jugador cae del mapa se le recoloca en el inicio.
fn dim03_fall_reset(
    mut players: Query<(&mut Transform, &mut PlatformVelocity), With<PlatformPlayer>>,
    mut run: ResMut<Dim03Run>,
) {
    for (mut transform, mut velocity) in &mut players {
        if transform.translation.y < -10.0 {
            transform.translation = START;
            velocity.linear = Vec3::ZERO;
            run.falls += 1;
        }
    }
}

/// Completa la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n al alcanzar la meta.
fn dim03_reach_goal(
    player: Query<&Transform, With<PlatformPlayer>>,
    goal: Query<&Transform, With<Goal>>,
    mut run: ResMut<Dim03Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.completed {
        return;
    }
    let (Ok(player), Ok(goal)) = (player.single(), goal.single()) else {
        return;
    };
    if player.translation.distance(goal.translation) > GOAL_RADIUS {
        return;
    }
    run.completed = true;
    writer.write(DimensionCompleted {
        dimension: CurrentDimension::Dim03,
        success: true,
    });
}

fn dim03_timer(time: Res<Time>, mut run: ResMut<Dim03Run>) {
    if !run.completed {
        run.elapsed += time.delta_secs();
    }
}

/// Sonido de salto: se dispara cuando el buffer de salto se acaba de llenar.
fn dim03_jump_sfx(
    jumps: Query<&JumpState, With<PlatformPlayer>>,
    mut sfx: MessageWriter<scar_audio::SfxRequest>,
) {
    // `jump_pressed_for` pasa a `Some` justo al pulsar: es el flanco del salto.
    let just_pressed = jumps
        .iter()
        .any(|jump| jump.jump_pressed_for.is_some_and(|elapsed| elapsed < 0.05));
    if just_pressed {
        sfx.write(scar_audio::SfxRequest::new(scar_audio::sfx::JUMP).with_gain(0.4));
    }
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim03Plugin>(app);
    Dim03Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::input::{KeyboardActionPlugin, PlayerActions};
    use scar_core::states::AppState;

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .add_plugins(KeyboardActionPlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<Time>()
            .add_message::<DimensionCompleted>()
            .add_message::<scar_audio::SfxRequest>()
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        register(&mut app);
        app
    }

    fn enter_dim03(app: &mut App) {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Dimension);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<CurrentDimension>>()
            .set(CurrentDimension::Dim03);
        app.update();
    }

    #[test]
    fn entering_spawns_player_platforms_and_goal() {
        let mut app = headless_app();
        enter_dim03(&mut app);
        let players = app
            .world_mut()
            .query_filtered::<Entity, With<PlatformPlayer>>()
            .iter(app.world())
            .count();
        assert_eq!(players, 1);
        let platforms = app
            .world_mut()
            .query_filtered::<Entity, With<Platform>>()
            .iter(app.world())
            .count();
        assert_eq!(platforms, 4, "suelo + 3 escalones");
        let goals = app
            .world_mut()
            .query_filtered::<Entity, With<Goal>>()
            .iter(app.world())
            .count();
        assert_eq!(goals, 1);
    }

    #[test]
    fn reaching_goal_completes_once() {
        let mut app = headless_app();
        enter_dim03(&mut app);
        {
            let goal = app
                .world_mut()
                .query_filtered::<&Transform, With<Goal>>()
                .single(app.world())
                .unwrap()
                .translation;
            let mut player = app
                .world_mut()
                .query_filtered::<&mut Transform, With<PlatformPlayer>>()
                .single_mut(app.world_mut())
                .unwrap();
            player.translation = goal;
        }
        app.update();
        app.update();
        assert!(app.world().resource::<Dim03Run>().completed);
        let messages = app.world().resource::<Messages<DimensionCompleted>>();
        assert_eq!(messages.len(), 1, "debe emitirse una sola vez");
    }

    #[test]
    fn player_visual_is_animated_from_gameplay_state() {
        let mut app = headless_app();
        enter_dim03(&mut app);
        let player_entity = app
            .world_mut()
            .query_filtered::<&ChildOf, With<AnimInput>>()
            .single(app.world())
            .unwrap()
            .parent();

        // En el suelo y quieto -> Idle.
        {
            let mut jump = app.world_mut().get_mut::<JumpState>(player_entity).unwrap();
            jump.grounded = true;
            let mut velocity = app
                .world_mut()
                .get_mut::<PlatformVelocity>(player_entity)
                .unwrap();
            velocity.linear = Vec3::ZERO;
        }
        app.update();
        {
            let mut visuals = app
                .world_mut()
                .query_filtered::<&CharacterAnimator, With<AnimInput>>();
            assert_eq!(
                visuals.single(app.world()).unwrap().state,
                scar_kit_animation::AnimState::Idle
            );
        }

        // En el aire -> Fall.
        app.world_mut()
            .get_mut::<JumpState>(player_entity)
            .unwrap()
            .grounded = false;
        app.update();
        let mut visuals = app
            .world_mut()
            .query_filtered::<&CharacterAnimator, With<AnimInput>>();
        assert_eq!(
            visuals.single(app.world()).unwrap().state,
            scar_kit_animation::AnimState::Fall
        );
    }

    #[test]
    fn scenery_module_is_placed() {
        let mut app = headless_app();
        let before = app
            .world_mut()
            .query_filtered::<Entity, With<Mesh3d>>()
            .iter(app.world())
            .count();
        enter_dim03(&mut app);
        let after = app
            .world_mut()
            .query_filtered::<Entity, With<Mesh3d>>()
            .iter(app.world())
            .count();
        let pieces = room_module().pieces.len();
        assert!(
            after >= before + pieces,
            "faltan piezas del módulo: antes {before}, después {after}, piezas {pieces}"
        );
    }

    #[test]
    fn leaving_releases_assets_and_entities() {
        let mut app = headless_app();
        enter_dim03(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim03Assets>().is_none());
        let players = app
            .world_mut()
            .query_filtered::<Entity, With<PlatformPlayer>>()
            .iter(app.world())
            .count();
        assert_eq!(players, 0);
        let _ = app.world().get_resource::<PlayerActions>();
    }
}
