# Prompt de investigación: estilo visual psicodélico legible para un juego 3D en Bevy

## Contexto

Desarrollo un juego 3D de acción-aventura y puzles en Rust + Bevy 0.20.1
(PC: Windows, Linux/Steam Deck, macOS). El Hub es un espacio de exploración libre
y hay 10 dimensiones con mecánicas distintas (shooter, carreras, sigilo, ritmo,
plataformas, puzles).

La estética se inspira en la animación psicodélica tipo The Midnight Gospel, pero
debe ser **propia** (sin copiar personajes, assets ni marca). Pilares ya definidos:

- Contornos irregulares dibujados a mano.
- Texturas pictóricas.
- Paletas saturadas.
- Geometría procedural surrealista.

Ya tengo un material propio (`ExtendedMaterial<StandardMaterial, StyleExtension>`)
con un shader WESL que hace: textura pictórica con fbm de ruido de valor en
espacio de mundo y contorno por fresnel perturbado por ruido. Medido en una GPU
integrada Intel UHD 730: p95 ~14 ms con 60 objetos, sin penalización clara frente
a la escena sin estilo.

## Lo que necesito de la investigación

Recopila **técnicas concretas, verificables y con fuente** para conseguir ese look
en un renderizador PBR moderno (Bevy/wgpu/WGSL), priorizando:

1. **Contornos**: técnicas de outline (inverted hull, depth/normal edge detection en
   post-proceso, fresnel por material, JFA), sus ventajas/limitaciones y su costo GPU.
   ¿Cuál conviene en un juego con muchos objetos y cámara libre?
2. **Texturas pictóricas**: noise functions baratas (fbm, worley, domain warping,
   triplanar), painterly shading, hatching, y cómo evitar aliasing y banding.
3. **Paletas saturadas legibles**: cómo mantener lectura de gameplay (jugador,
   enemigos, plataformas) con colores saturados; contraste, luminancia y daltonismo.
4. **Geometría procedural surrealista**: generación de mallas deformadas, low-poly
   estilizado, cómo exportar/importar desde Blender si hace falta.
5. **Legibilidad y accesibilidad**: reducción de destellos (foto-sensibilidad),
   opciones de intensidad del estilo, modo daltónico.
6. **Rendimiento**: qué técnicas caben en Steam Deck / GTX 1060 a 60 FPS, y qué
   medirías para decidir.

## Formato de salida esperado

Un documento en Markdown con:

- Tabla resumen: técnica | dónde se aplica (contorno/textura/paleta/geometría) | costo relativo | fuente | recomendación (sí/no/probar).
- Secciones detalladas por área con descripción de la técnica y referencias.
- Un apartado final "candidatos para nuestro spike S1-bis" con 3-5 mejoras concretas
  al shader actual, ordenadas por impacto/esfuerzo.

## Restricciones

- Fuentes verificables (documentación de WGSL/wgpu, artículos técnicos, papers).
- Distingue claramente "demostrado" de "opinión" o "no verificado".
- Nada de assets ni estilos de terceros copiados: solo técnicas.
