//! Dimensión 01: shooter en arena (kit de combate).
//!
//! Contrato de dimensión (ver `scar_core::dimension`):
//! - los sistemas van filtrados por `in_state(CurrentDimension::Dim01)`,
//! - los assets se cargan en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - las entidades se marcan con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar la dimensión se emite `DimensionCompleted` y el Hub decide.

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::DimensionCompleted;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_combat::{
    Bullet, CombatKitPlugin, CombatScore, FireCooldown, Health, METEOR_RADIUS, METEOR_SPEED,
    Meteor, Player, SHIP_RADIUS, Velocity,
};
use scar_kit_dialogue::{
    DialogueFinished, DialogueKitPlugin, DialogueLine, DialogueOption, DialogueScript,
    DialogueState, DialogueSystems, candidate_dialogue_paths, format_dialogue_panel,
};

/// Identificador del diálogo de introducción de la Dimensión 01.
pub const INTRO_DIALOGUE_ID: &str = "dim01_intro";
/// Nombre del archivo RON del diálogo de introducción.
pub const INTRO_DIALOGUE_FILE: &str = "dim01_intro.ron";

/// Meteoros que hay que destruir para completar la dimensión.
pub const TARGET_KILLS: u32 = 10;
/// Tiempo entre spawns de meteoros.
pub const SPAWN_INTERVAL: f32 = 0.9;
/// Tiempo máximo de la dimensión (si expira, la dimensión falla: ADR 0014.
/// El prototipo anterior la completaba igualmente al expirar; COR-01 de la
/// auditoría exigió alinear la regla con dim_10).
pub const TIME_LIMIT: f32 = 120.0;

pub struct Dim01Plugin;

impl Dimension for Dim01Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim01;

    type Assets = Dim01Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(app, CombatKitPlugin::for_dimension(CurrentDimension::Dim01));
        add_shared_plugin(app, DialogueKitPlugin);
        app.init_resource::<Dim01Run>()
            .add_systems(
                OnEnter(CurrentDimension::Dim01),
                spawn_dim01.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                Update,
                (
                    dim01_sync_dialogue.after(DialogueSystems),
                    dim01_shoot_sfx,
                    dim01_spawn_meteors,
                    dim01_bullet_hits,
                    dim01_ship_hits,
                    dim01_check_completion,
                )
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim01)),
            );
    }
}

/// Handles fuertes de la dimensión: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim01Assets {
    pub meteor_mesh: Option<Handle<Mesh>>,
    pub meteor_material: Option<Handle<StandardMaterial>>,
    pub bullet_mesh: Option<Handle<Mesh>>,
    pub bullet_material: Option<Handle<StandardMaterial>>,
}

/// Marcador del panel en pantalla del diálogo de introducción.
#[derive(Component, Debug)]
pub struct Dim01DialogueBox;

/// Progreso de la partida actual.
#[derive(Resource, Debug, Default)]
pub struct Dim01Run {
    pub elapsed: f32,
    pub spawn_timer: f32,
    pub finished: bool,
    pub intro_finished: bool,
}

/// Respaldo embebido de 3 líneas por si el archivo RON no estuviera accesible.
pub fn embedded_intro_script() -> DialogueScript {
    DialogueScript {
        id: INTRO_DIALOGUE_ID.to_string(),
        lines: vec![
            DialogueLine::new(
                "Eco del Prisma",
                "La Cicatriz astilló este cielo en meteoros, navegante, pero ningún impacto borra el rumbo de quien vuelve a levantarse.",
            ),
            DialogueLine::with_options(
                "Navegante",
                "Los fragmentos siguen cayendo sobre la arena. ¿Cómo cruzamos la tormenta sin quebrarnos?",
                vec![
                    DialogueOption::new("Resistir y abrir paso"),
                    DialogueOption::new("Aprender de cada golpe"),
                ],
            ),
            DialogueLine::with_options(
                "Eco del Prisma",
                "Caer aquí nunca es el final: cada cristal vencido templa tu impulso. Respira hondo y despeja diez fragmentos.",
                vec![DialogueOption::new("Continuar")],
            ),
        ],
    }
}

/// Carga el guion de introducción desde `assets/dialogue/dim01_intro.ron` o usa el respaldo.
pub fn load_intro_dialogue() -> DialogueScript {
    let candidates = candidate_dialogue_paths(INTRO_DIALOGUE_FILE);
    DialogueScript::load_with_fallback(&candidates, embedded_intro_script)
}

