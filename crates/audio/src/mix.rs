//! Política de mezcla: admisión de voces, prioridades y ducking de música.
//!
//! Vive en `scar_audio` (nunca en el backend ni en gameplay): decide qué
//! suena, no cómo se mezcla el PCM. Es código puro y determinista para poder
//! testearse sin dispositivo de audio.
//!
//! Referencias: `research/` (mezcla dinámica) y ADR 0010.

use bevy::prelude::*;

/// Prioridad semántica de un sonido, decidida por gameplay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum SfxPriority {
    /// Ambiente, loops de fondo.
    Ambient,
    /// Efectos normales (pasos, impactos menores).
    #[default]
    Normal,
    /// Importantes: recogidas, checkpoints, saltos.
    Important,
    /// Críticos: daño recibido, parry, alerta de guardia.
    Critical,
}

impl SfxPriority {
    /// Peso de la clase al puntuar una voz (más alto gana antes).
    pub fn weight(self) -> i32 {
        match self {
            SfxPriority::Ambient => 0,
            SfxPriority::Normal => 100,
            SfxPriority::Important => 200,
            SfxPriority::Critical => 300,
        }
    }
}

/// Familia de sonidos que comparte un límite de concurrencia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SfxGroup(pub u8);

/// Presupuesto de voces: cuántos SFX pueden sonar a la vez.
#[derive(Resource, Debug, Clone)]
pub struct VoiceBudget {
    /// Voces SFX admitidas a la vez (32 inicial; 48 estrés; 64 techo).
    pub max_sfx_voices: usize,
    /// Límite por grupo, aplicado antes del global.
    pub max_per_group: usize,
}

impl Default for VoiceBudget {
    fn default() -> Self {
        Self {
            max_sfx_voices: 32,
            max_per_group: 6,
        }
    }
}

/// Voz activa (metadatos que usa la política, no el backend).
#[derive(Debug, Clone)]
pub struct ActiveVoice {
    pub priority: SfxPriority,
    pub group: Option<SfxGroup>,
    pub started_seq: u64,
    /// Distancia al oyente, si el sonido es espacial.
    pub distance_m: Option<f32>,
    /// Entidad que reproduce la voz (para poder robarla); `None` en voces
    /// puramente sintéticas de los tests de la política.
    pub entity: Option<Entity>,
}

impl ActiveVoice {
    /// Puntuación efectiva: prioridad de clase, menos distancia y antigüedad.
    ///
    /// No usa la distancia como regla absoluta: un parry del jugador debe ganar
    /// a un ambiente cercano (ver investigación de mezcla).
    pub fn score(&self, seq_now: u64) -> i32 {
        let distance_penalty = self
            .distance_m
            .map(|distance| distance.min(50.0) as i32)
            .unwrap_or(0);
        let age = seq_now.saturating_sub(self.started_seq).min(1000) as i32;
        self.priority.weight() - distance_penalty - age / 10
    }
}

/// Voz en curso tal como la ve la política (sólo lo que necesita decidir).
#[derive(Resource, Debug, Clone, Default)]
pub struct ActiveVoices {
    pub voices: Vec<ActiveVoice>,
    /// Secuencia monótona de peticiones: da antigüedad sin depender de `Time`.
    pub seq: u64,
}

impl ActiveVoices {
    /// Cuántas voces son de un grupo.
    pub fn count_in_group(&self, group: SfxGroup) -> usize {
        self.voices
            .iter()
            .filter(|voice| voice.group == Some(group))
            .count()
    }

    /// Índice de la voz con menor puntuación (la primera candidata a robar).
    pub fn worst_index(&self) -> Option<usize> {
        self.voices
            .iter()
            .enumerate()
            .min_by_key(|(_, voice)| voice.score(self.seq))
            .map(|(index, _)| index)
    }

    /// Registra una voz admitida y devuelve su secuencia.
    pub fn push(
        &mut self,
        priority: SfxPriority,
        group: Option<SfxGroup>,
        entity: Option<Entity>,
    ) -> u64 {
        self.seq += 1;
        self.voices.push(ActiveVoice {
            priority,
            group,
            started_seq: self.seq,
            distance_m: None,
            entity,
        });
        self.seq
    }

    /// Elimina una voz por su índice (al terminar o al ser robada).
    pub fn remove(&mut self, index: usize) {
        if index < self.voices.len() {
            self.voices.remove(index);
        }
    }
}

/// Decisión de la política de admisión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    /// Hay hueco: reproducir.
    Play,
    /// El pool está lleno pero la nueva voz merece robar este índice.
    Steal(usize),
    /// Descartar: hay algo mejor sonando.
    Drop,
}

/// Decide si un SFX nuevo se reproduce, roba una voz o se descarta.
///
/// Orden: límite por grupo -> hueco global -> comparación con la peor voz.
/// Una petición nunca roba una voz de mayor prioridad por el simple hecho de
/// llegar después.
pub fn admit(
    request_priority: SfxPriority,
    request_group: Option<SfxGroup>,
    active: &ActiveVoices,
    budget: &VoiceBudget,
) -> Admission {
    // 1. Límite por grupo: protege de ametralladoras del mismo sonido.
    if let Some(group) = request_group
        && active.count_in_group(group) >= budget.max_per_group
    {
        return Admission::Drop;
    }
    // 2. Hueco global.
    if active.voices.len() < budget.max_sfx_voices {
        return Admission::Play;
    }
    // 3. Sin hueco: sólo se roba si la nueva es estrictamente mejor.
    let Some(worst) = active.worst_index() else {
        return Admission::Play;
    };
    let worst_priority = active.voices[worst].priority;
    if request_priority > worst_priority {
        Admission::Steal(worst)
    } else {
        Admission::Drop
    }
}

