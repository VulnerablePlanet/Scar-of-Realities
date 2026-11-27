# Presupuestos de rendimiento (Fase 0)

Hardware mínimo de referencia: GTX 1060 6 GB / Steam Deck (POR VERIFICAR contra el
hardware real disponible). Todos los presupuestos son go/no-go de fase.

| Métrica | Presupuesto | Medición |
|---|---|---|
| Frame time p95 | <= 16,6 ms (60 FPS) | Tracy / diagnóstico de Bevy |
| Frame time p99 | <= 33 ms | Tracy |
| Draw calls (Hub) | <= 1.500 | render diagnostics |
| Draw calls (dimensión) | <= 2.500 | render diagnostics |
| VRAM | <= 3 GB en Steam Deck | render diagnostics |
| RAM | <= 4 GB | sysinfo / Tracy |
| Carga por dimensión | <= 10 s en Steam Deck | instrumentación de assets |
| Compilación incremental (check `scar_app`) | <= 5 s tras editar `scar_core` | medido en dev |

## Medición inicial del workspace (2026-11-25/26)

Máquina de desarrollo medida: Windows, Intel Core i5-14400 (10 núcleos),
31,7 GB RAM, Intel UHD Graphics 730 (GPU integrada), rustc 1.98.0.

| Medición | Valor |
|---|---|
| `cargo check -p scar_app` sin cambios | 0,8 s |
| `cargo check -p scar_app` tras editar 1 archivo en `scar_core` | 2,6 s |
| `cargo check -p scar_core` (por separado, tras el mismo cambio) | 24,3 s |
| Tamaño de `target/` (dev + app completa) | ~13 GB |

NOTAS:
- La GPU de desarrollo es integrada: las medidas de frame time aquí NO valen como
  presupuesto de GTX 1060 / Steam Deck; sirven como línea base relativa.
- El build del workspace con paralelismo máximo falló con errores de crates en
  formato rlib; con `-j 4` compila. Investigar antes de fijar `jobs` en CI.