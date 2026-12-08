//! Guardado versionado con migraciones. RON como formato por defecto.
//!
//! Reglas:
//! - El save es datos puros (`SaveData`) serializables: nunca se guardan entidades
//!   ni handles de Bevy.
//! - Cada cambio de esquema sube `CURRENT_SCHEMA` y añade una migración en
//!   [`MIGRATIONS`]; un save viejo se migra en cadena hasta la versión actual.
//! - Un save corrupto o de una versión futura NO tumba el juego: se devuelve
//!   `SaveError` y la app continúa con un save vacío (decisión del llamador).
//! - Escritura atómica: se escribe a `.tmp` y se renombra, para no dejar el save
//!   a medias si el juego se cierra durante el guardado.

use bevy::prelude::*;
use scar_core::input::KeyBindings;
use scar_core::localization::{Language, detect_system_language};
use scar_core::messages::{
    DimensionCompleted, DimensionFailed, EchoUnlocked, PlayerModifiers, SaveAvailable,
};
use scar_core::states::AppState;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

pub mod data;

pub use data::{CURRENT_SCHEMA, DimensionProgress, EchoKey, EchoSet, PlayerState, SaveData};

/// Errores de guardado: recuperables, nunca panic.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("error de E/S en {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("save corrupto (no es RON válido): {0}")]
    Corrupt(String),
    #[error("save de una versión futura ({found}) frente a {current}; no se migra hacia atrás")]
    FutureVersion { found: u32, current: u32 },
    #[error("falta la migración de la versión {0} a la {1}")]
    MissingMigration(u32, u32),
}

/// Migración de save: recibe el texto de la versión `n` y devuelve el de `n + 1`.
///
/// Opera sobre el texto (no sobre `ron::Value`) porque `ron::Value` no conserva
/// los nombres de variantes de enum y corrompería saves con enums.
pub type Migration = fn(&str) -> Result<String, SaveError>;

/// Forma congelada de un save en esquema 1 para migrarlo sin perder datos.
#[derive(Default, Deserialize)]
#[serde(default)]
struct SaveDataV1 {
    player: PlayerState,
    echoes: EchoSet,
    dimensions: Vec<DimensionProgress>,
    playtime_seconds: f64,
    bindings: KeyBindings,
    language: Language,
}

/// Migración del esquema 1 al esquema 2: añade `bindings` con controles por defecto.
pub fn migrate_1_to_2(text: &str) -> Result<String, SaveError> {
    let old: SaveDataV1 =
        ron::from_str(text).map_err(|error| SaveError::Corrupt(error.to_string()))?;
    let upgraded = SaveData {
        schema_version: 2,
        player: old.player,
        echoes: old.echoes,
        dimensions: old.dimensions,
        playtime_seconds: old.playtime_seconds,
        bindings: old.bindings,
        language: old.language,
    };
    ron::ser::to_string_pretty(&upgraded, ron::ser::PrettyConfig::default())
        .map_err(|error| SaveError::Corrupt(error.to_string()))
}

/// Forma congelada de un save en esquema 2 (antes del idioma) para migrarlo.
#[derive(Default, Deserialize)]
#[serde(default)]
struct SaveDataV2 {
    player: PlayerState,
    echoes: EchoSet,
    dimensions: Vec<DimensionProgress>,
    playtime_seconds: f64,
    bindings: KeyBindings,
}

/// Migración del esquema 2 al 3: añade `language` (por defecto español).
pub fn migrate_2_to_3(text: &str) -> Result<String, SaveError> {
    let old: SaveDataV2 =
        ron::from_str(text).map_err(|error| SaveError::Corrupt(error.to_string()))?;
    let upgraded = SaveData {
        schema_version: 3,
        player: old.player,
        echoes: old.echoes,
        dimensions: old.dimensions,
        playtime_seconds: old.playtime_seconds,
        bindings: old.bindings,
        language: Language::Es,
    };
    ron::ser::to_string_pretty(&upgraded, ron::ser::PrettyConfig::default())
        .map_err(|error| SaveError::Corrupt(error.to_string()))
}

