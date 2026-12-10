//! Tests de guardado: migraciones en cadena, saves corruptos, escritura atómica y ciclo ECS.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use scar_core::CorePlugin;
use scar_core::input::{KeyBindings, PlayerAction, PlayerActions};
use scar_core::localization::Language;
use scar_core::messages::{DimensionCompleted, EchoId, EchoUnlocked, PlayerModifiers};
use scar_core::states::{AppState, CurrentDimension, DimensionId};
use scar_save::data::{CURRENT_SCHEMA, DimensionProgress, EchoKey, SaveData};
use scar_save::{
    AudioSave, CurrentSave, SaveError, SaveLoaded, SavePlugin, SaveSettings, migrate_and_parse,
    migrate_and_parse_with, read_save_from, read_save_from_with_limit, to_ron, write_save,
};
use std::time::Duration;

fn sample_save() -> SaveData {
    let mut save = SaveData {
        schema_version: CURRENT_SCHEMA,
        playtime_seconds: 123.5,
        ..Default::default()
    };
    save.dimension_mut(DimensionId::Dim04).completed = true;
    save.dimension_mut(DimensionId::Dim04).times_completed = 2;
    save
}

fn temp_save_dir(suffix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "scar_save_test_{}_{}_{}",
        std::process::id(),
        suffix,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ))
}

#[test]
fn ron_roundtrip_preserves_data() {
    let original = sample_save();
    let text = to_ron(&original).unwrap();
    let parsed = migrate_and_parse(&text).unwrap();
    assert_eq!(parsed, original);
}

#[test]
fn old_save_without_version_is_migrated_to_current() {
    // Save "antiguo": sin schema_version, tupla en [f32; 3] y secuencia [] en BTreeSet.
    let text = r#"(
        player: (position: (1.0, 2.0, 3.0), last_dimension: Some(Dim01)),
        echoes: (unlocked: []),
        dimensions: [
            (dimension: Dim01, completed: true, times_completed: 1, best_time_seconds: Some(42.0), best_score: 10),
        ],
        playtime_seconds: 60.0,
    )"#;
    let data = migrate_and_parse(text).unwrap();
    assert_eq!(data.schema_version, CURRENT_SCHEMA);
    assert_eq!(data.player.position, [1.0, 2.0, 3.0]);
    assert_eq!(data.dimensions.len(), 1);
}

#[test]
fn future_version_is_rejected_not_migrated_backwards() {
    let text = ron::ser::to_string_pretty(
        &SaveData {
            schema_version: CURRENT_SCHEMA + 1,
            ..Default::default()
        },
        ron::ser::PrettyConfig::default(),
    )
    .unwrap();
    match migrate_and_parse(&text) {
        Err(SaveError::FutureVersion { found, current }) => {
            assert_eq!(found, CURRENT_SCHEMA + 1);
            assert_eq!(current, CURRENT_SCHEMA);
        }
        other => panic!("se esperaba FutureVersion, fue {other:?}"),
    }
}

#[test]
fn corrupt_save_returns_error_instead_of_panicking() {
    let result = migrate_and_parse("esto no es ron {{{");
    assert!(matches!(result, Err(SaveError::Corrupt(_))));
}

#[test]
fn chained_migrations_upgrade_v1_to_v3() {
    fn migrate_1_to_2(text: &str) -> Result<String, SaveError> {
        Ok(text.replace("playtime_seconds: 10.0", "playtime_seconds: 20.0"))
    }
    fn migrate_2_to_3(text: &str) -> Result<String, SaveError> {
        Ok(text.replace("playtime_seconds: 20.0", "playtime_seconds: 30.0"))
    }

    let v1 = r#"(
        schema_version: 1,
        player: (position: (0.0, 0.0, 0.0), last_dimension: None),
        echoes: (unlocked: []),
        dimensions: [],
        playtime_seconds: 10.0,
    )"#;
    let migrations: [scar_save::Migration; 2] = [migrate_1_to_2, migrate_2_to_3];
    let migrated = migrate_and_parse_with(v1, 3, &migrations).unwrap();
    assert_eq!(migrated.schema_version, 3);
    assert_eq!(migrated.playtime_seconds, 30.0);
}

