//! Test visual determinista del estilo (ADR 0008).
//!
//! Lanza el binario `visual_capture` como subproceso (el bucle de eventos de
//! winit necesita el hilo principal) y compara la captura contra una imagen de
//! referencia versionada con tolerancia numérica.
//!
//! Por qué no es exacto píxel a píxel: el rasterizado varía entre drivers, GPUs
//! y versiones de wgpu, asà que se compara con tolerancia (diferencia media y
//! porcentaje de píxeles distintos) en lugar de igualdad estricta.
//!
//! Requiere GPU, por eso está `#[ignore]` por defecto:
//!
//! ```text
//! cargo test -p scar_app --test visual_style -- --ignored
//! UPDATE_REFERENCE=1 cargo test -p scar_app --test visual_style -- --ignored
//! ```
//!
//! Hoy NO corre en CI: `.github/workflows/ci.yml` no tiene runner con GPU y
//! este test queda `#[ignore]`. Ejecutarlo localmente (o en un runner con
//! llvmpipe) antes de cerrar una fase de arte.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Raíz del workspace: los tests corren con el directorio del paquete.
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Ruta de la imagen actual (la escribe `visual_capture`).
fn actual_path() -> PathBuf {
    workspace_root().join("target/visual/style_scene_actual.png")
}

/// Ruta de la referencia versionada.
fn reference_path() -> PathBuf {
    workspace_root().join("docs/visual_references/style_scene.png")
}
/// Diferencia media máxima admitida (0-255).
const MAX_MEAN_DIFF: f32 = 3.0;
/// Porcentaje máximo de píxeles con diferencia > 8.
const MAX_CHANGED_PERCENT: f32 = 2.0;

/// Ejecuta la captura en un proceso aparte.
fn render_scene() {
    let status = Command::new(env!("CARGO_BIN_EXE_visual_capture"))
        .status()
        .expect("ejecutar visual_capture");
    assert!(status.success(), "visual_capture falló: {status}");
    assert!(actual_path().exists(), "no se generó la captura");
}

#[test]
#[ignore = "requiere GPU; ejecutar con --ignored"]
fn style_scene_matches_reference() {
    render_scene();

    if std::env::var("UPDATE_REFERENCE").is_ok_and(|value| value == "1") {
        let reference = reference_path();
        std::fs::create_dir_all(reference.parent().expect("carpeta")).ok();
        std::fs::copy(actual_path(), &reference).expect("copiar referencia");
        println!("referencia actualizada: {}", reference.display());
        return;
    }

    let actual = image::open(actual_path())
        .expect("captura actual")
        .to_rgb8();
    let reference = image::open(reference_path())
        .expect("referencia versionada")
        .to_rgb8();
    assert_eq!(
        actual.dimensions(),
        reference.dimensions(),
        "mismas dimensiones"
    );

    let mut total = 0.0f64;
    let mut changed = 0u64;
    let pixels = u64::from(actual.width()) * u64::from(actual.height());
    for (a, r) in actual.pixels().zip(reference.pixels()) {
        let diff = (0..3)
            .map(|channel| (a.0[channel] as f32 - r.0[channel] as f32).abs())
            .sum::<f32>()
            / 3.0;
        total += f64::from(diff);
        if diff > 8.0 {
            changed += 1;
        }
    }
    let mean = (total / pixels as f64) as f32;
    let changed_percent = changed as f32 / pixels as f32 * 100.0;
    println!("visual_style: mean_diff={mean:.3} changed={changed_percent:.2}%");
    assert!(
        mean <= MAX_MEAN_DIFF,
        "diferencia media {mean:.3} > {MAX_MEAN_DIFF}"
    );
    assert!(
        changed_percent <= MAX_CHANGED_PERCENT,
        "píxeles cambiados {changed_percent:.2}% > {MAX_CHANGED_PERCENT}%"
    );
}
