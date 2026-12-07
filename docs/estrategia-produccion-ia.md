# Estrategia de producción con IA

Cómo llevar el juego de prototipos con primitivas a algo con vida (personajes,
mapas, texturas, animación) usando IA como equipo de producción y a una persona
como directora.

## Principio

**La IA ejecuta; la persona dirige.** Un modelo genera miles de variantes pero
no decide cuál es buena: eso es criterio, y el criterio es lo que hace que un
juego no parezca genérico. La estrategia reparte el trabajo en consecuencia.

## Qué puede hacer la IA hoy (verificado en este proyecto)

| Área | Capacidad real | Herramienta |
|---|---|---|
| Código y sistemas | Alta: es lo que se ha hecho aquí | este agente |
| Niveles y datos | Alta: generación procedural determinista | código + RON |
| Texturas | Media-alta: procedural controlable y variaciones | Blender, ComfyUI |
| Modelos 3D | Media: un objeto por petición, escala arbitraria, requiere ajuste | `generate_3d` (MCP Blender), Meshy/Tripo |
| Rigging | Media: automatic rig + peso de huesos revisable | Blender (Rigify), Mixamo |
| Animación | Media-baja: clips básicos; el *game feel* es humano | Blender, Bevy Animation |
| Concepto y referencias | Alta | ComfyUI, Higgsfield |
| Audio | Media: placeholders y variaciones; falta criterio de mezcla | herramientas de síntesis |
| QA y documentación | Alta | este agente |

## Qué sigue siendo humano

- Dirección de arte: paleta, silueta, legibilidad.
- Ajuste de "juice": cuánto dura un hit-stop, cuánto tiembla la pantalla.
- Diseño de niveles por ritmo, no por algoritmo.
- Licencias y procedencia de cada asset generado.
- Decidir cuándo algo está terminado.

## Estrategia por fases

### Fase A - Lenguaje visual (semana 1-2)

1. **Biblia de estilo** en `docs/`: paleta, reglas de contorno, textura, escala.
2. **Kit modular**: piezas de escenario reutilizables (muros, suelos, props)
   modeladas una vez en Blender y combinadas por datos.
3. **Validación**: una dimensión completa con el lenguaje aplicado antes de
   multiplicarlo.

### Fase B - Personajes con animación (semana 2-4)

1. Habilitar `bevy_animation` en la app.
2. **Máquina de estados de animación** (idle / correr / salto / daño / muerte)
   como kit reutilizable, no por personaje.
3. Un personaje modelo: malla + esqueleto + 4 clips.
4. Integrar en 2-3 dimensiones y medir legibilidad.

### Fase C - Vida en el escenario (semana 4-6)

1. **Juice**: partículas, hit-stop, sacudida de cámara, tweening.
2. **VFX por mecánica** (impacto, recogida, puerta abierta...).
3. **Ambiente**: iluminación por dimensión, niebla, movimiento de fondo.

### Fase D - Producción por dimensión (semana 6-10)

Por cada dimensión, un ciclo:

1. Assets (modelo + textura) generados y revisados.
2. Animaciones y VFX.
3. SFX y música.
4. Ajuste de dificultad con playtest corto.

### Fase E - Cierre (semana 10-12)

- Playtest con 5 personas, medición en Deck, balance.
- Arte de menú, iconos, tráiler.

## Cómo organizar a los agentes

Cada agente trabaja en una rama/worktree con un dominio estanco:

| Frente | Dominio | Archivos |
|---|---|---|
| Contenido | una dimensión | `crates/dims/dim_XX/**` |
| Sistemas | kits y core | `crates/kits/**`, `crates/core/**` |
| Arte | assets y pipeline | `assets/**`, `tools/**` |
| Integración | el que revisa y fusiona | `main` |

Regla de oro ya probada en este repositorio: cada rama corre
`fmt`, `clippy -D warnings`, `cargo test --workspace`, `architecture-check`
y `deny` antes de pedir merge.

## Riesgos

- **Estilo genérico**: si se acepta lo primero que genera la IA, el juego pierde
  su identidad. Mitigación: biblia de estilo y revisión humana por asset.
- **Licencias**: cada asset generado necesita procedencia clara. Mitigación:
  registrar origen y licencia en `assets/LICENSES.md`.
- **Coherencia**: 100 assets generados por separado no forman un mundo.
  Mitigación: kit modular y escala común.
- **Coste de tokens/tiempo**: la IA multiplica, pero cada iteración cuesta.
  Mitigación: criterios de aceptación por fase antes de gastar.

## Siguiente paso concreto

Fase A, paso 2: **kit modular de escenario**. Es lo que más "vida" da por
esfuerzo y no depende de tener arte final: puedo generarlo proceduralmente y
documentarlo para que se reemplace pieza a pieza.
