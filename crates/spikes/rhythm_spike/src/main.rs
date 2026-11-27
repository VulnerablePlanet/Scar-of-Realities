//! Spike S2: ¿`AudioSink::position()` sirve como reloj de la dimensión de ritmo?
//!
//! Reproduce un metrónomo WAV y compara durante N segundos la posición del sink
//! con el tiempo real de Bevy. Reporta deriva (drift) y jitter por frame. Sin
//! render ni ventana: solo audio y tiempo. Criterio de éxito: jitter p95 < 10 ms.

use bevy::audio::{AudioSink, AudioSinkPlayback};
use bevy::prelude::*;

/// Segundos de captura tras empezar la reproducción.
const CAPTURE_SECONDS: f32 = 3.0;

#[derive(Resource)]
struct RhythmSpike {
    elapsed: f32,
    samples: Vec<(f32, f32)>, // (tiempo real acumulado, posición de audio)
    finished: bool,
    started: bool,
}

fn main() {
    // Los assets viven en la raíz del workspace; el ejecutable corre desde target/.
    let workspace_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    // SAFETY: se ejecuta antes de crear hilos y el proceso no comparte entorno.
    unsafe {
        std::env::set_var("BEVY_ASSET_ROOT", workspace_root);
    }
    App::new()
        .add_plugins(MinimalPlugins)
        .add_plugins(AssetPlugin::default())
        .add_plugins(bevy::audio::AudioPlugin::default())
        .insert_resource(RhythmSpike {
            elapsed: 0.0,
            samples: Vec::new(),
            finished: false,
            started: false,
        })
        .add_systems(Startup, start_metronome)
        .add_systems(Update, capture)
        .run();
}

fn start_metronome(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        AudioPlayer::<AudioSource>(asset_server.load("audio/metronome_120bpm.wav")),
        PlaybackSettings::LOOP,
    ));
}

fn capture(
    time: Res<Time>,
    mut spike: ResMut<RhythmSpike>,
    sinks: Query<&AudioSink>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(sink) = sinks.single() else {
        return;
    };
    spike.elapsed += time.delta_secs();
    spike.started = true;
    let position = sink.position().as_secs_f32();
    let elapsed = spike.elapsed;
    spike.samples.push((elapsed, position));

    if spike.elapsed > CAPTURE_SECONDS && !spike.finished {
        spike.finished = true;
        let report = analyze(&spike.samples);
        std::fs::write("rhythm_results.txt", &report).expect("write results");
        println!("{report}");
        exit.write(AppExit::Success);
    }
}

fn analyze(samples: &[(f32, f32)]) -> String {
    if samples.len() < 10 {
        return format!(
            "rhythm_spike: muestras insuficientes ({}), posiblemente sin dispositivo de audio\n",
            samples.len()
        );
    }
    let mut jitters = Vec::with_capacity(samples.len());
    for pair in samples.windows(2) {
        let [(t0, p0), (t1, p1)] = [pair[0], pair[1]];
        jitters.push(((p1 - p0) - (t1 - t0)).abs() * 1000.0);
    }
    jitters.sort_by(f32::total_cmp);
    let p = |q: f32| jitters[((jitters.len() - 1) as f32 * q) as usize];
    let (last_t, last_p) = samples[samples.len() - 1];
    let drift_ms = (last_p - last_t) * 1000.0;
    format!(
        "rhythm_spike: samples={} duration={:.2}s drift={:.2}ms jitter p50={:.3}ms p95={:.3}ms max={:.3}ms\n",
        samples.len(),
        last_t,
        drift_ms,
        p(0.50),
        p(0.95),
        jitters[jitters.len() - 1]
    )
}