#[test]
fn missing_migration_returns_error() {
    let v1 = r#"(
        schema_version: 1,
        player: (position: (0.0, 0.0, 0.0), last_dimension: None),
        echoes: (unlocked: []),
        dimensions: [],
        playtime_seconds: 10.0,
    )"#;
    let result = migrate_and_parse_with(v1, 2, &[]);
    assert!(matches!(result, Err(SaveError::MissingMigration(1, 2))));
}

#[test]
fn write_is_atomic_and_readable() {
    let dir = temp_save_dir("atomic");
    let settings = SaveSettings {
        directory: dir.clone(),
        ..Default::default()
    };
    let save = sample_save();
    let path = write_save(&settings, &save).unwrap();
    assert!(path.exists());
    // No queda el archivo temporal.
    assert!(!path.with_extension("ron.tmp").exists());
    let read = read_save_from(&path).unwrap().unwrap();
    assert_eq!(read, save);
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn missing_save_is_none_not_error() {
    let path = std::env::temp_dir().join("scar_save_que_no_existe.ron");
    std::fs::remove_file(&path).ok();
    assert!(read_save_from(&path).unwrap().is_none());
}

#[test]
fn progress_per_dimension_serializes() {
    let progress = DimensionProgress {
        dimension: DimensionId::Dim04,
        completed: true,
        times_completed: 3,
        best_time_seconds: Some(31.2),
        best_score: 900,
    };
    let text = ron::ser::to_string(&progress).unwrap();
    let back: DimensionProgress = ron::from_str(&text).unwrap();
    assert_eq!(back, progress);
}

#[test]
fn ecs_autosave_and_reload_restores_progress_and_echoes() {
    let dir = temp_save_dir("ecs_autosave");

    let build_app = |directory: std::path::PathBuf| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_resource::<PlayerModifiers>()
            .insert_resource(SaveSettings {
                directory,
                ..Default::default()
            })
            // CorePlugin es el dueño único de los mensajes de dominio.
            .add_plugins(CorePlugin)
            .add_plugins(SavePlugin);
        app
    };

    {
        let mut app = build_app(dir.clone());
        app.update();
        app.world_mut().write_message(DimensionCompleted {
            dimension: CurrentDimension::Dim04,
            success: true,
        });
        app.world_mut().write_message(EchoUnlocked {
            echo: EchoId::SlowTime,
        });
        app.update();
        app.update();

        let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
        assert!(current.dimension(DimensionId::Dim04).unwrap().completed);
        assert!(current.echoes.contains(EchoKey::SlowTime));
    }

    {
        let mut app = build_app(dir.clone());
        app.update();
        let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
        assert!(current.dimension(DimensionId::Dim04).unwrap().completed);
        assert!(current.echoes.contains(EchoKey::SlowTime));
        assert!(
            app.world().resource::<PlayerModifiers>().slow_time,
            "al recargar el save deben aplicarse los Ecos a PlayerModifiers"
        );
        let loaded = app.world().resource::<Messages<SaveLoaded>>();
        assert!(!loaded.is_empty());
    }

    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn empty_save_dir_leaves_current_save_none_until_saved() {
    use scar_core::messages::SaveAvailable;

    let dir = temp_save_dir("empty_until_saved");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .init_resource::<PlayerModifiers>()
        .insert_resource(SaveSettings {
            directory: dir.clone(),
            ..Default::default()
        })
        .add_plugins(CorePlugin)
        .add_plugins(SavePlugin);

    app.update();
    assert!(app.world().resource::<CurrentSave>().data.is_none());
    let initial: Vec<bool> = app
        .world_mut()
        .resource_mut::<Messages<SaveAvailable>>()
        .drain()
        .map(|msg| msg.available)
        .collect();
    assert_eq!(initial, vec![false]);

    app.world_mut().write_message(DimensionCompleted {
        dimension: CurrentDimension::Dim01,
        success: true,
    });
    app.update();
    app.update();

    assert!(app.world().resource::<CurrentSave>().data.is_some());
    let updated: Vec<bool> = app
        .world_mut()
        .resource_mut::<Messages<SaveAvailable>>()
        .drain()
        .map(|msg| msg.available)
        .collect();
    assert_eq!(updated, vec![true]);

    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn save_directory_depends_on_platform() {
    use scar_save::platform_save_directory;
    use std::path::PathBuf;

    let home = Some(PathBuf::from("/home/player"));
    let appdata = Some(PathBuf::from(r"C:\Users\player\AppData\Roaming"));
    let xdg = Some(PathBuf::from("/home/player/.local/share"));

    // Windows usa APPDATA.
    assert_eq!(
        platform_save_directory("windows", home.clone(), appdata, xdg.clone(), None),
        PathBuf::from(r"C:\Users\player\AppData\Roaming").join("ScarOfRealities/saves")
    );
    // macOS e iOS comparten Library/Application Support.
    for os in ["macos", "ios"] {
        assert_eq!(
            platform_save_directory(os, home.clone(), None, None, None),
            PathBuf::from("/home/player/Library/Application Support/ScarOfRealities/saves")
        );
    }
    // Linux respeta XDG.
    assert_eq!(
        platform_save_directory("linux", home.clone(), None, xdg, None),
        PathBuf::from("/home/player/.local/share/ScarOfRealities/saves")
    );
    // Android: el directorio inyectado por la app manda.
    assert_eq!(
        platform_save_directory(
            "android",
            home,
            None,
            None,
            Some(PathBuf::from("/data/user/0/com.scar/files"))
        ),
        PathBuf::from("/data/user/0/com.scar/files/saves")
    );
    // Sin variables de entorno no se inventa una ruta absoluta.
    assert_eq!(
        platform_save_directory("linux", None, None, None, None),
        PathBuf::from("./ScarOfRealities/saves")
    );
}

#[test]
fn v1_save_migrates_to_v2_without_losing_data() {
    let dir = temp_save_dir("migrate_v1_to_v2");
    std::fs::create_dir_all(&dir).unwrap();
    let v1_path = dir.join("slot_0.ron");
    let v1_text = r#"(
        schema_version: 1,
        player: (
            position: (12.5, -3.0, 44.25),
            last_dimension: Some(Dim07),
        ),
        echoes: (
            unlocked: [Dash, SlowTime, Glide],
        ),
        dimensions: [
            (
                dimension: Dim01,
                completed: true,
                times_completed: 2,
                best_time_seconds: Some(18.5),
                best_score: 420,
            ),
            (
                dimension: Dim07,
                completed: true,
                times_completed: 1,
                best_time_seconds: Some(95.0),
                best_score: 1200,
            ),
        ],
        playtime_seconds: 987.65,
    )"#;
    std::fs::write(&v1_path, v1_text).unwrap();

    let parsed = migrate_and_parse(v1_text).unwrap();
    assert_eq!(parsed.schema_version, CURRENT_SCHEMA);
    assert_eq!(parsed.player.position, [12.5, -3.0, 44.25]);
    assert_eq!(parsed.player.last_dimension, Some(DimensionId::Dim07));
    assert!(parsed.echoes.contains(EchoKey::Dash));
    assert!(parsed.echoes.contains(EchoKey::SlowTime));
    assert!(parsed.echoes.contains(EchoKey::Glide));
    assert_eq!(parsed.dimensions.len(), 2);
    assert_eq!(
        parsed.dimension(DimensionId::Dim01).unwrap().best_score,
        420
    );
    assert_eq!(
        parsed
            .dimension(DimensionId::Dim07)
            .unwrap()
            .best_time_seconds,
        Some(95.0)
    );
    assert_eq!(parsed.playtime_seconds, 987.65);
    assert_eq!(parsed.bindings, KeyBindings::default());

    let loaded_from_disk = read_save_from(&v1_path).unwrap().unwrap();
    assert_eq!(loaded_from_disk, parsed);

    // También debe cargarse limpiamente desde SavePlugin en ECS.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .init_resource::<PlayerModifiers>()
        .insert_resource(SaveSettings {
            directory: dir.clone(),
            ..Default::default()
        })
        .add_plugins(CorePlugin)
        .add_plugins(SavePlugin);
    app.update();

    let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
    assert_eq!(current, &parsed);
    assert_eq!(
        *app.world().resource::<KeyBindings>(),
        KeyBindings::default()
    );

    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn rebind_persists_in_save_and_restores_on_reload() {
    let dir = temp_save_dir("rebind_persist");

    let build_app = |directory: std::path::PathBuf| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<GamepadButton>>()
            .init_resource::<PlayerModifiers>()
            .insert_resource(SaveSettings {
                directory,
                ..Default::default()
            })
            .add_plugins(CorePlugin)
            .add_plugins(SavePlugin);
        app
    };

    {
        let mut app = build_app(dir.clone());
        app.update();
        {
            let mut bindings = app.world_mut().resource_mut::<KeyBindings>();
            bindings.rebind_key(PlayerAction::Shoot, KeyCode::KeyK);
            bindings.rebind_button(PlayerAction::Boost, GamepadButton::North);
        }
        app.update();

        let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
        assert_eq!(current.schema_version, CURRENT_SCHEMA);
        assert_eq!(
            current.bindings.keys_for(PlayerAction::Shoot),
            &[KeyCode::KeyK]
        );
        assert_eq!(
            current.bindings.buttons_for(PlayerAction::Boost),
            &[GamepadButton::North]
        );
    }

    {
        let mut app = build_app(dir.clone());
        app.update();
        {
            let bindings = app.world().resource::<KeyBindings>();
            assert_eq!(bindings.keys_for(PlayerAction::Shoot), &[KeyCode::KeyK]);
            assert_eq!(
                bindings.buttons_for(PlayerAction::Boost),
                &[GamepadButton::North]
            );
        }

        // Tras recargar, KeyK activa Shoot y Space ya no.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.update();
        assert!(
            !app.world()
                .resource::<PlayerActions>()
                .pressed(PlayerAction::Shoot)
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Space);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyK);
        app.update();
        assert!(
            app.world()
                .resource::<PlayerActions>()
                .pressed(PlayerAction::Shoot)
        );

        // Restaurar por defecto persiste al guardar de nuevo.
        app.world_mut()
            .resource_mut::<KeyBindings>()
            .reset_to_defaults();
        app.update();
    }

    {
        let mut app = build_app(dir.clone());
        app.update();
        assert_eq!(
            *app.world().resource::<KeyBindings>(),
            KeyBindings::default()
        );
    }

    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn language_persists_in_save_and_restores_on_reload() {
    let dir = temp_save_dir("language_persist");

    let build_app = |directory: std::path::PathBuf| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_resource::<PlayerModifiers>()
            // Language debe insertarse antes de CorePlugin: su inicialización
            // está guardada por `contains_resource`.
            .insert_resource(Language::Es)
            .insert_resource(SaveSettings {
                directory,
                ..Default::default()
            })
            .add_plugins(CorePlugin)
            .add_plugins(SavePlugin);
        app
    };

    {
        let mut app = build_app(dir.clone());
        app.update();
        assert!(app.world().resource::<CurrentSave>().data.is_none());

        *app.world_mut().resource_mut::<Language>() = Language::En;
        app.update();

        let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
        assert_eq!(current.schema_version, CURRENT_SCHEMA);
        assert_eq!(current.language, Language::En);
    }

    {
        let mut app = build_app(dir.clone());
        app.update();
        assert_eq!(*app.world().resource::<Language>(), Language::En);
        let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
        assert_eq!(current.language, Language::En);
    }

    std::fs::remove_dir_all(dir).ok();
}

