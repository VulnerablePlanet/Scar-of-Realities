# Registro de riesgos (Fase 0)

Probabilidad e impacto: A (alto), M (medio), B (bajo).

| # | Riesgo | P | I | Mitigación | Dueño |
|---|---|---|---|---|---|
| R1 | Estilo visual (contorno irregular + textura pictórica) demasiado caro en GPU | A | A | Spike de Fase 0 con costo medido; presupuesto p95 <= 16,6 ms en GTX 1060 6 GB | Tech Lead / Art |
| R2 | Bevy 0.20 rompe dependencias del ecosistema | M | A | Versiones fijadas y verificadas (ADR 0001); upgrade solo en límites de fase | Tech Lead |
| R3 | Una dimensión no es divertida en prototipo | A | M | Gate por oleada: rediseño o corte; mínimo lanzable 6 dimensiones | Design |
| R4 | Fugas de memoria al entrar/salir de dimensiones | M | A | Contrato que libera handles en OnExit; tests headless antes/después | Tech Lead |
| R5 | Falta de tiempo con la capacidad declarada | A | A | Recalcular duraciones por capacidad; recortar alcance opcional | Producer |
| R6 | Reloj de la dimensión de ritmo impreciso | M | M | Usar `AudioSink::position` como reloj (verificado en bevy_audio 0.20) | Tech Lead |
| R7 | Física (avian3d) inestable en el timestep fijo | M | M | Física solo en FixedUpdate; tests de determinismo | Tech Lead |
| R8 | Coste de arte por dimensión mayor de lo previsto | A | M | Kits reutilizables primero; medir horas de arte reales en el vertical slice | Art Lead |
| R9 | Verificación tardía en Steam Deck y macOS (notarización) | M | A | Build y pruebas en hardware real desde Fase 2; notarización en Fase 4 | Producer |
| R10 | Alcance excesivo: 10 dimensiones con equipo pequeño | A | A | Oleadas con gate; opcionales explícitas; corte decidido por evidencia de playtest | Producer |