# Scar of Realities

Juego 3D de acción-aventura y puzles para PC en Rust + Bevy.

## Requisitos

- Rust stable 1.97.1+ (edición 2024)
- Linux: `libasound2-dev`, `libudev-dev`, `pkg-config`

## Comandos

```
cargo run -p scar_app          # ejecutar
cargo test --workspace        # tests
cargo xtask architecture-check # verificar fronteras entre crates
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Estructura

```
crates/core      estados, contrato de dimensión, mensajes, errores
crates/app       binario delgado (composición de plugins)
crates/hub       hub espacial
crates/kits/*    mecánicas reutilizables
crates/dims/*    una dimensión por crate
crates/{art_style,ui,audio,save}
xtask            automatización del workspace
```

Dependencias en un solo sentido: `app -> hub/dims -> kits/art_style/ui/audio/save -> core`.
Ver `docs/adr/`.