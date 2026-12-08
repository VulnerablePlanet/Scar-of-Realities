//! Kit reutilizable de ritmo: reloj de canción y evaluación de notas.
//!
//! Un kit no conoce dimensiones concretas: expone componentes y sistemas que
//! cada dimensión compone. Depende solo de `scar_core`.
//!
//! El reloj de la canción viene del audio (`AudioSink::position`, ver ADR 0006),
//! no de `Time` del frame: `Time` acumula deriva contra el dispositivo de audio.
//! Este kit define el modelo puro y deja que la dimensión suministre la posición.

use bevy::prelude::*;
use scar_core::states::CurrentDimension;

/// Ventana de acierto perfecto, en segundos.
pub const PERFECT_WINDOW: f32 = 0.045;
/// Ventana de acierto bueno, en segundos.
pub const GOOD_WINDOW: f32 = 0.09;
/// Ventana de fallo (fuera = miss), en segundos.
pub const MISS_WINDOW: f32 = 0.15;

/// Calidad de un acierto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitQuality {
    Perfect,
    Good,
    Miss,
}

impl HitQuality {
    pub fn score(self) -> u32 {
        match self {
            HitQuality::Perfect => 100,
            HitQuality::Good => 50,
            HitQuality::Miss => 0,
        }
    }
}

/// Una nota del chart: momento en el que debe pulsarse (segundos de canción).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub time: f32,
    pub lane: u8,
    /// Ya evaluada.
    pub judged: Option<HitQuality>,
}

impl Note {
    pub fn new(time: f32, lane: u8) -> Self {
        Self {
            time,
            lane,
            judged: None,
        }
    }
}

/// Chart de una canción (datos puros, cargable desde RON).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chart {
    pub bpm: f32,
    pub notes: Vec<Note>,
}

impl Chart {
    /// Genera un chart con una nota por pulso.
    pub fn pulse(bpm: f32, beats: u32, lanes: u8) -> Self {
        let beat = 60.0 / bpm.max(1.0);
        let notes = (0..beats)
            .map(|index| Note::new(index as f32 * beat, (index % lanes.max(1) as u32) as u8))
            .collect();
        Self { bpm, notes }
    }
}

/// Estado de la partida de ritmo.
#[derive(Resource, Debug, Default)]
pub struct RhythmState {
    /// Posición actual de la canción en segundos (la da el audio).
    pub song_time: f32,
    pub score: u32,
    pub combo: u32,
    pub max_combo: u32,
    pub perfect: u32,
    pub good: u32,
    pub miss: u32,
    pub finished: bool,
}

impl RhythmState {
    /// Precisión 0..1 sobre las notas juzgadas.
    pub fn accuracy(&self) -> f32 {
        let judged = self.perfect + self.good + self.miss;
        if judged == 0 {
            return 0.0;
        }
        (self.perfect as f32 + self.good as f32 * 0.5) / judged as f32
    }
}

/// Evalúa una pulsación en `time` contra el chart.
///
/// Elige la nota no juzgada más cercana dentro de la ventana de fallo y
/// devuelve su calidad. Una pulsación fuera de ventana no juzga ninguna nota
/// (no penaliza aquí: la dimensión decide si cuenta como miss).
pub fn judge_press(chart: &mut Chart, lane: u8, time: f32) -> Option<HitQuality> {
    let mut best: Option<usize> = None;
    let mut best_delta = f32::MAX;
    for (index, note) in chart.notes.iter().enumerate() {
        if note.judged.is_some() || note.lane != lane {
            continue;
        }
        let delta = (note.time - time).abs();
        if delta <= MISS_WINDOW && delta < best_delta {
            best_delta = delta;
            best = Some(index);
        }
    }
    let index = best?;
    let quality = if best_delta <= PERFECT_WINDOW {
        HitQuality::Perfect
    } else if best_delta <= GOOD_WINDOW {
        HitQuality::Good
    } else {
        HitQuality::Miss
    };
    chart.notes[index].judged = Some(quality);
    Some(quality)
}

/// Marca como falladas las notas que ya pasaron su ventana sin pulsar.
pub fn expire_notes(chart: &mut Chart, song_time: f32) -> usize {
    let mut expired = 0;
    for note in &mut chart.notes {
        if note.judged.is_none() && song_time > note.time + MISS_WINDOW {
            note.judged = Some(HitQuality::Miss);
            expired += 1;
        }
    }
    expired
}