fn spawn_dim01(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut assets: ResMut<Dim01Assets>,
    mut run: ResMut<Dim01Run>,
    actions: Option<Res<PlayerActions>>,
) {
    *run = Dim01Run::default();
    // Arte: textura pictórica del proyecto (opcional si no hay Assets<Image>).
    let painterly =
        scar_art_style::procedural::optional_painterly_texture(images.as_deref_mut(), 11);
    commands.insert_resource(CombatScore::default());
    let intro_script = load_intro_dialogue();
    let dialogue_state = match actions.as_deref() {
        Some(actions) => DialogueState::new_with_actions(intro_script, actions),
        None => DialogueState::new(intro_script),
    };
    let initial_panel = format_dialogue_panel(&dialogue_state);
    commands.insert_resource(dialogue_state);
    commands.spawn((
        Name::new("dim_01_dialogue_box"),
        Dim01DialogueBox,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(24),
            left: px(32),
            right: px(32),
            padding: UiRect::all(px(14)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.04, 0.10, 0.85)),
        Text::new(initial_panel),
        TextFont {
            font_size: 20.0.into(),
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.92, 0.84)),
        DespawnOnExit(InGameState::Dimension),
    ));
    assets.meteor_mesh = Some(meshes.add(Sphere::new(METEOR_RADIUS)));
    assets.meteor_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.25, 0.30),
        emissive: LinearRgba::new(0.6, 0.1, 0.1, 1.0),
        base_color_texture: painterly.clone(),
        ..default()
    }));
    assets.bullet_mesh = Some(meshes.add(Sphere::new(0.18)));
    assets.bullet_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.85, 0.2),
        emissive: LinearRgba::new(4.0, 3.0, 0.5, 1.0),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_01_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_01_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 12.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_01_light"),
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_01_player"),
        Player,
        Velocity::default(),
        FireCooldown(Timer::from_seconds(0.12, TimerMode::Repeating)),
        Mesh3d(meshes.add(Cone::new(0.45, 1.1))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.22, 0.78),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        DespawnOnExit(InGameState::Dimension),
    ));
}

fn dim01_spawn_meteors(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<Dim01Run>,
    assets: Res<Dim01Assets>,
) {
    if run.finished {
        return;
    }
    run.elapsed += time.delta_secs();
    run.spawn_timer -= time.delta_secs();
    if run.spawn_timer > 0.0 {
        return;
    }
    run.spawn_timer = SPAWN_INTERVAL;
    // Posición determinista a partir del tiempo: repetible para tests y depuración.
    let angle = run.elapsed * 1.7;
    let spawn = Vec3::new(angle.cos() * 18.0, (angle * 0.7).sin() * 6.0, -16.0);
    let (Some(mesh), Some(material)) = (assets.meteor_mesh.clone(), assets.meteor_material.clone())
    else {
        return;
    };
    commands.spawn((
        Meteor,
        Health::new(1),
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(spawn),
        Velocity(Vec3::new(-spawn.x, -spawn.y, 0.0).normalize_or_zero() * METEOR_SPEED),
        DespawnOnExit(InGameState::Dimension),
    ));
}

#[expect(
    clippy::type_complexity,
    reason = "query de colisión con filtros With/Without; un alias con lifetimes no es SystemParam"
)]
fn dim01_bullet_hits(
    mut commands: Commands,
    mut score: ResMut<CombatScore>,
    mut sfx: MessageWriter<scar_audio::SfxRequest>,
    bullets: Query<(Entity, &Transform), With<Bullet>>,
    mut meteors: Query<(Entity, &Transform, &mut Health), (With<Meteor>, Without<Bullet>)>,
) {
    for (bullet_entity, bullet_transform) in &bullets {
        for (meteor_entity, meteor_transform, mut health) in &mut meteors {
            // Dos balas en el mismo frame: el meteoro ya está destruido (despawn
            // diferido) y sin esto se contaba dos veces.
            if health.current <= 0 {
                continue;
            }
            if bullet_transform
                .translation
                .distance(meteor_transform.translation)
                > METEOR_RADIUS + 0.3
            {
                continue;
            }
            if health.damage(1) {
                commands.entity(meteor_entity).despawn();
                score.meteors_destroyed += 1;
                sfx.write(scar_audio::SfxRequest::new(scar_audio::sfx::EXPLODE));
            } else {
                score.hits += 1;
                sfx.write(scar_audio::SfxRequest::new(scar_audio::sfx::HIT).with_gain(0.6));
            }
            commands.entity(bullet_entity).despawn();
            break;
        }
    }
}

