# Checklist de playtest - Fase 1

Objetivo: validar que el bucle Hub -> dimensión shooter -> recompensa es
**repetible y divertido 5 minutos**, no que "funciona".
Mínimo: 5 personas. Duración por sesión: 20-30 min.

## Preparación

- [ ] Build de playtest (`cargo build -p scar_app` en perfil dev o dist) y `scar.exe` listo.
- [ ] Controles impresos/resumidos (actualizados): WASD mover, Q/E subir/bajar en el Hub, Espacio disparar, Enter interactuar/entrar a dimensión, Shift impulso, Esc pausa.
- [ ] Un facilitador (no juega) y un observador que toma notas.
- [ ] Consentimiento: grabar pantalla y audio de voz (opcional), y qué se hace con los datos.
- [ ] Formulario corto (post-sesión): 5 preguntas, escala 1-5 + 2 abiertas.

## Guion de la sesión (por persona)

1. **Intro (2 min):** "Es un prototipo. Sin menús. Lo peor que puede pasar es cerrarlo."
2. **Exploración libre del Hub (3 min):** sin instrucciones. Observar cuánto tarda en entender que hay planetas y que puede acercarse.
   - Métricas: tiempo hasta acercarse al primer planeta, número de preguntas espontáneas.
3. **Entrada a la dimensión 1 (10 min):** jugar la arena shooter.
   - Métricas: meteoros destruidos, muertes por colisión, FPS percibido ("¿va fluido?"), frustración (1-5).
4. **Salida y recompensa (2 min):** al volver al Hub, ¿nota el Eco Dash? Preguntarle qué cambió.
   - Métrica: identifica el cambio sí/no.
5. **Segundo ciclo (5 min):** volver a entrar y salir. ¿Quiere repetir? ¿Qué haría distinto?
6. **Cierre (5 min):** formulario y preguntas abiertas.

## Preguntas del formulario

Escala 1 (nada) - 5 (mucho):

- [ ] ¿Te divertiste?
- [ ] ¿Supiste qué hacer sin ayuda?
- [ ] ¿Los controles respondieron como esperabas?
- [ ] ¿El estilo visual te pareció legible (no confuso)?
- [ ] ¿Volverías a jugar otro ciclo?

Abiertas:

- ¿Qué fue lo más confuso o molesto?
- Si pudieras cambiar una sola cosa, ¿cuál sería?

## Criterio de éxito del playtest (go/no-go)

- Media de "¿Te divertiste?" >= 3,5.
- Al menos 3 de 5 personas completan la dimensión sin ayuda del facilitador.
- Ninguna persona describe el estilo como "ilegible" de forma espontánea.
- Al menos 3 de 5 quieren otro ciclo.

## Registro de resultados

| Persona | Fecha | Completó | Divertido (1-5) | Claridad (1-5) | Repetiría | Notas |
|---|---|---|---|---|---|---|
| P1 | | | | | | |
| P2 | | | | | | |
| P3 | | | | | | |
| P4 | | | | | | |
| P5 | | | | | | |

## Automatizado ya cubierto (no depende de personas)

- [x] 50 ciclos entrar/salir sin fugas: `cargo test -p scar_app --test soak_50_cycles`
      (meshes 14 -> 14, materials 14 -> 14).
- [x] Bucle completo con Eco: `cargo test -p scar_app --test hub_cycle`.
- [x] Contrato de dimensión y despawn: tests de `scar_core` y `scar_dim_01`.
