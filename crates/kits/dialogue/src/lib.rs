//! Kit reutilizable de diálogo y narración: guiones en RON, opciones y avance por acciones.
//!
//! Un kit no conoce dimensiones concretas ni la UI: expone datos puros
//! ([`DialogueScript`], [`DialogueState`]), el mensaje [`DialogueFinished`] y
//! el plugin [`DialogueKitPlugin`]. Depende solo de `scar_core`.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::states::InGameState;
use serde::{Deserialize, Serialize};

const BIT_PREV: u8 = 1 << 0;
const BIT_NEXT: u8 = 1 << 1;
const BIT_INTERACT: u8 = 1 << 2;

/// Conjunto ordenado de sistemas del kit de diálogo.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DialogueSystems;

/// Opción seleccionable dentro de una línea de diálogo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueOption {
    /// Texto visible de la opción.
    pub label: String,
    /// Índice de línea destino; `None` avanza a la línea inmediatamente siguiente.
    #[serde(default)]
    pub next_line: Option<usize>,
}

impl DialogueOption {
    /// Crea una opción que avanza a la siguiente línea al confirmarse.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            next_line: None,
        }
    }

    /// Crea una opción que salta a un índice de línea concreto.
    pub fn goto(label: impl Into<String>, next_line: usize) -> Self {
        Self {
            label: label.into(),
            next_line: Some(next_line),
        }
    }
}

/// Una línea de diálogo con hablante, cuerpo de texto y opciones opcionales.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueLine {
    /// Nombre del hablante mostrado en pantalla.
    pub speaker: String,
    /// Texto narrativo de la línea.
    pub text: String,
    /// Opciones elegibles en esta línea (vacío para diálogo lineal).
    #[serde(default)]
    pub options: Vec<DialogueOption>,
}

impl DialogueLine {
    /// Crea una línea lineal sin opciones.
    pub fn new(speaker: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            speaker: speaker.into(),
            text: text.into(),
            options: Vec::new(),
        }
    }

    /// Crea una línea con una lista de opciones seleccionables.
    pub fn with_options(
        speaker: impl Into<String>,
        text: impl Into<String>,
        options: Vec<DialogueOption>,
    ) -> Self {
        Self {
            speaker: speaker.into(),
            text: text.into(),
            options,
        }
    }
}

/// Errores posibles al leer, deserializar o validar un guion de diálogo.
#[derive(Debug, thiserror::Error)]
pub enum DialogueError {
    /// Error de entrada/salida al leer el archivo RON desde disco.
    #[error("no se pudo leer el archivo de diálogo: {0}")]
    Io(#[from] std::io::Error),
    /// Error de sintaxis o estructura al deserializar RON.
    #[error("no se pudo interpretar el RON de diálogo: {0}")]
    Ron(#[from] ron::error::SpannedError),
    /// El identificador del guion está vacío.
    #[error("el identificador del guion de diálogo no puede estar vacío")]
    EmptyId,
    /// El guion no contiene ninguna línea.
    #[error("el guion de diálogo no contiene líneas")]
    EmptyScript,
    /// Una línea tiene hablante o texto vacío.
    #[error("la línea {index} del diálogo tiene hablante o texto vacío")]
    EmptyLine { index: usize },
    /// Una opción tiene etiqueta vacía.
    #[error("la opción {option} de la línea {line} tiene etiqueta vacía")]
    EmptyOption { line: usize, option: usize },
    /// Una opción apunta a una línea fuera del rango válido `0..=len`.
    #[error("la opción {option} de la línea {line} apunta a {target} (máximo {len})")]
    InvalidNextLine {
        line: usize,
        option: usize,
        target: usize,
        len: usize,
    },
}

/// Guion completo de un diálogo (datos puros, serializables en RON).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueScript {
    /// Identificador estable emitido en [`DialogueFinished`].
    pub id: String,
    /// Secuencia ordenada de líneas del guion.
    pub lines: Vec<DialogueLine>,
}

impl DialogueScript {
    /// Comprueba la integridad estructural del guion sin provocar `panic`.
    pub fn validate(&self) -> Result<(), DialogueError> {
        if self.id.trim().is_empty() {
            return Err(DialogueError::EmptyId);
        }
        if self.lines.is_empty() {
            return Err(DialogueError::EmptyScript);
        }
        let len = self.lines.len();
        for (line_idx, line) in self.lines.iter().enumerate() {
            if line.speaker.trim().is_empty() || line.text.trim().is_empty() {
                return Err(DialogueError::EmptyLine { index: line_idx });
            }
            for (opt_idx, option) in line.options.iter().enumerate() {
                if option.label.trim().is_empty() {
                    return Err(DialogueError::EmptyOption {
                        line: line_idx,
                        option: opt_idx,
                    });
                }
                if let Some(target) = option.next_line
                    && target > len
                {
                    return Err(DialogueError::InvalidNextLine {
                        line: line_idx,
                        option: opt_idx,
                        target,
                        len,
                    });
                }
            }
        }
        Ok(())
    }

