//! Sistema de localización `es`/`en` basado en claves estables y tablas RON.
//!
//! Reglas:
//! - Ningún texto visible en `scar_ui` se incrusta directamente: se consulta
//!   siempre por [`StringId`].
//! - Si falta una clave en inglés (o está vacía), la resolución cae al español.
//! - Si el idioma del sistema no puede detectarse o no está soportado, se usa
//!   español por defecto (`Language::Es`).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Idioma activo de la interfaz.
#[derive(
    Resource,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    Default,
)]
pub enum Language {
    #[default]
    Es,
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Es, Language::En];

    /// Siguiente idioma en ciclo para el selector de ajustes.
    pub const fn next(self) -> Self {
        match self {
            Language::Es => Language::En,
            Language::En => Language::Es,
        }
    }

    /// Código ISO corto del idioma.
    pub const fn code(self) -> &'static str {
        match self {
            Language::Es => "es",
            Language::En => "en",
        }
    }

    /// Clave del nombre legible del idioma en el catálogo.
    pub const fn name_string_id(self) -> StringId {
        match self {
            Language::Es => StringId::LanguageSpanish,
            Language::En => StringId::LanguageEnglish,
        }
    }
}

/// Clave estable de traducción compartida entre menús, ajustes, HUD y pausa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StringId {
    MainMenuTitle,
    MenuPlay,
    MenuContinue,
    MenuSettings,
    MenuQuit,
    SettingsTitle,
    SettingsMusic,
    SettingsSfx,
    SettingsMute,
    SettingsGraphics,
    SettingsLanguage,
    SettingsBack,
    SettingsFooterHint,
    ValueYes,
    ValueNo,
    QualityLow,
    QualityMedium,
    QualityHigh,
    LanguageSpanish,
    LanguageEnglish,
    PauseTitle,
    PauseResume,
    PauseReturnToMenu,
    PauseContinueHint,
    HudLocationHub,
    HudLocationDimension,
    HudShootingHint,
    HubControlsPrompt,
    DockPromptLocked,
    DockPromptReady,
    ToastDimensionCompleted,
    ToastDimensionAbandoned,
    ToastEchoUnlocked,
    EndingHeadline,
    EndingReturnPrompt,
    ToastSaveFailed,
    ConfirmNewGame,
    ResetControls,
    RebindCaptureHint,
    ActionMoveForward,
    ActionMoveBack,
    ActionMoveLeft,
    ActionMoveRight,
    ActionTurnLeft,
    ActionTurnRight,
    ActionShoot,
    ActionInteract,
    ActionBoost,
    ActionPause,
}

impl StringId {
    pub const ALL: [StringId; 49] = [
        StringId::MainMenuTitle,
        StringId::MenuPlay,
        StringId::MenuContinue,
        StringId::MenuSettings,
        StringId::MenuQuit,
        StringId::SettingsTitle,
        StringId::SettingsMusic,
        StringId::SettingsSfx,
        StringId::SettingsMute,
        StringId::SettingsGraphics,
        StringId::SettingsLanguage,
        StringId::SettingsBack,
        StringId::SettingsFooterHint,
        StringId::ValueYes,
        StringId::ValueNo,
        StringId::QualityLow,
        StringId::QualityMedium,
        StringId::QualityHigh,
        StringId::LanguageSpanish,
        StringId::LanguageEnglish,
        StringId::PauseTitle,
        StringId::PauseResume,
        StringId::PauseReturnToMenu,
        StringId::PauseContinueHint,
        StringId::HudLocationHub,
        StringId::HudLocationDimension,
        StringId::HudShootingHint,
        StringId::HubControlsPrompt,
        StringId::DockPromptLocked,
        StringId::DockPromptReady,
        StringId::ToastDimensionCompleted,
        StringId::ToastDimensionAbandoned,
        StringId::ToastEchoUnlocked,
        StringId::EndingHeadline,
        StringId::EndingReturnPrompt,
        StringId::ToastSaveFailed,
        StringId::ConfirmNewGame,
        StringId::ResetControls,
        StringId::RebindCaptureHint,
        StringId::ActionMoveForward,
        StringId::ActionMoveBack,
        StringId::ActionMoveLeft,
        StringId::ActionMoveRight,
        StringId::ActionTurnLeft,
        StringId::ActionTurnRight,
        StringId::ActionShoot,
        StringId::ActionInteract,
        StringId::ActionBoost,
        StringId::ActionPause,
    ];