/// DAT-02 de la auditoría: guardar una migration exige registrarla; este test
/// falla en compilación lógica si `CURRENT_SCHEMA` sube sin su migración.
#[test]
fn migrations_cover_every_version_step() {
    assert_eq!(
        scar_save::MIGRATIONS.len() as u32,
        CURRENT_SCHEMA - 1,
        "el esquema {CURRENT_SCHEMA} necesita una migración registrada en MIGRATIONS"
    );
}

#[test]
fn v3_save_migrates_to_v4_adding_default_audio() {
    let v3 = r#"(
        schema_version: 3,
        player: (position: (0.0, 0.0, 0.0), last_dimension: None),
        echoes: (unlocked: []),
        dimensions: [],
        playtime_seconds: 5.0,
        language: Es,
    )"#;
    let migrated = migrate_and_parse(v3).unwrap();
    assert_eq!(migrated.schema_version, 4);
    assert_eq!(migrated.language, Language::Es);
    assert_eq!(migrated.audio, AudioSave::default());
    assert!((migrated.audio.music_volume - 0.6).abs() < f32::EPSILON);
    assert!((migrated.audio.sfx_volume - 0.8).abs() < f32::EPSILON);
    assert!(!migrated.audio.muted);
}

/// Auditoría #3: los ajustes de audio ahora sí se persisten (schema 4).
#[test]
fn audio_settings_persist_in_save_and_restore() {
    let dir = temp_save_dir("audio_persist");
    let build_app = |directory: std::path::PathBuf| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_resource::<PlayerModifiers>()
            .insert_resource(SaveSettings {
                directory,
                ..Default::default()
            })
            .add_plugins(CorePlugin)
            .add_plugins(SavePlugin);
        app
    };

    {
        let mut app = build_app(dir.clone());
        app.update();
        app.world_mut()
            .write_message(scar_core::messages::AudioSettingsChanged {
                music_volume: 0.25,
                sfx_volume: 0.75,
                muted: true,
            });
        app.update();
        app.update();
        let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
        assert_eq!(current.audio.music_volume, 0.25);
        assert_eq!(current.audio.sfx_volume, 0.75);
        assert!(current.audio.muted);
    }

    {
        let mut app = build_app(dir.clone());
        app.update();
        let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
        assert_eq!(
            current.audio,
            AudioSave {
                music_volume: 0.25,
                sfx_volume: 0.75,
                muted: true,
            }
        );
    }

    std::fs::remove_dir_all(dir).ok();
}