/// Perfil de ducking de la música.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DuckingProfile {
    /// Atenuación objetivo en dB (negativa).
    pub attenuation_db: f32,
    /// Ataque en ms.
    pub attack_ms: f32,
    /// Sostenido en ms tras el evento.
    pub hold_ms: f32,
    /// Liberación en ms.
    pub release_ms: f32,
}

impl DuckingProfile {
    /// Voz o narración: la inteligibilidad manda.
    pub const DIALOGUE: Self = Self {
        attenuation_db: -10.0,
        attack_ms: 30.0,
        hold_ms: 150.0,
        release_ms: 350.0,
    };

    /// SFX crítico de gameplay: emerge sin vaciar la mezcla.
    pub const CRITICAL_SFX: Self = Self {
        attenuation_db: -5.0,
        attack_ms: 20.0,
        hold_ms: 60.0,
        release_ms: 220.0,
    };

    /// Voz cinematográfica o de accesibilidad.
    pub const CINEMATIC_VOICE: Self = Self {
        attenuation_db: -12.0,
        attack_ms: 25.0,
        hold_ms: 200.0,
        release_ms: 450.0,
    };
}

/// Token que identifica una solicitud de duck activa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DuckToken(pub u64);

/// Estado de ducking: puede haber varias solicitudes a la vez y la música
/// toma la atenuación más fuerte, no la última.
#[derive(Resource, Debug, Default)]
pub struct DuckingState {
    active: Vec<(DuckToken, DuckingProfile)>,
    next_token: u64,
}

impl DuckingState {
    /// Registra un duck y devuelve su token para liberarlo después.
    pub fn request(&mut self, profile: DuckingProfile) -> DuckToken {
        self.next_token += 1;
        let token = DuckToken(self.next_token);
        self.active.push((token, profile));
        token
    }

    /// Libera un duck por token.
    pub fn release(&mut self, token: DuckToken) {
        self.active.retain(|(active, _)| *active != token);
    }

    /// Atenuación efectiva: la más fuerte de las activas (0 dB si ninguna).
    pub fn effective_db(&self) -> f32 {
        self.active
            .iter()
            .map(|(_, profile)| profile.attenuation_db)
            .fold(0.0f32, f32::min)
    }

    /// Ducking activo (para la UI o para tests).
    pub fn active_count(&self) -> usize {
        self.active.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> VoiceBudget {
        VoiceBudget {
            max_sfx_voices: 3,
            max_per_group: 2,
        }
    }

    #[test]
    fn plays_when_pool_has_room() {
        let active = ActiveVoices::default();
        assert_eq!(
            admit(SfxPriority::Normal, None, &active, &budget()),
            Admission::Play
        );
    }

    #[test]
    fn group_limit_drops_before_global_limit() {
        let mut active = ActiveVoices::default();
        let group = SfxGroup(1);
        active.push(SfxPriority::Normal, Some(group), None);
        active.push(SfxPriority::Normal, Some(group), None);
        // El pool global tiene hueco, pero el grupo ya está lleno.
        assert_eq!(
            admit(SfxPriority::Critical, Some(group), &active, &budget()),
            Admission::Drop
        );
    }

    #[test]
    fn critical_steals_ambient_when_full() {
        let mut active = ActiveVoices::default();
        active.push(SfxPriority::Ambient, None, None);
        active.push(SfxPriority::Normal, None, None);
        active.push(SfxPriority::Normal, None, None);
        let decision = admit(SfxPriority::Critical, None, &active, &budget());
        assert!(
            matches!(decision, Admission::Steal(0)),
            "roba el ambiente: {decision:?}"
        );
    }

    #[test]
    fn equal_priority_never_steals() {
        let mut active = ActiveVoices::default();
        for _ in 0..3 {
            active.push(SfxPriority::Normal, None, None);
        }
        assert_eq!(
            admit(SfxPriority::Normal, None, &active, &budget()),
            Admission::Drop,
            "misma prioridad: se descarta, no se roba"
        );
    }

    #[test]
    fn score_prefers_priority_over_distance() {
        let critical = ActiveVoice {
            priority: SfxPriority::Critical,
            group: None,
            started_seq: 1,
            distance_m: Some(40.0),
            entity: None,
        };
        let ambient = ActiveVoice {
            priority: SfxPriority::Ambient,
            group: None,
            started_seq: 2,
            distance_m: Some(1.0),
            entity: None,
        };
        assert!(
            critical.score(10) > ambient.score(10),
            "un crítico lejano gana a un ambiente cercano"
        );
    }

    #[test]
    fn ducking_takes_the_strongest_request() {
        let mut ducking = DuckingState::default();
        let weak = ducking.request(DuckingProfile::CRITICAL_SFX);
        assert_eq!(ducking.effective_db(), -5.0);
        let strong = ducking.request(DuckingProfile::CINEMATIC_VOICE);
        assert_eq!(ducking.effective_db(), -12.0, "gana la más fuerte");
        ducking.release(strong);
        assert_eq!(ducking.effective_db(), -5.0, "al liberar queda la otra");
        ducking.release(weak);
        assert_eq!(ducking.effective_db(), 0.0);
        assert_eq!(ducking.active_count(), 0);
    }

    #[test]
    fn ducking_release_of_unknown_token_is_noop() {
        let mut ducking = DuckingState::default();
        ducking.release(DuckToken(99));
        assert_eq!(ducking.effective_db(), 0.0);
    }
}
