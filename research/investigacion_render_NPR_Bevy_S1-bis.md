# Renderizado pictórico y surrealista en Bevy 0.20.1

**Investigación técnica y propuesta de spike S1-bis** · 26 de noviembre de 2026

**Alcance:** juego 3D de acción-aventura con Hub y diez dimensiones, Rust + Bevy 0.20.1, WESL/WGSL/wgpu, Windows, Linux/Steam Deck y macOS. Meta: 60 FPS, identidad gráfica original, compatible con un pipeline PBR.

## 0. Resumen ejecutivo y nivel de evidencia

La mejor hipótesis para este proyecto es un NPR híbrido: conservar `ExtendedMaterial<StandardMaterial, StyleExtension>` como base, estabilizar el ruido y el borde fresnel actuales, agregar un detector de bordes geométricos en pantalla como opción de calidad y reservar las siluetas semánticas de alto contraste para elementos importantes. Evitar un JFA global hasta demostrar que se necesitan líneas anchas.

- **[D] Demostrado/documentado:** algoritmo publicado, resultado de terceros o comportamiento especificado por una API. No implica que esté validado en este juego.
- **[R] Recomendación:** decisión de ingeniería o artística derivada de los mecanismos documentados.
- **[NV] No verificado:** integración, rendimiento o calidad pendientes de pruebas locales.
- **[U] Dato del proyecto:** resultado facilitado por el usuario, no auditado independientemente.

[U] El shader actual da p95 ≈14 ms con 60 objetos en Intel UHD 730, sin penalización clara respecto al material sin estilo. No se conoce resolución, backend, definición exacta del tiempo (CPU, GPU o frame), distribución de muestras ni carga de juego. Por eso no es válido concluir que hay exactamente 2,67 ms libres de GPU ni extrapolar a Deck/GTX 1060. Sí es una base prometedora para experimentos A/B.

[D] Bevy 0.20 migró sus shaders a WESL; el ejemplo oficial de material extendido conserva el flujo PBR y permite modificar sus entradas/salidas [1–2]. No reutilizar sin adaptación snippets antiguos de Bevy WGSL. Las funciones de WGSL utilizadas abajo son compatibles conceptualmente con WESL, pero el código ilustrativo no se ha compilado con el proyecto.

## 1. Tabla resumen

Coste **relativo incremental** frente al material actual, no un benchmark: MB = muy bajo; B = bajo; M = medio; A = alto. Depende de cobertura, resolución, complejidad y backend. «Sí» significa priorizar, no que haya superado QA.

| Técnica | Área | Coste relativo estimado [R/NV] | Fuente | Recomendación |
|---|---|---|---|---|
| Fresnel perturbado + suavizado por derivadas | Contorno | MB–B; ALU por fragmento | [3], [8] | Sí |
| Inverted hull | Contorno | B–M; geometría adicional, overdraw | [4] | Probar en héroes |
| Bordes depth/normal, cruz de 4 vecinos | Contorno | M; fullscreen + prepass si falta | [5–7] | Probar global |
| Sobel 3×3 depth/normal | Contorno | M–A; más lecturas | [5–7] | Probar si 4 vecinos no bastan |
| JFA de máscara de objetos | Contorno | M–A; múltiples pases y buffers | [4], [9] | Probar solo si hacen falta bordes anchos |
| fBm con footprint y 2–4 octavas | Textura | B–M; ALU/ruido | [3], [8], [10–11] | Sí |
| Domain warp de baja frecuencia | Textura | B–M; evaluaciones extra | [11] | Probar una etapa |
| Worley F1 / F2−F1 | Textura | M–A; candidatos por celda | [12] | Probar selectivamente |
| Triplanar con mipmaps | Textura | M; 3 muestras por mapa | [11] | Probar para mallas sin UV |
| Pinceladas originales horneadas | Textura | B–M; memoria/muestreo | [13] | Sí, si mejora dirección visual |
| Hatching tonal mipmapped | Textura | M; mapas y blending | [14] | Probar en dimensiones concretas |
| Rampas tonales suaves / warm-cool | Paleta | B; ALU/LUT | [15] | Sí |
| Roles de color + señales redundantes | Paleta | MB–B | [16–18] | Sí |
| Simulación CVD para QA | Paleta | B si GPU; nulo en juego si offline | [19] | Sí (QA) |
| Dithering estable al cuantizar | Textura/paleta | B | [2], [3], [8] | Probar si hay banding |
| Deformación determinista de mallas CPU | Geometría | Coste de carga; bajo en render | [11], [20] | Sí |
| Deformación animada de vértices | Geometría | B–M; por vértice y por pase | [2], [20] | Probar solo en decorado |
| Isosuperficies / marching cubes | Geometría | M–A en generación | [11] | No en S1-bis |
| Filtro pictórico multiescala de pantalla completa | Textura | A probable; múltiples muestras/pases | [13] (principio, no coste) | No por defecto |

## 2. Contornos

### 2.1 Fresnel por material: conservar, no confundir con silueta

[R] Un borde basado en `dot(N,V)` oscurece superficies rasantes; resulta adecuado para tinta interior e irregularidades, pero no dibuja fuera de la silueta ni identifica contactos entre dos mallas. No es el Fresnel físico del BRDF: no sustituir el término especular de PBR.

Usar normales geométricas o suavizadas estables para la tinta, independientes de un normal map de alta frecuencia. Normalizar `N` y `V` en el mismo espacio; decidir si el material es de una o dos caras. Mantener la perturbación anclada al objeto, o al mundo para escenarios estáticos, y aplicar ruido de frecuencia baja. Una perturbación con alta frecuencia en el umbral vuelve el trazo granular y susceptible a shimmering.

Prototipo WGSL/WESL, en etapa fragment, con `noise_centered` en [-0.5,0.5] ya calculado:

```wgsl
fn ink_coverage(n: vec3<f32>, v: vec3<f32>,
                noise_centered: f32, threshold: f32,
                jitter: f32) -> f32 {
    let facing = clamp(dot(normalize(n), normalize(v)), 0.0, 1.0);
    let edge = facing - clamp(threshold + jitter * noise_centered, 0.0, 1.0);
    let aa = max(0.5 * fwidth(edge), 0.0001);
    return 1.0 - smoothstep(-aa, aa, edge);
}
```