/// Migraciones registradas: índice `i` migra de la versión `i + 1` a la `i + 2`.
pub const MIGRATIONS: &[Migration] = &[migrate_1_to_2, migrate_2_to_3];

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Language>() {
            app.insert_resource(detect_system_language());
        }
        app.init_resource::<SaveSettings>()
            .init_resource::<CurrentSave>()
            .init_resource::<KeyBindings>()
            .init_resource::<SyncedKeyBindings>()
            .init_resource::<SyncedLanguage>()
            .add_message::<SaveRequested>()
            .add_message::<SaveLoaded>()
            .add_message::<SaveAvailable>()
            .add_message::<DimensionCompleted>()
            .add_message::<EchoUnlocked>()
            .add_message::<DimensionFailed>()
            .add_message::<scar_core::messages::NewGameRequested>()
            .add_systems(Startup, load_save_on_startup)
            .add_systems(OnEnter(AppState::Menu), publish_save_available_on_menu)
            .add_systems(
                Update,
                (
                    handle_new_game_request,
                    track_game_events_for_save,
                    handle_save_requests,
                    handle_load_requests,
                    publish_save_available_on_change,
                )
                    .chain(),
            );
    }
}

/// Configuración de guardado y ranura activa.
#[derive(Resource, Debug, Clone)]
pub struct SaveSettings {
    pub slot: u8,
    pub schema_version: u32,
    pub autosave_seconds: f32,
    pub directory: PathBuf,
    /// Permite desactivar la escritura en disco (p. ej. en tests sin E/S).
    pub enabled: bool,
}

impl Default for SaveSettings {
    fn default() -> Self {
        Self {
            slot: 0,
            schema_version: CURRENT_SCHEMA,
            autosave_seconds: 60.0,
            directory: default_save_directory(),
            enabled: true,
        }
    }
}

/// Directorio de saves por SO (junto al ejecutable si no hay carpeta de usuario).
///
/// En móvil las rutas son distintas: iOS vive en un sandbox con `HOME` válido
/// (`Library/Application Support`), y Android no garantiza `HOME`: la entrada
/// de la app debe inyectar `SCAR_DATA_DIR`. Sin ella se usa el directorio actual.
pub fn default_save_directory() -> PathBuf {
    platform_save_directory(
        std::env::consts::OS,
        std::env::var_os("HOME").map(PathBuf::from),
        std::env::var_os("APPDATA").map(PathBuf::from),
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        std::env::var_os("SCAR_DATA_DIR").map(PathBuf::from),
    )
}

/// Cálculo puro del directorio por plataforma (testeable en cualquier SO).
pub fn platform_save_directory(
    os: &str,
    home: Option<PathBuf>,
    appdata: Option<PathBuf>,
    xdg_data_home: Option<PathBuf>,
    data_dir_override: Option<PathBuf>,
) -> PathBuf {
    // Móvil y cualquier plataforma con directorio inyectado mandan.
    if let Some(dir) = data_dir_override {
        return dir.join("saves");
    }
    let base = match os {
        "windows" => appdata,
        "macos" | "ios" => home.map(|home| home.join("Library/Application Support")),
        "android" => home, // último recurso: el sandbox de la app
        _ => xdg_data_home.or_else(|| home.map(|home| home.join(".local/share"))),
    };
    base.unwrap_or_else(|| PathBuf::from("."))
        .join("ScarOfRealities")
        .join("saves")
}

impl SaveSettings {
    /// Ruta del save del slot actual.
    pub fn save_path(&self) -> PathBuf {
        self.directory.join(format!("slot_{}.ron", self.slot))
    }
}

/// Pide guardar el estado actual del juego (lo escribe el dueño de los datos).
#[derive(Message, Debug, Clone)]
pub struct SaveRequested(pub SaveData);

/// Resultado de una carga.
#[derive(Message, Debug, Clone)]
pub enum SaveLoaded {
    Ok(SaveData),
    Empty,
    Failed(String),
}

/// Estado vivo del save que otros crates pueden leer.
#[derive(Resource, Debug, Default)]
pub struct CurrentSave {
    pub data: Option<SaveData>,
}

