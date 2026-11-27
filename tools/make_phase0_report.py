"""Genera el informe de cierre de Fase 0 en DOCX.

Uso: python make_phase0_report.py
"""

from docx import Document
from docx.shared import Pt

OUT = "docs/fase0-cierre.docx"


def add_table(document, headers, rows):
    table = document.add_table(rows=1, cols=len(headers))
    table.style = "Light Grid Accent 1"
    for index, header in enumerate(headers):
        table.rows[0].cells[index].text = header
    for row in rows:
        cells = table.add_row().cells
        for index, value in enumerate(row):
            cells[index].text = str(value)


def main() -> None:
    document = Document()
    document.add_heading("Scar of Realities - Cierre de Fase 0", 0)
    document.add_paragraph(
        "Preproducción técnica. Estado verificado ejecutando el workspace en "
        "Windows 11 (rustc 1.98.0, Bevy 0.20.1)."
    )

    document.add_heading("Versiones fijadas", 1)
    add_table(
        document,
        ["Crate", "Versión", "Requisito de Bevy", "Estado"],
        [
            ["bevy", "0.20.1", "-", "última estable en crates.io"],
            ["bevy_skein", "0.7.0", "^0.20", "verificado en spike S3"],
            ["avian3d", "0.8.0", "^0.20", "fijado (ADR 0004)"],
            ["bevy_enhanced_input", "0.27.2", "^0.20", "fijado (ADR 0005)"],
            ["bevy_asset_loader", "0.28.1", "^0.20", "fijado"],
            ["bevy_kira_audio", "0.27.1", "^0.20", "disponible (ADR 0006)"],
            ["bevy_gltf_components", "0.6.0", "^0.14", "descartado (deprecado)"],
        ],
    )
    document.add_paragraph(
        "rust-version 1.97.1 es el mínimo que exige Bevy 0.20.1; edición 2024."
    )

    document.add_heading("Calidad verificada", 1)
    add_table(
        document,
        ["Comprobación", "Comando", "Resultado"],
        [
            ["Formato", "cargo fmt --all --check", "OK"],
            ["Lint", "cargo clippy --workspace --all-targets -D warnings", "OK"],
            ["Tests", "cargo test --workspace", "OK"],
            ["Licencias/advisories", "cargo deny check", "OK"],
            ["Arquitectura", "cargo xtask architecture-check", "OK"],
        ],
    )

    document.add_heading("Spikes", 1)
    add_table(
        document,
        ["Spike", "Pregunta", "Resultado", "Veredicto"],
        [
            [
                "S1 estilo",
                "¿Contorno irregular + textura pictórica es viable?",
                "60 objetos: p95 14,1 ms con estilo vs 13,9 ms sin estilo",
                "Viable en GPU integrada; falta validar en GTX 1060/Steam Deck",
            ],
            [
                "S2 ritmo",
                "¿AudioSink::position sirve de reloj?",
                "Jitter p95 0,011 ms; deriva -5 ms en 3 s",
                "Cumple (criterio < 10 ms)",
            ],
            [
                "S3 Skein",
                "¿Extras del glTF -> componente?",
                "PlayerShip { speed: 4.5 } insertado",
                "Cumple; tramo Blender pendiente",
            ],
            [
                "S4 linker",
                "¿lld reduce el incremental?",
                "check incremental ya en 2,6 s (< 5 s)",
                "Pendiente como optimización opcional",
            ],
        ],
    )

    document.add_heading("Riesgos abiertos", 1)
    for item in [
        "R1: el estilo es viable en GPU integrada, pero falta medirlo en GTX 1060 6 GB / Steam Deck.",
        "R9: Blender no está conectado en esta sesión; el tramo Blender -> glTF del pipeline está por validar.",
        "R5: la capacidad real del equipo no está declarada; las duraciones asumen 1 senior + IA.",
        "Build completo del workspace: con paralelismo máximo falla con errores de rlib; usar -j 4 mientras se investiga.",
    ]:
        document.add_paragraph(item, style="List Bullet")

    document.add_heading("Artefactos", 1)
    for item in [
        "Workspace de 28 crates: crates/core, app, hub, kits, dims, art_style, ui, audio, save, spikes y xtask.",
        "ADR 0001-0008 en docs/adr/.",
        "Presupuestos en docs/presupuestos.md; riesgos en docs/riesgos.md; spikes en docs/spikes.md.",
        "CI en .github/workflows/ci.yml (fmt, clippy, tests, cargo-deny, arquitectura, build en 3 SO).",
        "Evidencia de capturas en docs/evidence/.",
    ]:
        document.add_paragraph(item, style="List Bullet")

    document.core_properties.title = "Scar of Realities - Cierre de Fase 0"
    document.save(OUT)
    print(f"escrito {OUT}")


if __name__ == "__main__":
    main()