/// SEC-02: un archivo anormalmente grande se rechaza sin leerse en memoria.
#[test]
fn oversized_save_is_rejected_without_reading() {
    let dir = temp_save_dir("too_large");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("slot_0.ron");
    std::fs::write(&path, "x".repeat(200)).unwrap();
    let err = read_save_from_with_limit(&path, 64).unwrap_err();
    assert!(matches!(
        err,
        SaveError::TooLarge {
            bytes: 200,
            max: 64
        }
    ));
    std::fs::remove_dir_all(dir).ok();
}

/// SEC-03: un save corrupto se conserva como `.corrupt-*` en vez de perderse.
#[test]
fn corrupt_save_is_quarantined_on_load() {
    let dir = temp_save_dir("quarantine");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("slot_0.ron");
    std::fs::write(&path, "esto no es ron {{{").unwrap();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .init_resource::<PlayerModifiers>()
        .insert_resource(SaveSettings {
            directory: dir.clone(),
            ..Default::default()
        })
        .add_plugins(CorePlugin)
        .add_plugins(SavePlugin);
    app.update();

    assert!(
        !path.exists(),
        "el archivo corrupto se renombró (ya no ocupa slot_0.ron)"
    );
    let kept_corrupt = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .any(|entry| entry.file_name().to_string_lossy().contains("corrupt"));
    assert!(
        kept_corrupt,
        "debe existir una copia .corrupt-* recuperable"
    );
    std::fs::remove_dir_all(dir).ok();
}