[D] `fwidth` obtiene una aproximación de la variación local; las derivadas tienen requisitos de control de flujo uniforme [3]. [NV] Valores de arranque: `threshold=0.18`, `jitter=0.10`; ajustar visualmente. No prometen un ancho fijo en píxeles. Medir a distintas distancias y FOV.

### 2.2 Inverted hull

[D] Una segunda representación de la malla, expandida y con caras frontales descartadas, permite dibujar una silueta exterior [4]. [R] Para un primer prototipo: render de la misma malla con material de tinta sin iluminación y `cull_mode=Front`, expandiendo vértices en espacio objeto o mundo. Usar prueba de profundidad con la escena, evitando que la tinta sobreescriba la geometría frontal; escoger política de escritura de profundidad según orden del pase y oclusión. No duplicar automáticamente las sombras del hull.

- Ventajas: control por personaje, sin framebuffer global adicional, buena legibilidad de una silueta aislada.
- Limitaciones: costuras en vértices duplicados y normales duras, concavidades, intersecciones, caras abiertas, líneas que cambian de grosor según distancia y problemas cerca del plano de corte.
- Mitigación: normales de extrusión suavizadas independientes de normales de iluminación; compensación de proyección para aproximar grosor en píxeles; conservar `w` en clip-space y probar cámara cercana. Replicar skinning/deformación del objeto, no recalcular la pose de forma incoherente.
- Coste: una pasada adicional de geometría para los objetos seleccionados; puede agruparse por instancias, pero sigue existiendo trabajo de vértices/rasterización. No asumir que duplica todo el frame ni que es gratis. Actualizar bounds si la expansión provoca culling incorrecto.

[R] Útil para jugador, jefe o pocos interactivos. No usar indiscriminadamente en todas las mallas procedurales de las diez dimensiones.

### 2.3 Depth/normal edge detection: candidato global

[D] Saito y Takahashi introdujeron realce geométrico mediante buffers y filtros de imagen [5]. Bevy documenta `DepthPrepass` y `NormalPrepass` y un ejemplo de render pass de postprocesado [6–7]. El prepass se ejecuta sobre materiales participantes; si ya existe por otra característica, el coste incremental puede ser menor.

Implementación propuesta:

1. Leer profundidad y normales de la vista. Validar formato, decodificación, proyección, MSAA/resolución y disponibilidad real de la textura. No crear prepass de motion vectors si no se usa.
2. Reconstruir distancia de vista positiva `z` con la inversa de proyección de Bevy; no aplicar un umbral constante directamente a profundidad no lineal/reverse-Z. Tratar cielo/fondo como caso especial.
3. Muestrear cuatro vecinos cardinales con offset de uno o dos píxeles. Empezar con diferencias máximas antes de pasar a Sobel de 8 vecinos.
4. Para cada vecino `i`, calcular `ed_i=abs(z_i-z0)/max(z0,epsilon)` y `en_i=1-clamp(dot(N_i,N0),-1,1)`. Umbralizar ambos suavemente y combinar con `max`. Son heurísticas: ajustar los umbrales a pendientes, profundidad y ruido de normales. Una versión posterior puede compensar el gradiente de profundidad de una superficie inclinada para evitar líneas falsas.
5. Componer tinta con alfa sobre color de escena. Usar la posición reconstruida para una irregularidad espacial de baja frecuencia; si el píxel es cielo, usar una muestra de la superficie vecina. Para anchuras mayores usar dilatación separable o JFA según necesidad.

Pseudocódigo del núcleo, no shader listo para compilar:

```text
for offset in [(1,0),(-1,0),(0,1),(0,-1)]:
    neighbor = load_clamped(pixel + offset)
    depth_edge = max(depth_edge, relative_view_depth_delta(center, neighbor))
    normal_edge = max(normal_edge, 1 - dot(center.normal, neighbor.normal))
mask = max(smoothstep(td0,td1,depth_edge), smoothstep(tn0,tn1,normal_edge))
color = mix(scene_color, ink_color, mask * intensity)
```

[R] No filtrar IDs o profundidad como si fueran colores; comparar texels con `textureLoad` cuando proceda. Usar máscaras/IDs solo si se requiere separar objetos coplanares o asignar prioridades. Normales iguales y profundidad similar no generan borde. La transparencia mezclada y objetos ausentes del prepass no están cubiertos: usar material propio, máscara específica o excluirlos de la tinta. Con normales de alta frecuencia pueden surgir bordes por normal maps; probar una variante de normales geométricas si hace falta.

Integración: adaptar el ejemplo de Bevy 0.20, que gestiona una lectura/escritura alternada del color de vista; no leer y escribir el mismo subrecurso simultáneamente. Componer antes del tonemapping si se quiere tinta que participe en exposición/efectos; después si se quiere color de pantalla controlado. Elegir mediante prueba, antes del HUD para no ensuciar UI, y comprobar orden con AA, bloom y escalado. Mantener un fallback sin postproceso si falta el prepass.

### 2.4 JFA: para contornos realmente anchos y selectivos

[D] Rong y Tan (2006) publicaron una aproximación paralela al transformado de distancia [9]. Golus mostró su aplicación práctica a outlines y comparó enfoques en RTX 2080 Super a 1080p [4]. No son mediciones del hardware objetivo. Su búsqueda directa con radio 10 px rondó 2,7 ms en ese montaje; no es el tiempo de JFA.

[R] Renderizar máscara de los objetos seleccionados con su visibilidad real, sembrar coordenadas de frontera, propagar la semilla más cercana por offsets en saltos decrecientes, calcular distancia al final y componer una línea exterior suave. Para cada salto, el JFA 2D clásico considera hasta nueve candidatos; usar dos texturas ping-pong, nunca in-place. Usar sentinela válida y formato compatible con storage/render textures; consultar capacidades de wgpu antes de elegirlo.