fn dim01_ship_hits(
    mut commands: Commands,
    ships: Query<(Entity, &Transform), With<Player>>,
    meteors: Query<(Entity, &Transform), With<Meteor>>,
) {
    for (ship_entity, ship_transform) in &ships {
        for (meteor_entity, meteor_transform) in &meteors {
            if ship_transform
                .translation
                .distance(meteor_transform.translation)
                > SHIP_RADIUS + METEOR_RADIUS
            {
                continue;
            }
            commands.entity(meteor_entity).despawn();
            // Fase 1: el impacto no termina la partida, solo se registra.
            let _ = ship_entity;
        }
    }
}

fn dim01_check_completion(
    run: ResMut<Dim01Run>,
    score: Res<CombatScore>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.finished {
        return;
    }
    if score.meteors_destroyed >= TARGET_KILLS {
        // Sin esto se emitiría un mensaje por frame hasta salir de la dimensión.
        run.into_inner().finished = true;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim01,
            success: true,
        });
    } else if run.elapsed >= TIME_LIMIT {
        // COR-01/ADR 0014: el tiempo agotado es fracaso (`success: false`),
        // igual que en dim_10; no otorga Eco ni progreso.
        run.into_inner().finished = true;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim01,
            success: false,
        });
    }
}

/// Punto de entrada para la app y para las pruebas de la dimensión aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim01Plugin>(app);
    Dim01Plugin.build(app);
}

/// Aviso sonoro del disparo: la dimensión conoce el audio, el kit no.
fn dim01_shoot_sfx(actions: Res<PlayerActions>, mut sfx: MessageWriter<scar_audio::SfxRequest>) {
    if actions.just_pressed(PlayerAction::Shoot) {
        sfx.write(scar_audio::SfxRequest::new(scar_audio::sfx::SHOOT).with_gain(0.5));
    }
}