/// Aplica un juicio al estado (score/combo).
pub fn apply_judgement(state: &mut RhythmState, quality: HitQuality) {
    state.score += quality.score();
    match quality {
        HitQuality::Perfect => {
            state.perfect += 1;
            state.combo += 1;
        }
        HitQuality::Good => {
            state.good += 1;
            state.combo += 1;
        }
        HitQuality::Miss => {
            state.miss += 1;
            state.combo = 0;
        }
    }
    state.max_combo = state.max_combo.max(state.combo);
}

/// Plugin del kit, atado al estado de una dimensión.
pub struct RhythmKitPlugin {
    pub state: CurrentDimension,
}

impl RhythmKitPlugin {
    pub fn for_dimension(state: CurrentDimension) -> Self {
        Self { state }
    }
}

impl Plugin for RhythmKitPlugin {
    fn build(&self, app: &mut App) {
        let _state = self.state;
        app.init_resource::<RhythmState>();
    }
}
impl scar_core::plugins::SharedKitPlugin for RhythmKitPlugin {
    fn register_systems(&self, _app: &mut App) {
        // Sus sistemas no dependen de una dimensión concreta: basta una vez.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chart() -> Chart {
        let mut chart = Chart::pulse(120.0, 8, 2);
        chart.notes.iter_mut().for_each(|note| note.lane = 0);
        chart
    }

    #[test]
    fn perfect_hit_inside_window() {
        let mut chart = chart();
        let quality = judge_press(&mut chart, 0, 0.0 + PERFECT_WINDOW * 0.5);
        assert_eq!(quality, Some(HitQuality::Perfect));
        assert_eq!(chart.notes[0].judged, Some(HitQuality::Perfect));
    }

    #[test]
    fn late_press_is_miss() {
        let mut chart = chart();
        let quality = judge_press(&mut chart, 0, MISS_WINDOW * 0.99);
        assert_eq!(quality, Some(HitQuality::Miss));
    }

    #[test]
    fn press_too_far_judges_nothing() {
        let mut chart = chart();
        assert_eq!(judge_press(&mut chart, 0, 10.0), None);
        assert!(chart.notes.iter().all(|note| note.judged.is_none()));
    }

    #[test]
    fn each_note_is_judged_once() {
        let mut chart = chart();
        assert_eq!(judge_press(&mut chart, 0, 0.0), Some(HitQuality::Perfect));
        // Repetir en el mismo instante no vuelve a juzgar la misma nota...
        assert_eq!(judge_press(&mut chart, 0, 0.0), None);
        // ...y pulsar en el momento de la siguiente la juzga a ella.
        assert_eq!(judge_press(&mut chart, 0, 0.5), Some(HitQuality::Perfect));
        assert_eq!(chart.notes[0].judged, Some(HitQuality::Perfect));
        assert_eq!(chart.notes[1].judged, Some(HitQuality::Perfect));
    }

    #[test]
    fn notes_expire_after_window() {
        let mut chart = chart();
        let expired = expire_notes(&mut chart, 0.5 + MISS_WINDOW);
        assert_eq!(expired, 1);
        assert_eq!(chart.notes[0].judged, Some(HitQuality::Miss));
    }

    #[test]
    fn combo_resets_on_miss_and_accuracy_is_bounded() {
        let mut state = RhythmState::default();
        apply_judgement(&mut state, HitQuality::Perfect);
        apply_judgement(&mut state, HitQuality::Good);
        assert_eq!(state.combo, 2);
        assert_eq!(state.max_combo, 2);
        apply_judgement(&mut state, HitQuality::Miss);
        assert_eq!(state.combo, 0);
        assert_eq!(state.max_combo, 2);
        assert!((0.0..=1.0).contains(&state.accuracy()));
    }

    #[test]
    fn pulse_chart_has_constant_spacing() {
        let chart = Chart::pulse(120.0, 4, 2);
        // 120 bpm = 0.5 s por pulso.
        assert!((chart.notes[1].time - chart.notes[0].time - 0.5).abs() < 1.0e-6);
        assert_eq!(chart.notes.len(), 4);
    }
}