    /// Parsea y valida un guion desde texto RON.
    pub fn from_ron(ron_str: &str) -> Result<Self, DialogueError> {
        let script: Self = ron::from_str(ron_str)?;
        script.validate()?;
        Ok(script)
    }

    /// Lee, parsea y valida un guion desde una ruta en disco.
    pub fn from_path(path: &Path) -> Result<Self, DialogueError> {
        let contents = std::fs::read_to_string(path)?;
        Self::from_ron(&contents)
    }

    /// Carga el guion desde `candidates` o recurre al respaldo embebido ante error.
    pub fn load_with_fallback(candidates: &[PathBuf], fallback: impl FnOnce() -> Self) -> Self {
        for path in candidates {
            if !path.exists() {
                continue;
            }
            match Self::from_path(path) {
                Ok(script) => return script,
                Err(error) => {
                    tracing::warn!(
                        ruta = %path.display(),
                        error = %error,
                        "Fallo al cargar diálogo RON; se intentará el siguiente candidato o el respaldo embebido"
                    );
                }
            }
        }
        fallback()
    }
}

/// Construye las rutas candidatas en disco para un archivo bajo `assets/dialogue/`.
///
/// Incluye primero la ruta relativa `assets/dialogue/<file_name>` y, en
/// compilaciones con aserciones de depuración, la ruta equivalente respecto a
/// `CARGO_MANIFEST_DIR`.
pub fn candidate_dialogue_paths(file_name: &str) -> Vec<PathBuf> {
    let mut candidates = vec![Path::new("assets").join("dialogue").join(file_name)];
    if cfg!(debug_assertions)
        && let Some(manifest_dir) = option_env!("CARGO_MANIFEST_DIR")
    {
        candidates.push(
            Path::new(manifest_dir)
                .join("..")
                .join("..")
                .join("..")
                .join("assets")
                .join("dialogue")
                .join(file_name),
        );
    }
    candidates
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct InputLatch {
    prev_mask: u8,
}

impl InputLatch {
    fn from_actions(actions: &PlayerActions) -> Self {
        Self {
            prev_mask: action_mask(actions),
        }
    }

    fn poll_edges(&mut self, actions: &PlayerActions) -> (bool, bool, bool) {
        let current = action_mask(actions);
        let rising = current & !self.prev_mask;
        self.prev_mask = current;
        (
            rising & BIT_PREV != 0,
            rising & BIT_NEXT != 0,
            rising & BIT_INTERACT != 0,
        )
    }
}

fn action_mask(actions: &PlayerActions) -> u8 {
    let mut mask = 0;
    if actions.pressed(PlayerAction::MoveForward) {
        mask |= BIT_PREV;
    }
    if actions.pressed(PlayerAction::MoveBack) {
        mask |= BIT_NEXT;
    }
    if actions.pressed(PlayerAction::Interact) {
        mask |= BIT_INTERACT;
    }
    mask
}

/// Estado en curso de un diálogo activo como recurso ECS.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct DialogueState {
    script: DialogueScript,
    /// Índice de la línea actual (`0..script.lines.len()`).
    pub current_line: usize,
    /// Índice de la opción actualmente resaltada dentro de la línea.
    pub selected_option: usize,
    /// Registro de `(línea, opción)` confirmadas durante el diálogo.
    pub chosen_options: Vec<(usize, usize)>,
    finished: bool,
    finished_emitted: bool,
    input_latch: InputLatch,
}

impl DialogueState {
    /// Inicia el estado en la línea 0 con el cerrojo de entrada limpio.
    pub fn new(script: DialogueScript) -> Self {
        let finished = script.lines.is_empty();
        Self {
            script,
            current_line: 0,
            selected_option: 0,
            chosen_options: Vec::new(),
            finished,
            finished_emitted: false,
            input_latch: InputLatch::default(),
        }
    }

