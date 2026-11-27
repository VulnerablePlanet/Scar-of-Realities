# ADR 0003: manejo de errores sin re-panic

- Estado: aceptado
- Fecha: 2026-11-25

## Contexto

Bevy 0.20 convierte panics y errores de sistemas en `BevyError` con severidad.
El handler por defecto (`match_severity`) hace panic solo con `Severity::Panic`.

## Decisión

- `panic = "unwind"` en todos los perfiles (nunca `abort`).
- `app.set_error_handler(fallback_error_handler)`: registra con contexto y
  re-lanza únicamente `Severity::Panic` (bug real), no errores de dominio.
- Los sistemas devuelven `Result`; un error de dominio emite
  `DimensionFailed` y la dimensión vuelve a un estado seguro (Hub).
- `RenderErrorHandler` se configura en la fase de render: por defecto Bevy
  cierra la app ante un `RenderError`; para producción se elegirá
  `StopRendering` o `Recover` según el error.
- Cero `unsafe` sin justificación escrita y test.

## Consecuencias

- Un fallo en una dimensión no tumba el juego.
- Los panics reales siguen siendo visibles (no se ocultan bugs).