Para un transformado global el número de pases crece como `ceil(log2(max(W,H)))`; a 1280×800 son 11 saltos más inicialización y composición. Una variante de radio limitado puede reducir pases (para 8 px, p. ej. saltos 8,4,2,1), pero no garantiza equivalencia al campo global y debe verificarse en bordes y solapes. Las propagaciones pueden ser aproximadas; JFA+1 añade refinamiento si es necesario. Mantener IDs/profundidad de semilla o máscaras separadas cuando importe la oclusión y evitar revelar enemigos ocultos involuntariamente.

[R] Para 1–2 px es preferible empezar por el filtro local; para líneas de interacción de 6–16 px, comparar dilatación y JFA de máscara selectiva. No incorporar JFA a S1-bis salvo necesidad demostrada.

## 3. Texturas pictóricas, estabilidad y coste

### 3.1 Ruido y escala

- **Value noise:** interpolar valores pseudoaleatorios de las esquinas de una celda. En 3D son ocho esquinas por octava. Usar hash entero de buena calidad o textura de ruido propia; no asumir que `sin` o una tabla son más rápidos en todas las GPU. Interpolación cúbica o quintic para suavidad. [R] Mantener el algoritmo ya medido; el coste principal de fBm se multiplica por octavas.
- **Gradient noise / Perlin:** gradientes en esquinas; más suave en determinadas aplicaciones. [D] GPU Gems analiza diferencias ALU/muestreo de implementaciones [10]; sus tiempos históricos no son modernos. [R] Solo cambiar si mejora arte o rendimiento.
- **Worley:** distancia a puntos celulares; F1 da manchas y F2−F1 aproxima patrones de frontera (no una distancia euclidiana exacta al borde). [D] [12]. Una variante habitual de una semilla por celda consulta 3×3 en 2D o 3×3×3 en 3D; reducir el vecindario puede fallar en casos límite, y una búsqueda exacta depende de distribución y dominio. Comparar distancias cuadradas para minimizar raíces; F2 requiere el segundo mínimo. No usarlo en toda la pantalla sin perfilar.
- **Domain warp:** deformar coordenadas con ruido de baja frecuencia antes de evaluar el patrón principal [11]. [R] Probar una perturbación vectorial con componentes decorrelacionadas y 1–2 octavas de warp; reutilizar el ruido de base cuando sea coherente. Evitar warp recursivo pesado. Las derivadas deben calcularse sobre coordenadas deformadas si se usa su footprint para filtrar.
- **Triplanar:** proyectar sobre XY/XZ/YZ y mezclar según `abs(N)^k` normalizado [11]. Tres muestras por mapa, más si hay normal/roughness adicionales. Para mapas de normales hay que reorientar bases antes de mezclar. No aplicar triplanar al ruido 3D puro, que ya carece de costuras UV. Usar UV para personajes, triplanar para rocas/terreno sin unwrap cómodo.

### 3.2 fBm adaptativo a huella de píxel

[D] El antialiasing de texturas procedurales requiere considerar el área representada por el píxel [8]; WGSL dispone de `dpdx/dpdy/fwidth` [3]. [R] Atenuar octavas cuya celda ocupa menos de unos pocos píxeles, en vez de aumentar muestras. Ejemplo ilustrativo: se supone `value_noise3()` existente, centrado en [−0.5,0.5].

```wgsl
fn filtered_fbm(p: vec3<f32>) -> f32 {
    let rho = max(length(dpdx(p)), length(dpdy(p)));
    var freq = 1.0;
    var amp = 0.5;
    var result = 0.0;
    for (var i = 0u; i < 4u; i += 1u) {
        let weight = 1.0 - smoothstep(0.25, 0.5, rho * freq);
        result += amp * weight * value_noise3(p * freq);
        freq *= 2.0;
        amp *= 0.5;
    }
    return result;
}
```

[NV] Es una heurística, no un filtro analítico exacto ni garantía de reducción de ALU: el bucle evalúa cuatro ruidos aunque el peso sea cero. Comparar variantes estáticas de 2/3/4 octavas y, solo si conviene, terminación anticipada sin derivadas dentro del control divergente. No renormalizar por pesos restantes sin analizar popping; la amplitud de detalle debe desaparecer hacia su media. Usar mipmaps/aniso para mapas de textura y `textureSampleGrad` cuando la transformación de UV requiera derivadas explícitas. No intentar arreglar una textura mal filtrada solo con MSAA.

### 3.3 Apariencia pictórica sin pasar por un filtro caro

[D] Hertzmann estudió pinceladas curvas de distintos tamaños [13]; es una referencia de composición y escala, no evidencia de coste de un shader PBR en tiempo real. Praun et al. demostraron hatching coherente con mapas tonales mipmapped [14].

[R] Construir tres escalas originales: grandes masas de color, pinceladas alargadas orientadas por UV/dirección de superficie y grano fino moderado. Empezar con 1 textura tileable de pinceladas generada internamente (mipmaps) o ruido anisotrópico, no con cientos de trazos individuales por píxel. Aplicar un multiplicador acotado a `base_color.rgb` antes de PBR, variación pequeña de rugosidad y, si se desea, una modulación tonal después de iluminación. Evitar ruido agresivo en metalness, normales o emisión. Conservar sombras, AO y respuesta a luces.

Para hatching: crear 3–5 tonos originales con trazos anidados (un tono oscuro conserva trazos del claro), interpolar entre dos niveles según iluminación y usar mipmaps. En personajes el patrón debe seguir la pose; para mallas estáticas, usar coordenadas de objeto/mundo según continuidad deseada. No animar el hash con el número de frame. Una textura que se mantiene fija en mundo se desliza sobre personajes móviles: usar UV, posición local/rest o atributos deformados coherentes con skinning. Verificar instancias, escalas no uniformes y precisión a grandes coordenadas.

### 3.4 Banding vs aliasing

Aliasing es muestreo insuficiente (parpadeo, moiré). Banding son escalones de cuantización en gradientes. Para el primero: footprint, mipmaps, AA de umbral y transiciones suaves. Para el segundo: conservar precisión lineal/HDR hasta tonemapping, evitar cuantizaciones repetidas y activar debanding/dither ya existente si aplica [2]. Si se desea un look toon, las bandas artísticas pueden conservarse con transiciones suavizadas; no confundirlas con un defecto.