/// DAT-01: "Jugar" (partida nueva) respalda la partida anterior en `.bak`.
#[test]
fn new_game_backs_up_previous_save() {
    let dir = temp_save_dir("new_game_backup");
    std::fs::create_dir_all(&dir).unwrap();
    let settings = SaveSettings {
        directory: dir.clone(),
        ..Default::default()
    };
    let mut save = SaveData::default();
    save.dimension_mut(DimensionId::Dim01).completed = true;
    write_save(&settings, &save).unwrap();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .init_resource::<PlayerModifiers>()
        .insert_resource(SaveSettings {
            directory: dir.clone(),
            ..Default::default()
        })
        .add_plugins(CorePlugin)
        .add_plugins(SavePlugin);
    app.update();
    assert!(
        app.world().resource::<CurrentSave>().data.is_some(),
        "el save previo se cargó en memoria"
    );

    app.world_mut()
        .write_message(scar_core::messages::NewGameRequested);
    app.update();
    app.update();

    let bak_path = dir.join("slot_0.ron.bak");
    assert!(bak_path.exists(), "la partida anterior debe quedar en .bak");
    let backup = read_save_from(&bak_path).unwrap().unwrap();
    assert!(
        backup.dimension(DimensionId::Dim01).unwrap().completed,
        "el backup conserva el progreso viejo"
    );
    let current = app.world().resource::<CurrentSave>().data.as_ref().unwrap();
    assert!(
        !current
            .dimension(DimensionId::Dim01)
            .is_some_and(|p| p.completed),
        "la partida activa arranca vacía"
    );

    std::fs::remove_dir_all(dir).ok();
}

