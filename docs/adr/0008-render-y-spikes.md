# ADR 0008: render de pruebas y tests visuales

- Estado: aceptado
- Fecha: 2026-11-26

## Contexto

Los spikes (estilo, ritmo) y los tests visuales de Fase 2 necesitan render real,
y CI no siempre tiene GPU.

## Decisión

- Los spikes corren en `crates/spikes/*` con `DefaultPlugins` y ventana real en
  desarrollo local.
- Tests visuales: `crates/app/tests/visual_style.rs` lanza el binario
  `visual_capture` como **subproceso** y compara la captura con una referencia
  versionada (`docs/visual_references/style_scene.png`) con tolerancia
  (diferencia media <= 3 y <= 2 % de píxeles cambiados).
- En CI, los tests de gameplay son headless (`MinimalPlugins` + `StatesPlugin`);
  el test visual está `#[ignore]` y solo corre en runners con GPU.
- Captura con `Screenshot::primary_window()` + `save_to_disk` (API verificada en
  `bevy_render 0.20.1`).

## Motivos (verificados ejecutando)

1. El bucle de eventos de winit debe correr en el **hilo principal**: un test de
   Bevy con ventana panickea dentro del runner de tests. De ahí el subproceso.
2. La compilación de pipelines es asíncrona: capturar pronto produce imágenes
   vacías o intermitentes (medido: 1 o 22 colores alternando con 90 frames de
   calentamiento; estable y completo con 300).
3. Las rutas de artefactos se anclan a la raíz del workspace: los tests corren
   con el directorio del paquete (`crates/app`), no el del workspace.

## Consecuencias

- Regenerar la referencia con `UPDATE_REFERENCE=1` solo tras revisar
  visualmente la nueva imagen: una referencia actualizada sin mirarla deja de
  detectar regresiones.
- Tolerancia, no igualdad exacta: el rasterizado varía entre drivers y GPUs.