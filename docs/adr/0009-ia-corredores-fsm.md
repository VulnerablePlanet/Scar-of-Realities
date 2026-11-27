# ADR 0009: máquina de estados (FSM) para IA de corredores

- Estado: aceptado
- Fecha: 2026-11-26

## Contexto

La dimensión 04 (Vórtice, vertical slice de Fase 2) enfrenta al jugador contra 3 corredores IA en un circuito cerrado con checkpoints y rubber-banding parametrizado por `MultiverseNoise`.

Se evaluaron dos enfoques:

1. **Máquina de estados finitos (FSM)** por corredor (`SeekingCheckpoint -> CompletingLap -> Finished`).
2. **Behavior Tree (BT)** compartido entre agentes.

## Decisión

Se adopta **FSM** en `scar_kit_racing` (`AiState` + `AiRacer`).

Razones:

- El comportamiento de seguimiento de checkpoints y conteo de vueltas es lineal y determinista.
- El rubber-banding se mantiene como dato (`MultiverseNoise::scaled(0.85, 1.15)`), sin ramas tácticas ocultas en código.
- Permite pruebas headless sin dependencias externas ni complejidad de árbol de nodos.

## Consecuencias

- Si una dimensión futura de carreras requiere decisiones compuestas (elegir atajos, esquivar proyectiles o bloquear adelantamientos), se reabrirá la evaluación de BT frente a FSM con medición de rendimiento y legibilidad.