[R] No sumar dither animado a cada material. Si hace falta, usar un dither estable de amplitud aproximada a un LSB del destino SDR de 8 bits, en el lugar correcto del pipeline (no 1/255 HDR lineal indiscriminadamente) y comprobar interacción con TAA. No adoptar texturas o patrones de terceros; generar los propios.

## 4. Paletas saturadas con jerarquía de gameplay

### 4.1 Separar color, iluminación y significado

[D] Gooch et al. propusieron usar variación cromática junto con luminancia para transmitir forma sin consumir todos los extremos tonales [15]. [R] Aplicar el principio, no copiar su estilo: mantener PBR, probar una rampa propia suave de sombras frías/cálidas y reservar claros/oscuros extremos para señales relevantes. Evitar que una rampa global altere los colores semánticos sin control.

Trabajar en tres capas: paleta de material en espacio lineal; iluminación y niebla de la dimensión; señal semántica (enemigo, plataforma, riesgo, interacción). Definir las paletas en sRGB para el artista y convertir a lineal al entrar al shader una sola vez. Evaluar el resultado tras exposición, tonemapping y grading, no solo en el selector de color. Verificar HDR aparte.

Para SDR/sRGB, la luminancia relativa se obtiene de los canales **linealizados**:

```text
c_linear = c_srgb / 12.92                       si c_srgb <= 0.04045
c_linear = ((c_srgb + 0.055) / 1.055)^2.4         en otro caso
Y = 0.2126 R_linear + 0.7152 G_linear + 0.0722 B_linear
contrast = (max(Y_a,Y_b)+0.05)/(min(Y_a,Y_b)+0.05)
```

[D] WCAG 2.2 define estas métricas y criterios para contenido web [18]; Xbox aporta criterios específicos de juego [16–17]. [R] Usar 4.5:1 como referencia para texto normal y 3:1 para iconos/UI esenciales, según el contexto del criterio aplicable. Para siluetas 3D, 3:1 es un objetivo heurístico cuando sea viable, no un requisito normativo universal ni garantía perceptual. Medir sobre el contorno local del personaje, no sobre un color promedio del nivel. Si falla, añadir fondo/halo, cambiar la luminancia de la tinta o reducir detalle del entorno.

### 4.2 Contrato visual transversal a las diez dimensiones

Ejemplo de roles propuestos, no paleta validada. Los matices pueden variar por dimensión manteniendo gramática visual, controles y símbolos. No fijar una combinación RGB como «segura para daltónicos» sin pruebas.

| Rol | Identidad visual propuesta | Señal no dependiente del color |
|---|---|---|
| Jugador | Luminancia separada del fondo; contraste adaptado al entorno | Silueta reconocible, halo opcional |
| Enemigo | Acento cálido/violeta según entorno | Silueta angular, indicador de amenaza |
| Plataforma transitable | Superficie relativamente uniforme | Borde superior continuo o patrón estable |
| Interacción | Acento de alto contraste configurable | Icono/forma y prompt contextual |
| Peligro | Acento cálido o alternativo | Triángulo, rayas diagonales, audio/háptica opcionales |
| Fondo | Saturación variable, valores tonales agrupados | Menor densidad de detalle cerca de objetivos |

[R] Usar un `DimensionStyleProfile` de datos con paleta, curva tonal, intensidad de grano, rango de contraste de tinta y límites de animación. Separar `GameplayVisualRole` de la identidad cromática del material. Hacer que los overrides de accesibilidad se apliquen después de los perfiles, sin cambiar colisiones ni reglas. Mantener saturación alta en masas grandes y reducir frecuencia/contraste de detalles cuando compitan con señales.

### 4.3 Daltonismo y pruebas

[D] Machado, Oliveira y Fernandes publicaron un modelo de simulación de deficiencia de visión cromática validado experimentalmente [19]. Es herramienta de evaluación, no una corrección automática para todos los usuarios.

[R] Crear vistas de QA en escala de grises y simulación protan/deutan/tritan con diferentes severidades, aplicadas al color final en el espacio adecuado al modelo. Ofrecer colores personalizables de roles y un modo de alto contraste; no limitarse a recolorear toda la imagen con una matriz. Probar con personas con deficiencias cromáticas y en pantalla pequeña, brillo bajo y reflejos. Comparar tiempo de identificación, errores de selección y éxito en puzles que dependen del color; añadir forma/patrón/audio si falla.

## 5. Geometría procedural surrealista

### 5.1 Generación de malla determinista en Rust

[D] Bevy expone construcción de `Mesh`, atributos de vértice, índices y cálculo de normales [20]. GPU Gems presenta terrenos por campos de densidad, deformación de coordenadas y extracción de superficie [11]. Su implementación DX10 no es una receta portable directa a WGSL/wgpu.

[R] Empezar por mallas CPU generadas al cargar una dimensión, con semilla, caché y parámetros serializables. Generadores propios: esferas lobuladas, túneles torcidos, pilares orgánicos y archipiélagos de formas repetibles. Ejemplo de ecuación radial para una esfera unitaria `u`:

```text
p(u) = center + u * radius * (1 + a * noise(u*f + seed))
```

Usar ruido centrado y amplitud acotada; para empezar `a=0.10–0.25`, `f=1.5–3` si la entrada es la esfera normalizada. Estas son semillas artísticas propuestas, no constantes físicas. Combinar torsión por altura y escala anisótropa; mantener radios positivos, topología consistente, evitar auto-intersecciones.

Pipeline de referencia:

1. Crear topología base (icosfera, rejilla, anillos de un tubo) e índices triangulares.
2. Evaluar deformación por vértice; calcular AABB y actualizar bounds.
3. Calcular normales suaves para volumen orgánico o separar vértices por cara y calcular normales planas para low-poly. Las discontinuidades pueden aumentar vértices reales. Generar tangentes solo cuando hagan falta.
4. Aplicar colores de vértice o coordenadas locales, asignar material extendido y collider simplificado.
5. Crear LODs con la misma semilla/silueta y reducir detalle, reutilizar mallas/materiales e instanciar si procede; medir transiciones y número de draw calls.

