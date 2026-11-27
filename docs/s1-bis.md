# Aplicación de la investigación NPR (S1-bis)

Fuente: `research/investigacion_render_NPR_Bevy_S1-bis.md`.
Aplicado al código el 2026-11-26 y medido con `crates/spikes/style_spike`.

## Qué se implementó

| Candidato | Estado | Dónde |
|---|---|---|
| S1B-01 Fresnel AA con `fwidth` + ruido estable de baja frecuencia | hecho | `assets/shaders/style.wesl` (`ink_coverage`) |
| S1B-02 fBm filtrado por huella + variantes 2/3/4 octavas | hecho | `assets/shaders/style.wesl` (`filtered_fbm`), `StyleParams::fbm_octaves` |
| S1B-03 Anclaje local/rest para móviles | pendiente | — (la nave aún no usa textura de pinceladas) |
| S1B-04 Perfil de dimensión + controles de estilo/roles | parcial | `crates/art_style/src/profiles.rs` (`DimensionStyleProfile`, `StyleQuality`, `ArtisticIntensity`, `GameplayVisualRole`) |
| S1B-05 Contorno depth/normal en postproceso | hecho (spike) | `crates/art_style/src/outline.rs`, `assets/shaders/style_outline.wesl` |

Además: interpolación quintic del ruido (menos banding) y tinta parametrizable
(`ink_threshold`, `ink_jitter`, `ink_strength`, `ink_octaves`).

## Medición A/B (Intel UHD 730, 1280x720, dev, sin vsync, 60 objetos, 3 runs)

Mediana de 3 repeticiones de p95:

| Variante | p50 | p95 |
|---|---|---|
| A0 material estándar (sin estilo) | 10,45 ms | 12,68 ms |
| A1 estilo, 3 octavas | 11,22 ms | 13,26 ms |
| A2 estilo, 2 octavas | 10,74 ms | 12,85 ms |
| A3 estilo, 4 octavas | 11,24 ms | 13,84 ms |

Delta A1 - A0: +0,58 ms p95. Delta entre 2 y 4 octavas: ~1,0 ms p95.
Como en la investigación: no son medidas de Deck/GTX 1060 y la GPU integrada
tiene ruido alto. Se usan para ordenar coste, no como presupuesto.

## Verificación visual (numérica, sin ver la imagen)

`tools/check_s1_style.py` compara la captura con y sin estilo:

```
OK  píxeles cambiados 8.5% >= 5.0%
OK  saturación on 65.45 >= off 62.11 * 0.9
OK  |brillo| 0.69 <= 10.0
```

Y la captura es determinista: dos ejecuciones dan diferencia media 0,000.

Evidencia: `docs/evidence/style_on_60_objects.png`, `style_off_60_objects.png`.

## Lo que la investigación cambia en el plan

- El contorno global en postproceso (S1B-05) queda experimental hasta medir
  prepass + pase propio en las tres plataformas.
- Los perfiles por dimensión ya existen como datos (`DimensionStyleProfile`
  serializable a RON) para el hot-reload de Fase 3.
- La accesibilidad entra desde ya: `ArtisticIntensity` reduce grano y jitter
  sin tocar señales de gameplay, y `StyleQuality` no desactiva opciones de
  accesibilidad.

## S1B-05: contorno geométrico de pantalla (medido)

Implementado como pase de postproceso propio en `Core3d` con
`ViewTarget::post_process_write` (patrón del ejemplo oficial
`custom_post_processing` de Bevy 0.20), leyendo `ViewPrepassTextures`
(profundidad + normales) con una cruz de 4 vecinos y umbrales separados de
profundidad relativa y de normal.

Medición A/B a 60 objetos (B0 sin pase, B1 con pase):

| Variante | p50 | p95 | p99 |
|---|---|---|---|
| B0 sin contorno de pantalla | 10,47 ms | 13,72 ms | 15,35 ms |
| B1 con contorno de pantalla | 10,76 ms | 13,53 ms | 14,87 ms |

Verificación numérica de la captura: 2,55 % de píxeles cambiados y más tinta
(píxeles oscuros 8,94 % -> 10,41 %).

Requisitos descubiertos al integrarlo:

- La cámara debe tener `Msaa::Off`: el prepass con MSAA da texturas de 4 samples
  y `texture_depth_2d()` / `texture_2d()` no son multisampled (error de validación
  de wgpu si no coincide). Alternativa para MSAA 4x: usar
  `texture_depth_2d_multisampled()` y `texture_2d_multisampled()`.
- `DepthPrepass` + `NormalPrepass` en la cámara y `OutlineSettings` para controlar
  la intensidad desde el juego.
- El coste del prepass y del filtro se mide junto al material con y sin el pase;
  para separarlos en Deck/GTX 1060 haría falta timestamp queries por pase.