    /// Respaldo estático en español si una tabla RON fallara o faltara una clave.
    const fn builtin_es(self) -> &'static str {
        match self {
            StringId::MainMenuTitle => "SCAR OF REALITIES",
            StringId::MenuPlay => "Jugar",
            StringId::MenuContinue => "Continuar",
            StringId::MenuSettings => "Ajustes",
            StringId::MenuQuit => "Salir",
            StringId::SettingsTitle => "AJUSTES",
            StringId::SettingsMusic => "Música",
            StringId::SettingsSfx => "Efectos",
            StringId::SettingsMute => "Silenciar",
            StringId::SettingsGraphics => "Gráficos",
            StringId::SettingsLanguage => "Idioma",
            StringId::SettingsBack => "Volver",
            StringId::SettingsFooterHint => {
                "Flechas: elegir y ajustar · Enter: confirmar/reasignar · Esc: cancelar/volver"
            }
            StringId::ValueYes => "Sí",
            StringId::ValueNo => "No",
            StringId::QualityLow => "Baja",
            StringId::QualityMedium => "Media",
            StringId::QualityHigh => "Alta",
            StringId::LanguageSpanish => "Español",
            StringId::LanguageEnglish => "Inglés",
            StringId::PauseTitle => "PAUSA",
            StringId::PauseResume => "Reanudar",
            StringId::PauseReturnToMenu => "Volver al menú",
            StringId::PauseContinueHint => "Esc para continuar",
            StringId::HudLocationHub => "Hub",
            StringId::HudLocationDimension => "Dimensión {dim}",
            StringId::HudShootingHint => " [disparando]",
            StringId::HubControlsPrompt => {
                "WASD mover  Q/E subir-bajar  Enter entrar a la dimensión"
            }
            StringId::DockPromptLocked => {
                "{dim} está en un anillo cerrado: completa 2 dimensiones del anillo anterior"
            }
            StringId::DockPromptReady => "Enter para entrar a {dim}",
            StringId::ToastDimensionCompleted => "¡Dimensión {dim} completada!",
            StringId::ToastDimensionAbandoned => "Dimensión {dim} abandonada",
            StringId::ToastEchoUnlocked => "Eco desbloqueado: {echo}",
            StringId::EndingHeadline => "Las diez realidades vuelven a latir",
            StringId::EndingReturnPrompt => "Enter para volver al menú",
            StringId::ToastSaveFailed => "No se pudo guardar la partida: {reason}",
            StringId::ConfirmNewGame => {
                "¿Sobrescribir la partida guardada? Enter confirma · Esc cancela"
            }
            StringId::ResetControls => "Restaurar por defecto",
            StringId::RebindCaptureHint => "[Pulsa tecla/botón · Esc cancela]",
            StringId::ActionMoveForward => "Avanzar",
            StringId::ActionMoveBack => "Retroceder",
            StringId::ActionMoveLeft => "Mover izquierda",
            StringId::ActionMoveRight => "Mover derecha",
            StringId::ActionTurnLeft => "Girar izquierda",
            StringId::ActionTurnRight => "Girar derecha",
            StringId::ActionShoot => "Disparar",
            StringId::ActionInteract => "Interactuar",
            StringId::ActionBoost => "Impulso",
            StringId::ActionPause => "Pausa",
        }
    }
}