No deformar libremente una plataforma crítica después de construir su collider. En carreras usar corredor estable; en plataformas preservar planos de contacto; en sigilo preservar oclusores; en shooter mantener hitboxes coherentes; en ritmo no cambiar señales temporales por deformaciones decorativas. Para decoración animada en vertex shader, replicar deformación donde corresponda en depth/normal prepass y sombras, actualizar bounds conservadores y normales/tangentes (según método). La GPU no actualiza automáticamente los colliders CPU.

### 5.2 Isosuperficies y formas complejas

[R] Si una dimensión requiere cuevas y superficies fusionadas, explorar campos implícitos/SDF con uniones suaves y extracción marching cubes en CPU por chunks; controlar celdas, vértices, memoria y costuras. Generar offline o en tareas de carga; no reconstruir volúmenes completos por frame. Reservar compute GPU para un spike independiente que mida escritura/lectura de buffers, sincronización y portabilidad. Para S1-bis, la deformación de primitivas es suficiente.

### 5.3 Blender → GLB → Bevy

[D] Blender y Khronos documentan el intercambio glTF 2.0 de mallas/materiales PBR [21–22]. Los nodos arbitrarios de Blender no se convierten automáticamente a WESL.

[R] Proceso:

- Modelar y deformar con Geometry Nodes/modificadores originales; realizar instancias cuando el exportador no pueda conservarlas según el formato objetivo. Aplicar transformaciones según convención del proyecto y comprobar escala/ejes en una escena de referencia.
- Hornear pinceladas, AO o máscaras propias si se necesitan. Mantener base color en sRGB y datos de roughness/metallic/normal en espacio de datos, respetando canales glTF.
- Exportar GLB con triangulación, normales, UV, colores de vértice y animaciones si aplica; comprobar normales duras, costuras y material de dos caras.
- Importar mediante `AssetServer`/escena glTF y convertir las referencias a `StandardMaterial` en materiales extendidos conservando texturas y parámetros base; hacer la conversión una vez al cargar, cachear por material/perfil. No añadir componentes duplicados de material de forma que se renderice dos veces. Definir metadatos de roles/estilo en sidecar o extras soportados y probar el camino de importación concreto.
- Validar cantidad de triángulos/vértices después de exportar, materiales, orientación de normales, colisión y transparencia. Mantener `.blend` fuente y GLB generado versionados según pipeline de assets.

## 6. Accesibilidad y reducción de estímulos

[D] Xbox XAG 102, 103 y 118 abordan contraste, canales redundantes y fotosensibilidad [16–17,23]. WCAG 2.2 ofrece umbrales de destellos de referencia [18,24], pero no sustituye una evaluación de videojuegos.

[R] Diseñar para que el modo predeterminado también reduzca riesgos. Evitar destellos repetidos a pantalla completa, alternancias rojas intensas, inversiones de color, patrones de alto contraste en movimiento y strobe sincronizado con ritmo. Como límite conservador de diseño, no permitir más de tres destellos generales o rojos en cualquier ventana móvil de un segundo, y preferir ninguno intencional de alta intensidad. La frecuencia por sí sola no basta: magnitud, área, color y HDR importan. No declarar que el producto es seguro por cumplir un simple límite.

| Ajuste | Comportamiento propuesto |
|---|---|
| Intensidad artística 0–100% | Interpolar grano, warp, tinta decorativa y grading; preservar señales jugables |
| Reducir movimiento | Desactivar distorsión de pantalla, pulsación/ruido animado, shake decorativo |
| Reducir destellos | Sustituir flashes por cambios suaves, partículas no estroboscópicas, audio/indicadores |
| Alto contraste | Simplificar fondo local, reforzar contorno de roles esenciales |
| Colores personalizados | Configurar jugador, enemigo, peligro, interacción; mantener formas redundantes |
| Calidad gráfica | Seleccionar octavas/postprocesos sin desactivar opciones de accesibilidad |

Para modo ritmo, usar señales visuales continuas (anillo que se cierra, barra temporal) y audio/háptica opcionales, con ventanas temporales iguales al modo normal. Para efectos de daño, preferir icono o borde persistente suave a flash blanco/rojo. Centralizar composición de efectos: varios destellos individualmente aceptables pueden resultar problemáticos juntos. Persistir opciones, hacerlas accesibles antes de jugar y probar transiciones del Hub.

QA: capturar secuencias de gameplay a máxima carga de FX, cambios de dimensión, combos, velocidad de cámara, pantallas SDR/HDR; aplicar una herramienta validada de análisis de destellos y patrones (p. ej. servicio profesional PSE). Una captura o un contador interno no certifica cumplimiento. No exponer deliberadamente a participantes fotosensibles a escenas no evaluadas.

## 7. Rendimiento: Steam Deck / GTX 1060 a 60 FPS

### 7.1 Modelo de coste y presupuesto

[D] Steam Deck usa una pantalla de 1280×800 [25]. [R] Usar esa resolución nativa como prueba primaria, y 1920×1080 para GTX 1060. Registrar variante de 3/6 GB, modelo Deck LCD/OLED, potencia, driver y backend; en macOS registrar chip/Metal y no equiparar resultados a Vulkan. No hay mediciones locales de esos dispositivos en esta investigación.

60 FPS = 16,67 ms por frame. CPU y GPU pueden solaparse: no sumar CPU+GPU como si siempre fueran secuenciales. Medir ambos, latencia y presentación. Propuesta inicial de presupuesto de GPU total, a confirmar con la escena real:

| Grupo de trabajo GPU | Techo orientativo [R/NV] |
|---|---:|
| Sombras y prepass | 2,5 ms |
| Geometría opaca/PBR, incluido estilo material | 6,5 ms |
| Contornos fullscreen y FX de estilo adicionales | 1,0 ms |
| Transparencias, partículas y gameplay FX | 2,0 ms |
| Tonemapping, AA, UI y composición | 2,0 ms |
| Reserva | 2,67 ms |
| Total | 16,67 ms |