/// Última versión de [`KeyBindings`] sincronizada con disco o carga inicial.
#[derive(Resource, Debug, Clone, Default)]
struct SyncedKeyBindings(KeyBindings);

/// Último idioma sincronizado con disco o carga inicial.
#[derive(Resource, Debug, Clone, Copy, Default)]
struct SyncedLanguage(Language);

/// Serializa un save a RON.
pub fn to_ron(data: &SaveData) -> Result<String, SaveError> {
    ron::ser::to_string_pretty(data, ron::ser::PrettyConfig::default())
        .map_err(|error| SaveError::Corrupt(error.to_string()))
}

/// Escribe el save de forma atómica (tmp + rename).
pub fn write_save(settings: &SaveSettings, data: &SaveData) -> Result<PathBuf, SaveError> {
    let path = settings.save_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| SaveError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let text = to_ron(data)?;
    let tmp = path.with_extension("ron.tmp");
    fs::write(&tmp, text).map_err(|source| SaveError::Io {
        path: tmp.clone(),
        source,
    })?;
    fs::rename(&tmp, &path).map_err(|source| SaveError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Lee y migra un save. `Ok(None)` si el archivo no existe.
pub fn read_save(settings: &SaveSettings) -> Result<Option<SaveData>, SaveError> {
    read_save_from(&settings.save_path())
}

/// Lee y migra un save de una ruta concreta (testeable sin sistema de archivos global).
pub fn read_save_from(path: &Path) -> Result<Option<SaveData>, SaveError> {
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(path).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    migrate_and_parse(&text).map(Some)
}

/// Sonda tolerante: solo lee `schema_version` e ignora el resto de campos.
///
/// RON deserializa el resto del struct por nombre, así que los campos que
/// falten o sobren no importan aquí.
#[derive(Deserialize)]
struct VersionProbe {
    #[serde(default)]
    schema_version: u32,
}

/// Versión de un save: la declarada o, si no hay, la primera versionada.
pub fn save_version(text: &str) -> Result<u32, SaveError> {
    let probe: VersionProbe =
        ron::from_str(text).map_err(|error| SaveError::Corrupt(error.to_string()))?;
    Ok(if probe.schema_version == 0 {
        1
    } else {
        probe.schema_version
    })
}

/// Aplica migraciones en cadena y deserializa al esquema actual.
pub fn migrate_and_parse(text: &str) -> Result<SaveData, SaveError> {
    migrate_and_parse_with(text, CURRENT_SCHEMA, MIGRATIONS)
}

/// Aplica una cadena explícita de migraciones hasta `current_schema`.
pub fn migrate_and_parse_with(
    text: &str,
    current_schema: u32,
    migrations: &[Migration],
) -> Result<SaveData, SaveError> {
    let found = save_version(text)?;
    if found > current_schema {
        return Err(SaveError::FutureVersion {
            found,
            current: current_schema,
        });
    }

    let mut text = text.to_owned();
    let mut version = found;
    while version < current_schema {
        let migration = migrations
            .get(version as usize - 1)
            .ok_or(SaveError::MissingMigration(version, version + 1))?;
        text = migration(&text)?;
        version += 1;
    }

    let mut data: SaveData =
        ron::from_str(&text).map_err(|error| SaveError::Corrupt(error.to_string()))?;
    // Se normaliza la versión al esquema actual tras migrar.
    data.schema_version = current_schema;
    Ok(data)
}

fn empty_save() -> SaveData {
    SaveData {
        schema_version: CURRENT_SCHEMA,
        ..default()
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct LoadSaveParams<'w> {
    settings: Res<'w, SaveSettings>,
    current: ResMut<'w, CurrentSave>,
    modifiers: Option<ResMut<'w, PlayerModifiers>>,
    key_bindings: Option<ResMut<'w, KeyBindings>>,
    synced_bindings: ResMut<'w, SyncedKeyBindings>,
    language: Option<ResMut<'w, Language>>,
    synced_language: ResMut<'w, SyncedLanguage>,
    loaded: MessageWriter<'w, SaveLoaded>,
}

fn apply_loaded_save(params: &mut LoadSaveParams, reset_on_empty: bool) {
    if !params.settings.enabled {
        if let Some(kb) = params.key_bindings.as_deref() {
            params.synced_bindings.0 = kb.clone();
        }
        if let Some(lang) = params.language.as_deref() {
            params.synced_language.0 = *lang;
        }
        params.current.data = None;
        params.loaded.write(SaveLoaded::Empty);
        return;
    }
    match read_save(&params.settings) {
        Ok(Some(data)) => {
            if let Some(mods) = params.modifiers.as_deref_mut() {
                // Reinicia antes de aplicar: al cambiar de ranura los Ecos de la
                // anterior no deben seguir activos.
                *mods = PlayerModifiers::default();
                for echo in data.echoes.iter_ids() {
                    mods.apply(echo);
                }
            }
            if let Some(kb) = params.key_bindings.as_deref_mut() {
                *kb = data.bindings.clone();
            }
            params.synced_bindings.0 = data.bindings.clone();
            if let Some(lang) = params.language.as_deref_mut() {
                *lang = data.language;
            }
            params.synced_language.0 = data.language;
            params.current.data = Some(data.clone());
            params.loaded.write(SaveLoaded::Ok(data));
        }
        Ok(None) => {
            if reset_on_empty {
                if let Some(mods) = params.modifiers.as_deref_mut() {
                    *mods = PlayerModifiers::default();
                }
                let defaults = KeyBindings::default();
                if let Some(kb) = params.key_bindings.as_deref_mut() {
                    *kb = defaults.clone();
                }
                params.synced_bindings.0 = defaults;
                if let Some(lang) = params.language.as_deref_mut() {
                    *lang = Language::Es;
                }
                params.synced_language.0 = Language::Es;
            } else {
                if let Some(kb) = params.key_bindings.as_deref() {
                    params.synced_bindings.0 = kb.clone();
                }
                if let Some(lang) = params.language.as_deref() {
                    params.synced_language.0 = *lang;
                }
            }
            params.current.data = None;
            params.loaded.write(SaveLoaded::Empty);
        }
        Err(error) => {
            // Un save roto no tumba el juego.
            tracing::error!("save no cargado: {error}");
            if reset_on_empty {
                if let Some(mods) = params.modifiers.as_deref_mut() {
                    *mods = PlayerModifiers::default();
                }
                let defaults = KeyBindings::default();
                if let Some(kb) = params.key_bindings.as_deref_mut() {
                    *kb = defaults.clone();
                }
                params.synced_bindings.0 = defaults;
                if let Some(lang) = params.language.as_deref_mut() {
                    *lang = Language::Es;
                }
                params.synced_language.0 = Language::Es;
            } else {
                if let Some(kb) = params.key_bindings.as_deref() {
                    params.synced_bindings.0 = kb.clone();
                }
                if let Some(lang) = params.language.as_deref() {
                    params.synced_language.0 = *lang;
                }
            }
            params.current.data = None;
            params.loaded.write(SaveLoaded::Failed(error.to_string()));
        }
    }
}

fn load_save_on_startup(mut params: LoadSaveParams) {
    apply_loaded_save(&mut params, false);
}

#[derive(bevy::ecs::system::SystemParam)]
struct TrackSaveEventsParams<'w, 's> {
    completed: MessageReader<'w, 's, DimensionCompleted>,
    unlocked: MessageReader<'w, 's, EchoUnlocked>,
    failed: MessageReader<'w, 's, DimensionFailed>,
    time: Option<Res<'w, Time>>,
    app_state: Option<Res<'w, State<AppState>>>,
    key_bindings: Option<Res<'w, KeyBindings>>,
    synced_bindings: ResMut<'w, SyncedKeyBindings>,
    language: Option<Res<'w, Language>>,
    synced_language: ResMut<'w, SyncedLanguage>,
    current: ResMut<'w, CurrentSave>,
    requests: MessageWriter<'w, SaveRequested>,
}

/// Empezar partida nueva reinicia el save y los Ecos activos.
fn handle_new_game_request(
    mut requests: MessageReader<scar_core::messages::NewGameRequested>,
    mut modifiers: Option<ResMut<PlayerModifiers>>,
    mut requested: MessageWriter<SaveRequested>,
) {
    if requests.read().count() == 0 {
        return;
    }
    if let Some(mods) = modifiers.as_deref_mut() {
        *mods = PlayerModifiers::default();
    }
    // Se pide un save vacío: sobrescribe el archivo de la partida anterior.
    requested.write(SaveRequested(empty_save()));
}

fn track_game_events_for_save(mut params: TrackSaveEventsParams) {
    if let Some(time) = params.time
        && params
            .app_state
            .as_ref()
            .is_some_and(|state| *state.get() == AppState::InGame)
        && let Some(data) = params.current.data.as_mut()
    {
        data.playtime_seconds += time.delta_secs_f64();
    }

    let completed_events: Vec<DimensionCompleted> = params.completed.read().cloned().collect();
    let unlocked_events: Vec<EchoUnlocked> = params.unlocked.read().cloned().collect();
    let has_failed = !params.failed.is_empty();
    for _ in params.failed.read() {}
    let bindings_changed = params
        .key_bindings
        .as_deref()
        .is_some_and(|kb| *kb != params.synced_bindings.0);
    let language_changed = params
        .language
        .as_deref()
        .is_some_and(|lang| *lang != params.synced_language.0);

    if completed_events.is_empty()
        && unlocked_events.is_empty()
        && !has_failed
        && !bindings_changed
        && !language_changed
    {
        return;
    }

    let data = params.current.data.get_or_insert_with(empty_save);
    let mut dirty = has_failed || bindings_changed || language_changed;

    if let Some(kb) = params.key_bindings.as_deref() {
        data.bindings = kb.clone();
        params.synced_bindings.0 = kb.clone();
    }
    if let Some(lang) = params.language.as_deref() {
        data.language = *lang;
        params.synced_language.0 = *lang;
    }

    for done in completed_events {
        let dim_id = done.dimension.id();
        data.player.last_dimension = Some(dim_id);
        if done.success {
            let progress = data.dimension_mut(dim_id);
            progress.completed = true;
            progress.times_completed += 1;
        }
        dirty = true;
    }

    for echo in unlocked_events {
        if data.echoes.unlock(echo.echo) {
            dirty = true;
        }
    }

    if dirty {
        params.requests.write(SaveRequested(data.clone()));
    }
}

fn handle_save_requests(
    mut requests: MessageReader<SaveRequested>,
    settings: Res<SaveSettings>,
    mut current: ResMut<CurrentSave>,
    mut synced_bindings: ResMut<SyncedKeyBindings>,
    mut synced_language: ResMut<SyncedLanguage>,
) {
    for request in requests.read() {
        current.data = Some(request.0.clone());
        synced_bindings.0 = request.0.bindings.clone();
        synced_language.0 = request.0.language;
        if !settings.enabled {
            continue;
        }
        match write_save(&settings, &request.0) {
            Ok(path) => {
                tracing::info!("save escrito en {}", path.display());
            }
            Err(error) => tracing::error!("no se pudo guardar: {error}"),
        }
    }
}

fn handle_load_requests(mut initialized: Local<bool>, mut params: LoadSaveParams) {
    // En el primer frame, `Startup` ya cargó el save; evitar doble lectura.
    if !*initialized {
        *initialized = true;
        return;
    }
    if !params.settings.is_changed() {
        return;
    }
    apply_loaded_save(&mut params, true);
}

fn publish_save_available_on_menu(
    current: Res<CurrentSave>,
    mut writer: MessageWriter<SaveAvailable>,
) {
    writer.write(SaveAvailable {
        available: current.data.is_some(),
    });
}

fn publish_save_available_on_change(
    mut last_available: Local<Option<bool>>,
    current: Res<CurrentSave>,
    mut writer: MessageWriter<SaveAvailable>,
) {
    let available = current.data.is_some();
    if *last_available != Some(available) {
        *last_available = Some(available);
        writer.write(SaveAvailable { available });
    }
}