    /// Inicia el estado capturando las acciones ya mantenidas para evitar que
    /// el `Interact` usado para entrar en la escena salte la primera línea.
    pub fn new_with_actions(script: DialogueScript, actions: &PlayerActions) -> Self {
        let mut state = Self::new(script);
        state.input_latch = InputLatch::from_actions(actions);
        state
    }

    /// Identificador del guion activo.
    pub fn id(&self) -> &str {
        &self.script.id
    }

    /// Guion completo asociado a este estado.
    pub fn script(&self) -> &DialogueScript {
        &self.script
    }

    /// Línea actual si el diálogo sigue en curso.
    pub fn line(&self) -> Option<&DialogueLine> {
        if self.finished {
            return None;
        }
        self.script.lines.get(self.current_line)
    }

    /// Opciones disponibles en la línea actual.
    pub fn options(&self) -> &[DialogueOption] {
        self.line().map_or(&[], |line| line.options.as_slice())
    }

    /// Total de líneas del guion.
    pub fn line_count(&self) -> usize {
        self.script.lines.len()
    }

    /// Indica si ya se alcanzó el final del diálogo.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Mueve la selección a la opción anterior (`PlayerAction::MoveForward`).
    pub fn select_previous(&mut self) {
        let len = self.options().len();
        if len == 0 {
            return;
        }
        self.selected_option = if self.selected_option == 0 {
            len - 1
        } else {
            self.selected_option - 1
        };
    }

    /// Mueve la selección a la opción siguiente (`PlayerAction::MoveBack`).
    pub fn select_next(&mut self) {
        let len = self.options().len();
        if len == 0 {
            return;
        }
        self.selected_option = (self.selected_option + 1) % len;
    }

    /// Confirma la línea u opción actual (`PlayerAction::Interact`).
    ///
    /// Devuelve `true` únicamente en la transición que finaliza el diálogo.
    pub fn advance(&mut self) -> bool {
        if self.finished {
            return false;
        }
        let Some(line) = self.script.lines.get(self.current_line) else {
            self.finished = true;
            return true;
        };
        let target = if line.options.is_empty() {
            self.current_line + 1
        } else {
            let option_index = self.selected_option.min(line.options.len() - 1);
            let next_line = line.options[option_index].next_line;
            self.chosen_options.push((self.current_line, option_index));
            next_line.unwrap_or(self.current_line + 1)
        };
        self.selected_option = 0;
        if target >= self.script.lines.len() {
            self.current_line = self.script.lines.len();
            self.finished = true;
            true
        } else {
            self.current_line = target;
            false
        }
    }

    fn take_finished_notification(&mut self) -> Option<DialogueFinished> {
        if self.finished && !self.finished_emitted {
            self.finished_emitted = true;
            Some(DialogueFinished {
                id: self.script.id.clone(),
            })
        } else {
            None
        }
    }
}

/// Formatea la línea actual y sus opciones en texto plano para paneles de HUD.
pub fn format_dialogue_panel(state: &DialogueState) -> String {
    let Some(line) = state.line() else {
        return String::new();
    };
    let mut output = format!(
        "{} ({}/{}): {}",
        line.speaker,
        state.current_line + 1,
        state.line_count(),
        line.text
    );
    if line.options.is_empty() {
        output.push_str("\n[Interact] Continuar");
    } else {
        for (index, option) in line.options.iter().enumerate() {
            let prefix = if index == state.selected_option {
                ">"
            } else {
                " "
            };
            output.push_str(&format!("\n{prefix} {}", option.label));
        }
        output.push_str("\n[W/S] Elegir  [Interact] Confirmar");
    }
    output
}

/// Mensaje emitido una sola vez al completar un guion de diálogo.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct DialogueFinished {
    /// Identificador del guion finalizado (`DialogueScript::id`).
    pub id: String,
}

/// Plugin compartido del kit de diálogo.
///
/// Registra [`DialogueFinished`], procesa [`PlayerActions`] dentro de
/// `InGameState::Dimension` y limpia [`DialogueState`] al salir de la dimensión.
pub struct DialogueKitPlugin;

impl Plugin for DialogueKitPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DialogueFinished>()
            .add_systems(
                Update,
                advance_dialogue
                    .in_set(DialogueSystems)
                    .run_if(in_state(InGameState::Dimension)),
            )
            .add_systems(OnExit(InGameState::Dimension), cleanup_dialogue_state);
    }
}
impl scar_core::plugins::SharedKitPlugin for DialogueKitPlugin {
    fn register_systems(&self, _app: &mut App) {
        // Sus sistemas no dependen de una dimensión concreta: basta una vez.
    }
}