Son objetivos de asignación, no resultados, y no se suman a los 14 ms actuales. El coste incremental total del estilo (material + prepass extra + contorno + composición) debe medirse aparte con una ablación.

**Modelo de operaciones:** 1280×800 = 1,024 millones de píxeles; 1080p = 2,074 millones, 2,025× más. Una cruz de 4 vecinos con centro requiere hasta 5 lecturas de profundidad y 5 de normales por píxel, además del color y escritura. A 800p son 10,24 millones de lecturas lógicas depth/normal por frame; no equivalen a tráfico DRAM real por cachés y formatos. Un JFA global de 11 pases a 800p con 9 candidatos implica hasta ~101 millones de lecturas lógicas de semillas más escrituras. Dos buffers de semillas de 8 bytes/píxel serían ~16,4 MB (decimal), sin máscara ni destino. A media resolución lineal hay un cuarto de píxeles, pero pierde líneas finas: probar upsample guiado por profundidad si necesario. No convertir estas cifras a ms sin perfilador.

### 7.2 Presets candidatos

| Perfil | Material | Contorno | Notas |
|---|---|---|---|
| Bajo / fallback | 2 octavas, filtrado, sin warp caro | Fresnel; hull selectivo si rentable | Menos ruido; señales siempre visibles |
| Medio / Deck | 3 octavas filtradas, warp opcional | Cruz depth/normal si pasa presupuesto | 800p, AA configurable |
| Alto / PC | 4 octavas, warp y detalles selectivos | Cruz/Sobel según calidad; JFA selectivo opcional | 1080p; no activarlo sin benchmark |

[NV] Ningún preset tiene 60 FPS confirmado. La GTX 1060 y Deck pueden ser limitados por CPU, memoria, fragmentos, sombras o ancho de banda de manera distinta. Un postproceso puede ganar frente al hull con muchos objetos visibles y perder con pocos objetos o sin prepass previo. Los presets deben poder elegirse manualmente; no atar accesibilidad a calidad.

### 7.3 Instrumentación y procedimiento reproducible

[D] Bevy documenta `RenderDiagnosticsPlugin`, spans de GPU/CPU y estadísticas [26]. La página localizada para ese plugin se identificó como 0.20.0 y señala GPU timestamps/estadísticas en Vulkan/DX12, con CPU únicamente en Metal y otros backends; confirmar el comportamiento real de 0.20.1 antes de depender de estos datos. wgpu permite medir pases mediante timestamp queries si el dispositivo habilita las features requeridas; resolver/copy a buffer de lectura y convertir ticks con `Queue::get_timestamp_period` [27]. No bloquear cada frame esperando readback; usar anillo de buffers. En macOS usar además las herramientas de profiling de Metal/Xcode si los timestamps no están disponibles por Bevy. Medir CPU no sustituye a GPU.

Protocolo [R]:

- Fijar build release, `Cargo.lock`, escena/semilla, cámara reproducible, resolución interna, AA, sombras, lights, número de partículas, LOD, backend, drivers y modo energía. Desactivar VSync/cap solo para medir margen de rendimiento; repetir con presentación normal para evaluar pacing. Precalentar shaders/pipelines (p. ej. 30–60 s) y separar stutter de primera visita/carga.
- Ejecutar al menos tres repeticiones de 60 s por variante, alternando el orden A/B. En Deck incluir una prueba sostenida de 10–15 min para observar temperatura/potencia y frecuencia. Registrar muestras por frame sin eliminar picos arbitrariamente; anotar compilación y streaming.
- Escenas: referencia 60 objetos; 300 y 1000 objetos visibles como estrés propuesto (no requisitos confirmados); cámara cercana con cobertura alta, interior/oclusiones, exterior de gran profundidad; una escena representativa de cada mecánica con partículas y UI, y transición Hub/dimensión. El número de objetos por sí solo no mide la cobertura ni los draw calls.
- Variantes: A0 StandardMaterial; A1 shader actual; A2 fresnel filtrado; A3 fBm filtrado; A4 combinación + warp; B0 prepass sin post; B1 depth-only; B2 depth+normal; B3 hull en los mismos objetivos; B4 JFA selectivo solo si requerido. Si ya hay prepass, mantenerlo constante en la comparación pertinente. Mantener una prueba extremo a extremo con cada configuración real.
- Registrar frame time CPU/GPU/presentación p50/p95/p99 y fracción superior a 16,67 ms; tiempo de sombras/prepass/main pass/post; draw calls, instancias, triángulos, fragment invocations si disponibles; memoria VRAM/RAM, temperaturas y clocks. Registrar resolución y cobertura de pantalla. FPS promedio solo no basta.
- Herramientas: `RenderDiagnosticsPlugin`, `DiagnosticsStore`, spans personalizados, timestamp queries; RenderDoc para inspección de pases/capturas en backends soportados y profiler nativo para GPU (evitar comparar tiempos capturados con tiempos normales sin advertencia). En Steam Deck observar pacing y consumo mediante overlay del sistema.

**Puerta de aceptación sugerida [R/NV]:** en hardware objetivo y escenas representativas, p95 de frame <=16,67 ms y p99 <=20 ms como objetivo secundario (no equivale a 60 FPS bloqueados); informar porcentaje de frames fuera de 16,67 y exigir p99 <=16,67 si la meta contractual es 60 FPS estrictos. GPU p95 <=14 ms como objetivo de margen, no como hecho actual. Incremento GPU p95 del material optimizado <=0,3 ms respecto a A1 en escena base y efecto combinado nuevo <=1,0 ms frente a A1, incluyendo prepass adicional. Comparar distribuciones y ruido de medición; si no son separables, reportar «indistinguible», no cero. Si una variante supera presupuesto, conservar fallback y no promoverla a predeterminada.