/// Tabla RON oficial en español.
pub const ES_RON: &str = r#"{
    MainMenuTitle: "SCAR OF REALITIES",
    MenuPlay: "Jugar",
    MenuContinue: "Continuar",
    MenuSettings: "Ajustes",
    MenuQuit: "Salir",
    SettingsTitle: "AJUSTES",
    SettingsMusic: "Música",
    SettingsSfx: "Efectos",
    SettingsMute: "Silenciar",
    SettingsGraphics: "Gráficos",
    SettingsLanguage: "Idioma",
    SettingsBack: "Volver",
    SettingsFooterHint: "Flechas: elegir y ajustar · Enter: confirmar/reasignar · Esc: cancelar/volver",
    ValueYes: "Sí",
    ValueNo: "No",
    QualityLow: "Baja",
    QualityMedium: "Media",
    QualityHigh: "Alta",
    LanguageSpanish: "Español",
    LanguageEnglish: "Inglés",
    PauseTitle: "PAUSA",
    PauseResume: "Reanudar",
    PauseReturnToMenu: "Volver al menú",
    PauseContinueHint: "Esc para continuar",
    HudLocationHub: "Hub",
    HudLocationDimension: "Dimensión {dim}",
    HudShootingHint: " [disparando]",
    HubControlsPrompt: "WASD mover  Q/E subir-bajar  Enter entrar a la dimensión",
    DockPromptLocked: "{dim} está en un anillo cerrado: completa 2 dimensiones del anillo anterior",
    DockPromptReady: "Enter para entrar a {dim}",
    ToastDimensionCompleted: "¡Dimensión {dim} completada!",
    ToastDimensionAbandoned: "Dimensión {dim} abandonada",
    ToastEchoUnlocked: "Eco desbloqueado: {echo}",
    EndingHeadline: "Las diez realidades vuelven a latir",
    EndingReturnPrompt: "Enter para volver al menú",
    ToastSaveFailed: "No se pudo guardar la partida: {reason}",
    ConfirmNewGame: "¿Sobrescribir la partida guardada? Enter confirma · Esc cancela",
    ResetControls: "Restaurar por defecto",
    RebindCaptureHint: "[Pulsa tecla/botón · Esc cancela]",
    ActionMoveForward: "Avanzar",
    ActionMoveBack: "Retroceder",
    ActionMoveLeft: "Mover izquierda",
    ActionMoveRight: "Mover derecha",
    ActionTurnLeft: "Girar izquierda",
    ActionTurnRight: "Girar derecha",
    ActionShoot: "Disparar",
    ActionInteract: "Interactuar",
    ActionBoost: "Impulso",
    ActionPause: "Pausa",
}"#;

/// Tabla RON oficial en inglés.
pub const EN_RON: &str = r#"{
    MainMenuTitle: "SCAR OF REALITIES",
    MenuPlay: "Play",
    MenuContinue: "Continue",
    MenuSettings: "Settings",
    MenuQuit: "Quit",
    SettingsTitle: "SETTINGS",
    SettingsMusic: "Music",
    SettingsSfx: "SFX",
    SettingsMute: "Mute",
    SettingsGraphics: "Graphics",
    SettingsLanguage: "Language",
    SettingsBack: "Back",
    SettingsFooterHint: "Arrows: select and adjust · Enter: confirm/rebind · Esc: cancel/back",
    ValueYes: "Yes",
    ValueNo: "No",
    QualityLow: "Low",
    QualityMedium: "Medium",
    QualityHigh: "High",
    LanguageSpanish: "Spanish",
    LanguageEnglish: "English",
    PauseTitle: "PAUSED",
    PauseResume: "Resume",
    PauseReturnToMenu: "Return to menu",
    PauseContinueHint: "Press Esc to continue",
    HudLocationHub: "Hub",
    HudLocationDimension: "Dimension {dim}",
    HudShootingHint: " [shooting]",
    HubControlsPrompt: "WASD move  Q/E up-down  Enter enter dimension",
    DockPromptLocked: "{dim} is in a locked ring: complete 2 dimensions from the previous ring",
    DockPromptReady: "Press Enter to enter {dim}",
    ToastDimensionCompleted: "Dimension {dim} completed!",
    ToastDimensionAbandoned: "Dimension {dim} abandoned",
    ToastEchoUnlocked: "Echo unlocked: {echo}",
    EndingHeadline: "All ten realities beat once more",
    EndingReturnPrompt: "Press Enter to return to menu",
    ToastSaveFailed: "Could not save the game: {reason}",
    ConfirmNewGame: "Overwrite the saved game? Enter confirms · Esc cancels",
    ResetControls: "Restore defaults",
    RebindCaptureHint: "[Press key/button · Esc cancels]",
    ActionMoveForward: "Move forward",
    ActionMoveBack: "Move back",
    ActionMoveLeft: "Move left",
    ActionMoveRight: "Move right",
    ActionTurnLeft: "Turn left",
    ActionTurnRight: "Turn right",
    ActionShoot: "Shoot",
    ActionInteract: "Interact",
    ActionBoost: "Boost",
    ActionPause: "Pause",
}"#;

/// Errores recuperables al cargar o validar tablas de localización.
#[derive(Debug, thiserror::Error)]
pub enum LocalizationError {
    #[error("tabla RON inválida ({lang:?}): {reason}")]
    InvalidRon { lang: Language, reason: String },
}

/// Catálogo completo de traducciones con respaldo al español.
#[derive(Debug, Clone)]
pub struct TranslationCatalog {
    es: BTreeMap<StringId, String>,
    en: BTreeMap<StringId, String>,
}

