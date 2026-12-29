# Dirección de arte de Scar of Realities

Documento vivo con la identidad visual del juego. Cualquier asset nuevo debe
poder justificarse con estas reglas.

## Dos referencias, dos papeles

| Referencia | Para qué |
|---|---|
| **Crash Bandicoot (PS2)** | Personaje, proporciones, silueta, expresión corporal y animación |
| **The Midnight Gospel** | Texturas, paleta, patrones y lenguaje gráfico del mundo |

La regla corta: **personajes y movimiento al estilo mascota de plataformas PS2;
superficies y color al estilo Midnight Gospel**.

## Personaje principal: Player

Alienígena humanoide gris, pequeño y travieso:

- **Cabeza enorme** (más ancha que el torso, al menos 1,2×): frente alta, ojos
  negros grandes y almendrados con brillo blanco, nariz diminuta, sonrisa
  ancha con dos colmillos.
- **Dos antenas finas** con punta magenta emisiva.
- **Piel gris pizarra** (`#9499AD`) con brillo lavanda.
- **Cuerpo corto y delgado**, **brazos largos** y **manos y pies grandes**
  (manos con guantes verde azulados, `#1FD9CC`; botas violetas oscuras).
- **Chaleco neón morado** (`#9933EB`) con collar teal y **colgante de cristal
  arcoíris** emisivo; tres estrellas emisivas en el pecho.
- Altura visual ≈ 1,5 unidades; los pies apoyan en `y = -0,45` respecto al
  centro del jugador (el borde inferior del colisionador del kit de plataformas).

Implementación actual: `scar_art_style::procedural::alien_character_parts`
(28 piezas, cada una con su material) usado en la dimensión 3, con las piezas
colgando del nodo visual animado por `scar_kit_animation`.

## Paleta Midnight Gospel

Definida en `MIDNIGHT_GOSPEL_PALETTE` (`crates/art_style/src/procedural.rs`):

| Nombre | RGB | Hex |
|---|---|---|
| Magenta | 0.98, 0.22, 0.55 | `#FA388C` |
| Cian | 0.20, 0.90, 0.95 | `#33E6F2` |
| Naranja | 1.00, 0.55, 0.15 | `#FF8C26` |
| Lima | 0.65, 0.95, 0.25 | `#A6F240` |
| Violeta | 0.60, 0.35, 0.98 | `#9959FA` |
| Amarillo | 1.00, 0.90, 0.30 | `#FFE64D` |
| Verde azulado | 0.15, 0.65, 0.70 | `#26A6B3` |
| Rosa | 0.95, 0.45, 0.85 | `#F273D9` |

## Reglas de textura

1. **Contornos de tinta gruesos**: borde oscuro en los cambios de banda y
   alrededor de cada lunar.
2. **Patrones orgánicos**: bandas onduladas, lunares y estrellas de cuatro
   puntas; nunca rejillas rígidas ni ruido gris.
3. **Tileable siempre**: frecuencias enteras en `TAU` para que no haya costuras.
4. **Dos texturas con dos funciones**:
   - `painterly_brush_texture(size, seed)`: modula el `base_color` de cada
     material (mantiene la luminosidad para no apagar el color del objeto).
     La usan todas las dimensiones y el Hub.
   - `midnight_gospel_texture(size, seed)`: color completo sobre
     `base_color` blanco para superficies mágicas (orbe meta, auras).
5. **Grano de pincel**: variación suave por píxel para que no se vea vectorial.
6. `assets/textures/baked_style.png`: textura horneada en Blender para quien
   prefiera textura en disco (mismo lenguaje: contornos, patrón, paleta).

## Reglas de animación (estilo Crash)

- **Anticipación** antes de cada acción (agacharse antes de saltar, inclinarse
  antes de correr).
- **Squash & stretch** acotado: estirar al saltar, aplanar al aterrizar.
- **Exageración** en manos, cabeza y antenas (las antenas son el "pelo" del
  personaje: siguen el movimiento con retraso).
- **Snappy**: transiciones rápidas, poses finales claras.
- Estados del kit (`scar_kit_animation::AnimState`): Idle, Run, Jump, Fall,
  Hurt, Dead. La lógica decide el estado; hoy la representación es procedural y
  mañana `AnimationChanged` puede disparar clips de un `AnimationPlayer`.

## Pipeline de producción

| Etapa | Herramienta | Dónde |
|---|---|---|
| Concepto, retrato de identidad y referencias de movimiento | Google Flow (`flow-mcp`) | `AI_References/`, `docs/mcp-google-flow.md` |
| Props, kits y validación geométrica | Sculta | `assets_src/sculta/` → `assets/models/*.glb` (`tools/sculta/generate_assets.ps1`) |
| Modelo final del personaje, rig y horneado de textura | Blender | `assets/models/`, `assets/textures/`, `tools/bake_texture_blender.py` |
| Pintura manual de texturas | Krita | `assets/textures/` |
| Motor y materiales | Bevy 0.20 + `crates/art_style` | `crates/` |

## Lo que falta para alcanzar el nivel objetivo

- Rig esquelético y clips reales del alien en Blender → glTF → `AnimationPlayer`
  (hoy: piezas rígidas + pose procedural).
- Llevar el alien a todas las dimensiones (hoy solo dim 3).
- Personajes secundarios (PNJ, enemigos, jefes) con la misma biblia.
- Revisión visual humana de cada asset: el modelo actual de IA no ve imágenes,
  así que la valoración estética final es de una persona.