QA visual: grabar secuencias idénticas de cámara (paneo, zoom, giro, FOV variable), capturar estáticos/objetos animados, comparar parpadeo, discontinuidades de tinta, lectura de siluetas, detalle subpíxel, clipping y visibilidad detrás de paredes. Registrar artefactos por escena y comparar a resolución final. Validar señales con pruebas de usuarios; no sacrificar lectura por ganar una fracción de milisegundo.

## 8. Candidatos para nuestro spike S1-bis

Orden por impacto/esfuerzo relativo, tomando como supuesto que la infraestructura del material ya funciona. Cada experimento debe tener toggle/variante y métricas. No requiere reescribir el renderer.

| Prioridad | Mejora | Impacto esperado | Esfuerzo estimado | Criterio de salida |
|---|---|---|---|---|
| 1 | Fresnel antialias con `fwidth`, ruido estable de baja frecuencia | Alto en estabilidad, bajo riesgo | Bajo | Menos shimmering; sin regresión visible de línea ni coste distinguible excesivo |
| 2 | fBm filtrado por footprint y variantes 2/3/4 octavas | Alto en movimiento/distancia | Bajo–medio | Sin moiré persistente; elegir preset por tiempos y detalle |
| 3 | Anclaje local/rest para móviles + reutilización de ruido | Alto en personajes; evita deslizamiento | Medio | Textura adherida al personaje; comparar ALU y prepass/deformación |
| 4 | Modulación tonal/pictórica acotada y controles de estilo/roles | Alto en identidad y legibilidad | Medio | PBR/luces intactos; modo reducido y señales distinguibles |
| 5 | Contorno depth/normal 4 vecinos opcional | Alto en silueta; coste incierto | Medio–alto | Mejor borde externo/contacto; coste total del efecto dentro del presupuesto; fallback intacto |

### Entregables técnicos por candidato

1. **S1B-01:** reemplazar umbral duro de tinta; añadir parámetros `ink_threshold`, `ink_jitter`, `ink_strength` y frecuencia de jitter. Probar geometría curva, plana, low-poly y cámara cercana. No añadir un hash temporal.
2. **S1B-02:** incorporar filtro de octavas y especializaciones estáticas o variantes de pipeline según calidad. Confirmar uniformidad de derivadas en todas las variantes; comparar contra A1 en cámara móvil y objetos minúsculos. Si cuesta más sin mejora suficiente, usar textura propia mipmapped o menos octavas.
3. **S1B-03:** separar `World` (escenario) de `Local/Rest/UV` (móviles). Investigar si el vertex output actual ya expone coordenadas útiles antes de añadir varyings. Para malla skinned, comprobar que invertir la transformación mundial no basta para recuperar posición de reposo. Compartir ruido de frecuencia baja para tinta/pintura solo cuando no produzca correlación visual indeseada.
4. **S1B-04:** crear un perfil de dimensión y controles globales; modular albedo/rugosidad con límites y probar una rampa tonal suave; añadir warp de una etapa como toggle experimental si queda margen. Asegurar que intensidad 0 devuelve la base PBR para decoración y conserva señales de accesibilidad. Revisar SDR y HDR.
5. **S1B-05:** prototipo de postprocesado con variantes depth-only y depth+normal, composición opcional por cámara. Separar coste del prepass y del filtro. No incorporar JFA ni cambiar a deferred exclusivamente por el efecto sin comparar el coste de todo el pipeline.

### Integración propuesta y decisiones fuera del spike

Nombres ilustrativos, no rutas existentes inspeccionadas:

```text
style/
  mod.rs                 # plugin, settings y perfiles de dimensión
  material.rs            # StyleExtension y conversión de materiales
  profiles.rs            # roles y overrides de accesibilidad
  shaders/
    style_material.wesl  # PBR + tinta + textura
    style_noise.wesl     # ruido filtrado y variantes
    style_outline.wesl   # opcional, fullscreen
  outline.rs             # solo si S1B-05 supera pruebas
  benchmark.rs           # escena/recorrido y exportación de métricas
```

Mantener layouts de uniforms alineados con WGSL y derivaciones de Bevy; verificar bindings e imports contra versión fijada. El material debe aplicar modificaciones de entradas antes de `apply_pbr_lighting` y, si corresponde, cambios de color tras iluminación antes del procesamiento de salida que usa el ejemplo oficial. Comprobar rutas forward/deferred: una modificación de color posterior a iluminación en forward no se traslada automáticamente a deferred. Para S1-bis conservar el renderer existente; no introducir una dependencia nueva sin evaluación de licencia, versión y coste.

Dejar JFA, hatching complejo, marching cubes y filtros pictóricos fullscreen para spikes posteriores. Si S1B-05 falla, el camino base sigue siendo fresnel mejorado + hull selectivo (si éste pasa su A/B). La identidad debe venir de una gramática propia de líneas, masas tonales, mallas y patrones, no de reproducir una serie ni de incorporar sus recursos.

## 9. Referencias verificables

Las referencias se vinculan mediante identificadores utilizados en las secciones. Se emplean principios y paráfrasis, no código ni assets de terceros. Fecha de consulta: 26-11-2026. Las páginas `latest` pueden cambiar; fijar las APIs del proyecto con `Cargo.lock` y documentación de la versión correspondiente.