/// DAT-03: el autoguardado periódico reescribe el save en InGame sin eventos.
#[test]
fn autosave_rewrites_the_save_periodically_in_game() {
    let dir = temp_save_dir("autosave");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(100),
        ))
        .init_resource::<PlayerModifiers>()
        .insert_resource(SaveSettings {
            directory: dir.clone(),
            autosave_seconds: 0.3,
            ..Default::default()
        })
        .add_plugins(CorePlugin)
        .add_plugins(SavePlugin);
    app.update();

    // Un evento de dominio crea el save en memoria y en disco.
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::InGame);
    app.world_mut().write_message(DimensionCompleted {
        dimension: CurrentDimension::Dim01,
        success: true,
    });
    app.update();
    app.update();
    let slot = dir.join("slot_0.ron");
    assert!(slot.exists(), "el evento de dominio guardó el save");

    // Borramos el archivo: sólo el autoguardado periódico puede recrearlo.
    std::fs::remove_file(&slot).unwrap();
    for _ in 0..8 {
        app.update();
    }
    assert!(
        slot.exists(),
        "el autoguardado periódico debe reescribir el save en InGame"
    );

    std::fs::remove_dir_all(dir).ok();
}

/// RES-02: al salir del proceso se vuelca a disco lo que haya en memoria.
#[test]
fn app_exit_flushes_save_to_disk() {
    let dir = temp_save_dir("exit_flush");
    std::fs::create_dir_all(&dir).unwrap();
    let settings = SaveSettings {
        directory: dir.clone(),
        ..Default::default()
    };
    let save = SaveData {
        playtime_seconds: 5.0,
        ..Default::default()
    };
    write_save(&settings, &save).unwrap();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .init_resource::<PlayerModifiers>()
        .insert_resource(SaveSettings {
            directory: dir.clone(),
            ..Default::default()
        })
        .add_plugins(CorePlugin)
        .add_plugins(SavePlugin);
    app.update();

    // Cambio sólo en memoria (sin evento que dispare guardado) y borramos disco.
    app.world_mut()
        .resource_mut::<CurrentSave>()
        .data
        .as_mut()
        .unwrap()
        .playtime_seconds = 105.0;
    std::fs::remove_file(dir.join("slot_0.ron")).unwrap();

    app.world_mut().write_message(bevy::app::AppExit::Success);
    app.update();

    let flushed = read_save_from(&dir.join("slot_0.ron")).unwrap().unwrap();
    assert!(
        flushed.playtime_seconds >= 105.0,
        "el volcado al salir persistió el playtime en memoria"
    );

    std::fs::remove_dir_all(dir).ok();
}