fn advance_dialogue(
    time: Option<Res<Time<Virtual>>>,
    actions: Option<Res<PlayerActions>>,
    state: Option<ResMut<DialogueState>>,
    mut finished: MessageWriter<DialogueFinished>,
) {
    if time.is_some_and(|virtual_time| virtual_time.is_paused()) {
        return;
    }
    let Some(mut state) = state else {
        return;
    };
    let current_mask = actions.as_deref().map_or(0, action_mask);
    let needs_poll = current_mask != state.input_latch.prev_mask;
    let needs_emit = state.finished && !state.finished_emitted;
    if !needs_poll && !needs_emit {
        // Se evita tocar `DerefMut` cuando no hay cambios para no disparar `is_changed()`.
        return;
    }

    if let Some(actions) = actions.as_deref() {
        let (prev, next, interact) = state.input_latch.poll_edges(actions);
        if prev {
            state.select_previous();
        }
        if next {
            state.select_next();
        }
        if interact {
            state.advance();
        }
    }
    if let Some(message) = state.take_finished_notification() {
        finished.write(message);
    }
}

fn cleanup_dialogue_state(mut commands: Commands) {
    commands.remove_resource::<DialogueState>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::states::AppState;

    fn sample_script() -> DialogueScript {
        DialogueScript {
            id: "test_intro".to_string(),
            lines: vec![
                DialogueLine::new("Guía", "Primera línea."),
                DialogueLine::with_options(
                    "Viajero",
                    "Elige rumbo.",
                    vec![
                        DialogueOption::new("Seguir adelante"),
                        DialogueOption::goto("Atajo final", 2),
                    ],
                ),
                DialogueLine::with_options(
                    "Guía",
                    "Última línea.",
                    vec![DialogueOption::new("Continuar")],
                ),
            ],
        }
    }

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_resource::<Time<Virtual>>()
            .init_resource::<PlayerActions>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_plugins(DialogueKitPlugin);
        app
    }

    fn enter_dimension(app: &mut App) {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Dimension);
        app.update();
    }

    fn press_and_release(app: &mut App, action: PlayerAction) {
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(action, true);
        app.update();
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(action, false);
        app.update();
    }

    #[test]
    fn parses_valid_ron_with_options() {
        let ron_src = r#"(
            id: "resiliencia_01",
            lines: [
                (
                    speaker: "Eco",
                    text: "Cada caída enseña a mirar mejor.",
                    options: [],
                ),
                (
                    speaker: "Navegante",
                    text: "¿Listo para despegar?",
                    options: [
                        (label: "Resistir", next_line: None),
                        (label: "Saltar", next_line: Some(2)),
                    ],
                ),
                (
                    speaker: "Eco",
                    text: "Adelante.",
                    options: [(label: "Continuar")],
                ),
            ],
        )"#;

        let script = DialogueScript::from_ron(ron_src).expect("el RON válido debe parsearse");
        assert_eq!(script.id, "resiliencia_01");
        assert_eq!(script.lines.len(), 3);
        assert_eq!(script.lines[1].options.len(), 2);
        assert_eq!(script.lines[1].options[1].next_line, Some(2));
        assert_eq!(script.lines[2].options[0].next_line, None);
    }

    #[test]
    fn invalid_ron_and_empty_fields_return_error_with_fallback() {
        assert!(matches!(
            DialogueScript::from_ron("(id: \"roto\", lines: ["),
            Err(DialogueError::Ron(_))
        ));
        assert!(matches!(
            DialogueScript::from_ron("(id: \"   \", lines: [(speaker: \"A\", text: \"B\")])"),
            Err(DialogueError::EmptyId)
        ));
        assert!(matches!(
            DialogueScript::from_ron("(id: \"vacio\", lines: [])"),
            Err(DialogueError::EmptyScript)
        ));
        assert!(matches!(
            DialogueScript::from_ron("(id: \"a\", lines: [(speaker: \"\", text: \"Hola\")])"),
            Err(DialogueError::EmptyLine { index: 0 })
        ));
        assert!(matches!(
            DialogueScript::from_ron(
                "(id: \"a\", lines: [(speaker: \"A\", text: \"B\", options: [(label: \"\")])])"
            ),
            Err(DialogueError::EmptyOption { line: 0, option: 0 })
        ));
        assert!(matches!(
            DialogueScript::from_ron(
                "(id: \"a\", lines: [(speaker: \"A\", text: \"B\", options: [(label: \"Ir\", next_line: Some(9))])])"
            ),
            Err(DialogueError::InvalidNextLine {
                line: 0,
                option: 0,
                target: 9,
                len: 1
            })
        ));

        let temp_path =
            std::env::temp_dir().join(format!("scar_dialogue_corrupt_{}.ron", std::process::id()));
        std::fs::write(&temp_path, "(id: \"mal\", lines: ###").expect("escribir RON corrupto");
        let missing_path = std::env::temp_dir().join("scar_dialogue_missing_file.ron");
        let loaded =
            DialogueScript::load_with_fallback(&[missing_path, temp_path.clone()], sample_script);
        let _ = std::fs::remove_file(&temp_path);

        assert_eq!(loaded, sample_script());
    }

    #[test]
    fn advances_lines_and_chooses_options_in_headless_app() {
        let mut app = headless_app();
        enter_dimension(&mut app);

        // Simula `Interact` ya pulsado al entrar desde el Hub: no debe saltar la línea 0.
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::Interact, true);
        let state = DialogueState::new_with_actions(
            sample_script(),
            app.world().resource::<PlayerActions>(),
        );
        app.insert_resource(state);
        app.update();
        assert_eq!(app.world().resource::<DialogueState>().current_line, 0);

        // Soltar y pulsar Interact avanza a la línea 1 (con 2 opciones).
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::Interact, false);
        app.update();
        press_and_release(&mut app, PlayerAction::Interact);

        {
            let state = app.world().resource::<DialogueState>();
            assert_eq!(state.current_line, 1);
            assert_eq!(state.selected_option, 0);
        }

        // MoveBack selecciona la segunda opción; MoveForward vuelve; MoveBack elige la segunda.
        press_and_release(&mut app, PlayerAction::MoveBack);
        assert_eq!(app.world().resource::<DialogueState>().selected_option, 1);
        press_and_release(&mut app, PlayerAction::MoveForward);
        assert_eq!(app.world().resource::<DialogueState>().selected_option, 0);
        press_and_release(&mut app, PlayerAction::MoveBack);
        assert_eq!(app.world().resource::<DialogueState>().selected_option, 1);

        // Confirmar la opción 1 lleva a la línea 2 y registra la elección.
        press_and_release(&mut app, PlayerAction::Interact);
        {
            let state = app.world().resource::<DialogueState>();
            assert_eq!(state.current_line, 2);
            assert_eq!(state.chosen_options, vec![(1, 1)]);
            assert!(!state.is_finished());
        }
    }

    #[test]
    fn dialogue_finished_is_emitted_exactly_once() {
        let mut app = headless_app();
        enter_dimension(&mut app);
        app.insert_resource(DialogueState::new(sample_script()));
        app.update();

        // Línea 0 -> Línea 1 -> Línea 2 -> Fin.
        press_and_release(&mut app, PlayerAction::Interact);
        press_and_release(&mut app, PlayerAction::Interact);
        press_and_release(&mut app, PlayerAction::Interact);

        assert!(app.world().resource::<DialogueState>().is_finished());

        // Pulsaciones adicionales de Interact tras acabar no deben re-emitir.
        press_and_release(&mut app, PlayerAction::Interact);
        press_and_release(&mut app, PlayerAction::Interact);

        let messages: Vec<DialogueFinished> = {
            let mut reader = app.world_mut().resource_mut::<Messages<DialogueFinished>>();
            reader.drain().collect()
        };
        assert_eq!(
            messages,
            vec![DialogueFinished {
                id: "test_intro".to_string()
            }]
        );
    }

    #[test]
    fn paused_virtual_time_ignores_dialogue_input() {
        let mut app = headless_app();
        enter_dimension(&mut app);
        app.insert_resource(DialogueState::new(sample_script()));
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        app.update();

        press_and_release(&mut app, PlayerAction::Interact);
        assert_eq!(app.world().resource::<DialogueState>().current_line, 0);

        app.world_mut().resource_mut::<Time<Virtual>>().unpause();
        press_and_release(&mut app, PlayerAction::Interact);
        assert_eq!(app.world().resource::<DialogueState>().current_line, 1);
    }

    #[test]
    fn leaving_dimension_cleans_up_dialogue_state() {
        let mut app = headless_app();
        enter_dimension(&mut app);
        app.insert_resource(DialogueState::new(sample_script()));
        app.update();
        assert!(app.world().get_resource::<DialogueState>().is_some());

        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        assert!(app.world().get_resource::<DialogueState>().is_none());
    }
}