1. Bevy Engine (2026), [Bevy 0.20 — release notes, WESL](https://bevy.org/news/bevy-0-20/). Documentación oficial.
2. Bevy Engine, [Extended Material](https://bevy.org/examples/shaders/extended-material/). Ejemplo oficial de extensión PBR en WESL.
3. W3C (2026), [WebGPU Shading Language, CR Draft 2026-10-21](https://www.w3.org/TR/2026/CRD-WGSL-20261021/). Derivadas, uniformidad, funciones de muestreo; especificación en evolución.
4. Ben Golus (2020), [The Quest for Very Wide Outlines](https://bgolus.medium.com/the-quest-for-very-wide-outlines-ba82ed442cd9). Artículo técnico con mediciones en Unity/RTX 2080 Super, no transferibles directamente; incluye hull y JFA.
5. Saito, T.; Takahashi, T. (1990), *Comprehensible Rendering of 3-D Shapes*, SIGGRAPH. [DOI: 10.1145/97880.97901](https://doi.org/10.1145/97880.97901).
6. Bevy, [Core pipeline: prepass](https://docs.rs/bevy/latest/bevy/core_pipeline/prepass/index.html). Resultado consultado identificado como Bevy 0.20.1.
7. Bevy, [Post Processing — Custom Render Pass](https://bevy.org/examples/shaders/custom-post-processing/). Ejemplo oficial.
8. GPU Gems (2004), [Ch. 24: High-Quality Filtering](https://developer.nvidia.com/gpugems/gpugems/part-iv-image-processing/chapter-24-high-quality-filtering) y [Ch. 25: Fast Filter-Width Estimates with Texture Maps](https://developer.nvidia.com/gpugems/gpugems/part-iv-image-processing/chapter-25-fast-filter-width-estimates-texture-maps). Fundamentos de filtrado.
9. Rong, G.; Tan, T.-S. (2006), *Jump Flooding in GPU with Applications to Voronoi Diagram and Distance Transform*, I3D, pp. 109–116. [DOI: 10.1145/1111411.1111431](https://doi.org/10.1145/1111411.1111431).
10. Green, S. (2005), [Implementing Improved Perlin Noise](https://developer.nvidia.com/gpugems/gpugems2/part-iii-high-quality-rendering/chapter-26-implementing-improved-perlin-noise), GPU Gems 2, ch. 26.
11. Geiss, R. (2007), [Generating Complex Procedural Terrains Using the GPU](https://developer.nvidia.com/gpugems/gpugems3/part-i-geometry/chapter-1-generating-complex-procedural-terrains-using-gpu), GPU Gems 3, ch. 1. Ruido multiescala, warp, triplanar y mallas implícitas.
12. Worley, S. (1996), *A Cellular Texture Basis Function*, SIGGRAPH. [DOI: 10.1145/237170.237267](https://doi.org/10.1145/237170.237267).
13. Hertzmann, A. (1998), *Painterly Rendering with Curved Brush Strokes of Multiple Sizes*, SIGGRAPH, pp. 453–460. [DOI: 10.1145/280814.280951](https://doi.org/10.1145/280814.280951).
14. Praun, E.; Hoppe, H.; Webb, M.; Finkelstein, A. (2001), [Real-Time Hatching](https://gfx.cs.princeton.edu/pubs/Praun_2001_RH/index.php), SIGGRAPH, pp. 579–584. Página de los autores.
15. Gooch, A.; Gooch, B.; Shirley, P.; Cohen, E. (1998), *A Non-Photorealistic Lighting Model for Automatic Technical Illustration*, SIGGRAPH, pp. 447–452. [DOI: 10.1145/280814.280950](https://doi.org/10.1145/280814.280950).
16. Microsoft, [Xbox Accessibility Guideline 102: Contrast](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/102).
17. Microsoft, [Xbox Accessibility Guideline 103: Additional channels for visual and audio cues](https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/103).
18. W3C, [Web Content Accessibility Guidelines 2.2](https://www.w3.org/TR/WCAG22/). Referencia de contraste y flashes para contenido web; aplicar a 3D como guía, no certificación.
19. Machado, G. M.; Oliveira, M. M.; Fernandes, L. A. F. (2009), *A Physiologically-Based Model for Simulation of Color Vision Deficiency*, IEEE TVCG, 15(6), 1291–1298. [DOI: 10.1109/TVCG.2009.113](https://doi.org/10.1109/TVCG.2009.113), [PubMed](https://pubmed.ncbi.nlm.nih.gov/19834201/).
20. Bevy, [Mesh API](https://docs.rs/bevy/latest/bevy/mesh/struct.Mesh.html). Resultado consultado identificado como 0.20.1.
21. Blender, [glTF 2.0 export — Manual](https://docs.blender.org/manual/en/latest/addons/scene_gltf2.html). Materiales, normales, UV y exportación.
22. Khronos Group, [PBR in glTF](https://www.khronos.org/gltf/pbr). Especificación de referencia de intercambio: [glTF 2.0 HTML](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html).
23. Microsoft, [Xbox Accessibility Guideline 118: Photosensitivity](https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/118).
24. W3C, [Understanding SC 2.3.1: Three Flashes or Below Threshold](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold).
25. Valve, [Steam Deck — Technical Specifications](https://www.steamdeck.com/en/tech/deck).
26. Bevy, [RenderDiagnosticsPlugin](https://docs.rs/bevy/latest/bevy/render/diagnostic/struct.RenderDiagnosticsPlugin.html). La versión mostrada por el resultado recuperado fue 0.20.0; verificar API y soporte de backend en 0.20.1.
27. wgpu, [Timestamp queries example](https://wgpu.rs/doc/wgpu_examples/timestamp_queries/index.html) y [QueryType](https://wgpu.rs/doc/wgpu/enum.QueryType.html). Ejemplo/API actual, no necesariamente la versión transitiva exacta de Bevy 0.20.1.

### Limitaciones de la investigación

No se ha inspeccionado el repositorio ni el código de `StyleExtension`, no se ha compilado ningún snippet, no se han ejecutado pruebas GPU y no hay capturas del arte existente. Los umbrales, presupuestos, presets, escenarios de estrés y estructura propuesta son decisiones de ingeniería para validar, no resultados experimentales. No fue posible abrir por URL directa las páginas de documentación versionada de prepass/diagnósticos; se utilizaron los resultados de documentación accesibles, con la diferencia de versión explicitada. Las páginas de domain warping/fBm de Iñigo Quílez devolvieron restricciones de acceso, por lo que no se usaron como evidencia: la referencia de warp es GPU Gems. No se reproducen cifras JFA de gráficos no disponibles como datos textuales. No se ha realizado una evaluación formal de accesibilidad ni una certificación de seguridad fotosensible.

**Decisión final recomendada:** ejecutar primero S1B-01 a S1B-04 y mantener S1B-05 experimental. Promover el contorno geométrico global solo si mejora la lectura del juego y supera los límites de coste en las tres plataformas objetivo. Si falla, conservar el material base mejorado como ruta de producción.
