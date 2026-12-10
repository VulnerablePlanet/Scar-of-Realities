# Scar of Realities

Juego 3D de acción-aventura y puzles en Rust + Bevy.
Plataformas objetivo: Windows, Linux (Steam Deck), macOS; Android e iOS en
preparación (ver [ADR 0011](docs/adr/0011-matriz-de-plataformas.md)).

## Requisitos

- Rust 1.98.0 (fijado en `rust-toolchain.toml`, edición 2024)
- Windows: MSVC Build Tools
- Linux: `libasound2-dev`, `libudev-dev`, `pkg-config`, cabeceras de Wayland/X11
  (`libwayland-dev`, `libxkbcommon-dev`, `libx11-dev`, `libxi-dev`,
  `libxcursor-dev`, `libxrandr-dev`, `libxinerama-dev`)

## Ejecutar

```
cargo run -p scar_app            # desarrollo
cargo build -p scar_app --release  # binario en target/release/scar.exe
```

El binario necesita la carpeta `assets/` junto a él (o el directorio de trabajo
del proyecto en desarrollo).

## Controles

| Acción | Teclado | Mando |
|---|---|---|
| Mover | WASD / flechas | D-pad |
| Girar / subir-bajar (Hub) | Q / E | Gatillos |
| Disparar / deshacer (dim 7) | Espacio | Oeste (X) |
| Interactuar / confirmar | Enter | Sur (A) |
| Impulso / reiniciar nivel | Shift | Este (B) |
| Pausa | Esc / P | Start |
| Siguiente nivel (dim 7) | E | Gatillo derecho |

En móvil: mitad izquierda de la pantalla = joystick, mitad derecha = disparar,
y botones táctiles de acción (Interactuar, Pausa, Impulso) en la esquina
inferior derecha. Los controles se pueden reasignar en Ajustes.

## Configuración (variables de entorno)

| Variable | Efecto |
|---|---|
| `SCAR_LANG` | Fuerza el idioma de la UI (`es`/`en`); tiene prioridad sobre el locale del SO. |
| `SCAR_DATA_DIR` | Directorio base de los datos de usuario (saves). En Android/iOS la app debe inyectarlo; sin él se usan las rutas de escritorio (`APPDATA`, `XDG_DATA_HOME`, `HOME`). |
| `RUST_LOG` | Nivel de los registros (Bevy/`tracing`); por defecto el de Bevy. |

El save es `slot_0.ron` (formato RON, esquema versionado con migraciones).
"Jugar" con una partida guardada pide confirmación y conserva la anterior en
`slot_0.ron.bak`; un save corrupto se cuarentena como `slot_0.ron.corrupt-*`.

## Comprobar

```
cargo test --workspace           # tests
cargo xtask architecture-check   # fronteras entre crates
cargo fmt --all --check
cargo clippy --workspace --all-targets -j 4 -- -D warnings
cargo deny check                 # licencias y advisories
```

Notas: en Windows MSVC usa `$env:CARGO_INCREMENTAL='0'` si el enlazado da
errores de `.rcgu.o` obsoletos, y `-j 4` para builds completos del workspace.

## Estructura

```
crates/core       estados, contrato de dimensión, mensajes, errores, input, idioma
crates/app        binario delgado (composición de plugins)
crates/hub        hub espacial, anillos de progresión y planetas
crates/kits/*     mecánicas reutilizables (combate, plataformas, puzle, carreras,
                  sigilo, ritmo, diálogo)
crates/dims/*     una dimensión por crate (10)
crates/{art_style,ui,audio,save}
crates/spikes/*   medidores de estilo, ritmo, Skein y rendimiento
xtask             automatización del workspace
```

Dependencias en un solo sentido: `app -> hub/dims -> kits/art_style/ui/audio/save -> core`.
Ver [docs/adr/](docs/adr/).

## Estado y documentación

- Vertical slice y estado por fase: [docs/fase2.md](docs/fase2.md)
- Diseño técnico: [docs/tdd-inicial.md](docs/tdd-inicial.md)
- Riesgos: [docs/riesgos.md](docs/riesgos.md)
- Presupuestos y mediciones: [docs/presupuestos.md](docs/presupuestos.md)
- Pipeline de arte Blender/Krita: [docs/pipeline-arte.md](docs/pipeline-arte.md)
- Playtest pendiente: [docs/checklist-playtest.md](docs/checklist-playtest.md)

Pendiente de validación antes de una release: playtest con personas y medición
de rendimiento en Steam Deck / GTX 1060, además del empaquetado móvil.