impl TranslationCatalog {
    /// Construye el catálogo deserializando ambas tablas RON.
    pub fn from_ron(es_ron: &str, en_ron: &str) -> Result<Self, LocalizationError> {
        let es: BTreeMap<StringId, String> =
            ron::from_str(es_ron).map_err(|error| LocalizationError::InvalidRon {
                lang: Language::Es,
                reason: error.to_string(),
            })?;
        let en: BTreeMap<StringId, String> =
            ron::from_str(en_ron).map_err(|error| LocalizationError::InvalidRon {
                lang: Language::En,
                reason: error.to_string(),
            })?;
        Ok(Self { es, en })
    }

    /// Catálogo de emergencia en español construido desde constantes en memoria.
    pub fn builtin_fallback() -> Self {
        let mut es = BTreeMap::new();
        for id in StringId::ALL {
            es.insert(id, id.builtin_es().to_string());
        }
        Self {
            es,
            en: BTreeMap::new(),
        }
    }

    /// Indica si la tabla explícita de `lang` contiene una traducción no vacía para `id`.
    pub fn contains(&self, lang: Language, id: StringId) -> bool {
        let table = match lang {
            Language::Es => &self.es,
            Language::En => &self.en,
        };
        table.get(&id).is_some_and(|text| !text.is_empty())
    }

    /// Devuelve el texto traducido para `lang`, cayendo al español si falta la clave.
    pub fn get(&self, lang: Language, id: StringId) -> &str {
        if lang == Language::En
            && let Some(text) = self.en.get(&id)
            && !text.is_empty()
        {
            return text.as_str();
        }
        if let Some(text) = self.es.get(&id)
            && !text.is_empty()
        {
            return text.as_str();
        }
        id.builtin_es()
    }

    /// Formatea una clave sustituyendo marcadores `{clave}` por los argumentos dados.
    pub fn format(&self, lang: Language, id: StringId, args: &[(&str, &str)]) -> String {
        let mut output = self.get(lang, id).to_string();
        for (key, value) in args {
            let placeholder = format!("{{{key}}}");
            output = output.replace(&placeholder, value);
        }
        output
    }
}

static CATALOG: OnceLock<TranslationCatalog> = OnceLock::new();
static OS_LANGUAGE: OnceLock<Option<Language>> = OnceLock::new();

/// Catálogo global inicializado una sola vez desde las tablas RON embebidas.
pub fn catalog() -> &'static TranslationCatalog {
    CATALOG.get_or_init(|| {
        TranslationCatalog::from_ron(ES_RON, EN_RON)
            .unwrap_or_else(|_| TranslationCatalog::builtin_fallback())
    })
}

/// Traduce una clave fija al idioma activo (con fallback al español).
pub fn tr(lang: Language, id: StringId) -> &'static str {
    catalog().get(lang, id)
}

/// Traduce y formatea una clave con parámetros `{nombre}`.
pub fn tr_args(lang: Language, id: StringId, args: &[(&str, &str)]) -> String {
    catalog().format(lang, id, args)
}

/// Interpreta una etiqueta de locale (BCP-47, POSIX o lista `LANGUAGE` separada por `:`).
pub fn parse_locale_tag(raw: &str) -> Option<Language> {
    if raw.contains(':') {
        return raw.split(':').find_map(parse_locale_tag);
    }
    let cleaned = raw
        .trim()
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if cleaned.is_empty() || matches!(cleaned.as_str(), "c" | "posix") {
        return None;
    }
    let primary = cleaned.split(['_', '-']).next().unwrap_or("");
    match primary {
        "es" | "spa" | "spanish" | "castellano" => Some(Language::Es),
        "en" | "eng" | "english" => Some(Language::En),
        _ => None,
    }
}

/// Detecta el idioma preferido evaluando variables de entorno en orden de prioridad.
pub fn detect_language_from_env(vars: &[(&str, Option<&str>)]) -> Option<Language> {
    const PRIORITY: [&str; 5] = ["SCAR_LANG", "LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"];
    for target in PRIORITY {
        if let Some(value) = vars
            .iter()
            .find_map(|(key, value)| (*key == target).then_some(*value).flatten())
            && let Some(lang) = parse_locale_tag(value)
        {
            return Some(lang);
        }
    }
    None
}