/// Sincroniza el panel del diálogo de introducción y lo retira al terminar.
fn dim01_sync_dialogue(
    mut commands: Commands,
    mut run: ResMut<Dim01Run>,
    state: Option<Res<DialogueState>>,
    mut finished: MessageReader<DialogueFinished>,
    mut boxes: Query<(Entity, &mut Text), With<Dim01DialogueBox>>,
) {
    let mut completed_intro = false;
    for event in finished.read() {
        if event.id == INTRO_DIALOGUE_ID {
            completed_intro = true;
        }
    }
    if completed_intro {
        run.intro_finished = true;
        for (entity, _) in &boxes {
            commands.entity(entity).despawn();
        }
        return;
    }
    if let Some(state) = state
        && state.is_changed()
    {
        let panel_text = format_dialogue_panel(&state);
        for (_, mut text) in &mut boxes {
            **text = panel_text.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::input::PlayerActions;
    use scar_core::messages::PlayerModifiers;
    use scar_core::states::AppState;
    use scar_kit_combat::Bullet;

    fn headless_app() -> App {
        let mut app = App::new();
        let mut fixed = Time::<Fixed>::default();
        fixed.set_timestep_hz(60.0);
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            // Recursos que en la app real aportan `TimePlugin` y `CorePlugin`.
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<Time>()
            // Assets que en la app real aporta el render; necesarios para el spawn.
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<PlayerActions>()
            .init_resource::<PlayerModifiers>()
            .add_message::<DimensionCompleted>()
            .add_message::<scar_audio::SfxRequest>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        register(&mut app);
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

    /// COR-01/ADR 0014: el tiempo agotado en dim_01 es fracaso, no éxito.
    #[test]
    fn timeout_emits_failure_not_success() {
        let mut app = headless_app();
        enter_dim01(&mut app);
        // Sin destruir meteoros: se fija el tiempo más allá del límite.
        app.world_mut().resource_mut::<Dim01Run>().elapsed = TIME_LIMIT + 1.0;
        app.update();
        let messages: Vec<DimensionCompleted> = app
            .world_mut()
            .resource_mut::<Messages<DimensionCompleted>>()
            .drain()
            .collect();
        assert_eq!(messages.len(), 1, "la dimensión termina una sola vez");
        assert!(!messages[0].success, "el tiempo agotado es fracaso");
        assert!(app.world().resource::<Dim01Run>().finished);
    }

    #[test]
    fn entering_and_leaving_dimension_cleans_up() {
        let mut app = headless_app();
        enter_dim01(&mut app);
        assert!(app.world().get_resource::<Dim01Assets>().is_some());
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim01Assets>().is_none());
        let roots = app
            .world_mut()
            .query_filtered::<Entity, With<DespawnOnExit<InGameState>>>()
            .iter(app.world())
            .count();
        assert_eq!(roots, 0, "la raíz de la dimensión debe despawnearse");
    }

    #[test]
    fn hits_destroy_meteors_and_update_score() {
        let mut app = headless_app();
        enter_dim01(&mut app);
        let meteor = app
            .world_mut()
            .spawn((
                Meteor,
                Health::new(1),
                Transform::default(),
                Velocity::default(),
            ))
            .id();
        app.world_mut()
            .spawn((Bullet, Transform::default(), Velocity::default()));
        app.update();
        app.update();
        let score = app.world().resource::<CombatScore>();
        assert_eq!(score.meteors_destroyed, 1);
        // La dimensión genera meteoros nuevos, así que se comprueba la entidad concreta.
        assert!(
            app.world().get_entity(meteor).is_err(),
            "el meteoro golpeado debe despawnearse"
        );
    }

    #[test]
    fn shipped_dim01_intro_ron_parses_and_has_three_lines() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("..")
            .join("assets")
            .join("dialogue")
            .join(INTRO_DIALOGUE_FILE);
        let script = DialogueScript::from_path(&path)
            .expect("assets/dialogue/dim01_intro.ron debe existir y ser válido");
        assert_eq!(script.id, INTRO_DIALOGUE_ID);
        assert_eq!(script.lines.len(), 3);
        assert_eq!(
            script.lines[2].options.last().map(|opt| opt.label.as_str()),
            Some("Continuar")
        );
    }

    #[test]
    fn intro_dialogue_runs_on_enter_supports_choice_and_emits_finished_once() {
        let mut app = headless_app();
        enter_dim01(&mut app);

        assert!(app.world().get_resource::<DialogueState>().is_some());
        assert_eq!(app.world().resource::<DialogueState>().current_line, 0);
        assert!(!app.world().resource::<Dim01Run>().intro_finished);
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim01DialogueBox>>()
                .iter(app.world())
                .count(),
            1
        );

        let tap = |app: &mut App, action: PlayerAction| {
            app.world_mut()
                .resource_mut::<PlayerActions>()
                .set(action, true);
            app.update();
            app.world_mut()
                .resource_mut::<PlayerActions>()
                .set(action, false);
            app.update();
        };

        // Línea 0 -> Línea 1 (con opciones).
        tap(&mut app, PlayerAction::Interact);
        assert_eq!(app.world().resource::<DialogueState>().current_line, 1);

        // Elegir segunda opción con MoveBack y confirmar -> Línea 2 ("Continuar").
        tap(&mut app, PlayerAction::MoveBack);
        assert_eq!(app.world().resource::<DialogueState>().selected_option, 1);
        tap(&mut app, PlayerAction::Interact);
        assert_eq!(app.world().resource::<DialogueState>().current_line, 2);
        assert_eq!(
            app.world().resource::<DialogueState>().chosen_options,
            vec![(1, 1)]
        );

        // Confirmar "Continuar" finaliza el diálogo y despawnea la caja.
        tap(&mut app, PlayerAction::Interact);
        assert!(app.world().resource::<DialogueState>().is_finished());
        assert!(app.world().resource::<Dim01Run>().intro_finished);
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim01DialogueBox>>()
                .iter(app.world())
                .count(),
            0
        );

        // Pulsaciones posteriores no re-emiten DialogueFinished.
        tap(&mut app, PlayerAction::Interact);
        let events: Vec<DialogueFinished> = {
            let mut reader = app.world_mut().resource_mut::<Messages<DialogueFinished>>();
            reader.drain().collect()
        };
        assert_eq!(
            events,
            vec![DialogueFinished {
                id: INTRO_DIALOGUE_ID.to_string()
            }]
        );
    }
}
