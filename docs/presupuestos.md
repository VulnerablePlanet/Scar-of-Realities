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

## Línea base de CPU por sistema (2026-12-02)

Medida con `cargo run -p perf_bench --release` (headless, sin GPU) en la misma
máquina de desarrollo. Mide coste de CPU por frame de los sistemas que escalan
con entidades; NO mide render.

| Sistema | Entidades | Media ms | p95 ms |
|---|---:|---:|---:|
| Combate: movimiento | 100 | 0,005 | 0,005 |
| Combate: movimiento | 1 000 | 0,005 | 0,006 |
| Combate: movimiento | 5 000 | 0,009 | 0,009 |
| Combate: movimiento | 10 000 | 0,013 | 0,013 |
| Sigilo: visión | 100 | 0,014 | 0,014 |
| Sigilo: visión | 1 000 | 0,141 | 0,144 |
| Sigilo: visión | 5 000 | 0,677 | 0,730 |
| Sigilo: visión | 10 000 | 1,280 | 1,456 |
| Puzle: solubilidad (BFS) | 1 muro/fila | 0,302 | 0,333 |
| Puzle: solubilidad (BFS) | 2 muros/fila | 0,443 | 0,570 |
| Puzle: solubilidad (BFS) | 4 muros/fila | 2,506 | 2,742 |

Lectura:
- El movimiento del kit escala lineal y es despreciable (13 µs con 10 000 entidades).
- La visión de guardias es O(guardias × coberturas) y la más cara: 1,4 ms con
  10 000 guardias y 200 coberturas. En una dimensión real (decenas de guardias)
  es irrelevante, pero si el sigilo crece conviene particionar el espacio.
- La comprobación de solubilidad se llama al empujar una caja, no cada frame;
  con 2,5 ms en el caso peor es aceptable, pero debe mantenerse acotada.

Recordatorio: estas cifras son de un i5-14400 con GPU integrada y sin render.
El presupuesto de frame time en Steam Deck sigue pendiente de medición real.