fn detect_os_language_fallback() -> Option<Language> {
    *OS_LANGUAGE.get_or_init(|| {
        #[cfg(target_os = "windows")]
        {
            let output = std::process::Command::new("reg")
                .args([
                    "query",
                    r"HKCU\Control Panel\International",
                    "/v",
                    "LocaleName",
                ])
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            let stdout = String::from_utf8_lossy(&output.stdout);
            stdout
                .lines()
                .find(|line| line.contains("LocaleName"))
                .and_then(|line| line.split_whitespace().last())
                .and_then(parse_locale_tag)
        }
        #[cfg(target_os = "macos")]
        {
            let output = std::process::Command::new("defaults")
                .args(["read", "-g", "AppleLocale"])
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            let stdout = String::from_utf8_lossy(&output.stdout);
            parse_locale_tag(&stdout)
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            None
        }
    })
}

/// Detecta el idioma del sistema (variables de entorno -> respaldo del SO -> español).
pub fn detect_system_language() -> Language {
    let scar_lang = std::env::var("SCAR_LANG").ok();
    let lc_all = std::env::var("LC_ALL").ok();
    let lc_messages = std::env::var("LC_MESSAGES").ok();
    let language = std::env::var("LANGUAGE").ok();
    let lang = std::env::var("LANG").ok();
    let vars = [
        ("SCAR_LANG", scar_lang.as_deref()),
        ("LC_ALL", lc_all.as_deref()),
        ("LC_MESSAGES", lc_messages.as_deref()),
        ("LANGUAGE", language.as_deref()),
        ("LANG", lang.as_deref()),
    ];
    detect_language_from_env(&vars)
        .or_else(detect_os_language_fallback)
        .unwrap_or(Language::Es)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_id_exists_in_both_es_and_en_tables() {
        let catalog = TranslationCatalog::from_ron(ES_RON, EN_RON)
            .expect("las tablas embebidas es/en deben ser RON válido");
        for id in StringId::ALL {
            assert!(
                catalog.contains(Language::Es, id),
                "falta clave {id:?} en ES_RON"
            );
            assert!(
                catalog.contains(Language::En, id),
                "falta clave {id:?} en EN_RON"
            );
        }
    }

    #[test]
    fn missing_key_in_english_falls_back_to_spanish() {
        let partial_en = r#"{
            MainMenuTitle: "SCAR OF REALITIES",
            SettingsTitle: "SETTINGS",
        }"#;
        let catalog =
            TranslationCatalog::from_ron(ES_RON, partial_en).expect("tabla parcial válida");

        assert!(catalog.contains(Language::En, StringId::SettingsTitle));
        assert!(!catalog.contains(Language::En, StringId::MenuPlay));
        assert!(!catalog.contains(Language::En, StringId::DockPromptLocked));

        assert_eq!(
            catalog.get(Language::En, StringId::SettingsTitle),
            "SETTINGS"
        );
        assert_eq!(catalog.get(Language::En, StringId::MenuPlay), "Jugar");
        assert_eq!(
            catalog.format(
                Language::En,
                StringId::DockPromptLocked,
                &[("dim", "Dim08")]
            ),
            "Dim08 está en un anillo cerrado: completa 2 dimensiones del anillo anterior"
        );
    }

    #[test]
    fn locale_detection_handles_env_tags_and_defaults_to_spanish() {
        assert_eq!(parse_locale_tag("es_ES.UTF-8"), Some(Language::Es));
        assert_eq!(parse_locale_tag("es-MX"), Some(Language::Es));
        assert_eq!(parse_locale_tag("en_US.UTF-8"), Some(Language::En));
        assert_eq!(parse_locale_tag("en-GB"), Some(Language::En));
        assert_eq!(parse_locale_tag("fr:en_US:es"), Some(Language::En));
        assert_eq!(parse_locale_tag("C.UTF-8"), None);
        assert_eq!(parse_locale_tag("POSIX"), None);
        assert_eq!(parse_locale_tag("de_DE.UTF-8"), None);

        let vars = [
            ("SCAR_LANG", Some("es_ES")),
            ("LC_ALL", Some("en_US.UTF-8")),
            ("LANG", Some("en_GB.UTF-8")),
        ];
        assert_eq!(detect_language_from_env(&vars), Some(Language::Es));

        let unsupported = [("LC_ALL", Some("C.UTF-8")), ("LANG", Some("ja_JP.UTF-8"))];
        assert_eq!(detect_language_from_env(&unsupported), None);
    }
}
