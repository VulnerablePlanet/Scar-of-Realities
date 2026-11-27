# Tests visuales deterministas de Bevy 0.20.1 en GitHub Actions sin GPU física

## Estado verificado de Bevy, wgpu y WESL

Bevy **0.20.1 existe y fue publicado el 28 de octubre de 2026**. La documentación de `docs.rs` para esa versión expone `Screenshot::primary_window()`, `DepthPrepass`, `NormalPrepass` y `ExtendedMaterial`; el release de GitHub también identifica `v0.20.1` como la versión publicada el 28 de octubre. citeturn408946search3turn769098search0

En Bevy 0.20.1, `Screenshot::primary_window()` sigue siendo una API válida. `Screenshot` es un componente que se instancia en una entidad y dispara `ScreenshotCaptured` de forma asíncrona; el ejemplo documentado es exactamente el patrón `commands.spawn(Screenshot::primary_window()).observe(...)`. Esto importa para CI porque no conviene terminar el proceso en el mismo frame en que se solicita la captura: hay que esperar al observer o usar el mecanismo de CI de Bevy para programar captura y salida en frames separados. citeturn182524search4

Bevy 0.20 depende de **wgpu 30**; concretamente `bevy_render 0.20.1` declara `wgpu = "^30"` y `wgpu-types = "^30"`. La versión actual que satisface esa restricción es `wgpu 30.0.1`, pero el dato contractual de Bevy es la serie `30.x`, no un pin estricto a `30.0.1`, salvo que el `Cargo.lock` de tu proyecto lo fije. citeturn945196search0turn754463search3

Bevy 0.20 cambió de forma importante el sistema de shaders: los shaders propios de Bevy están ahora escritos en **WESL**; el dialecto WGSL extendido anterior desapareció. La migración documentada transforma, por ejemplo, `#import` en `import ...;`, `#ifdef` en `@if(...)` y los nombres de módulo pasan a coincidir con las rutas reales de los shaders. `bevy_shader 0.20` lleva `wesl` como dependencia normal, no como la característica opcional que había sido en versiones anteriores. citeturn182524search1turn302843search1turn704074search3

Un matiz importante: **WESL no es un backend gráfico alternativo**. Bevy resuelve/importa/preprocesa WESL antes de entregar el shader resultante al pipeline de wgpu. Por tanto, no hay una categoría separada de “WESL compatible con Lavapipe pero no con llvmpipe”; las diferencias reales aparecen después, en capacidades del backend Vulkan/OpenGL, traducción de shaders y bugs del driver. La documentación de Bevy describe `ShaderResolver` específicamente como el resolvedor de imports WESL, mientras wgpu sigue exponiendo Vulkan y GL como backends distintos. citeturn704074search1turn754463search8

## Renderizado software y dependencias de Ubuntu

Para un runner Linux sin GPU, el camino con mayor cobertura y el que mejor encaja con el soporte de wgpu es **Vulkan + Mesa Lavapipe**. wgpu clasifica Vulkan en Linux como soporte de primera clase y su propia infraestructura de CI ejecuta Linux/Vulkan mediante Lavapipe; en cambio, OpenGL aparece como soporte “downlevel/best effort”. citeturn302843search12turn182524search7

En Ubuntu, `mesa-vulkan-drivers` instala el ICD de Lavapipe; en Ubuntu 24.04 amd64 el paquete contiene explícitamente `/usr/share/vulkan/icd.d/lvp_icd.x86_64.json` y `libvulkan_lvp.so`. Para llvmpipe/OpenGL, `libgl1-mesa-dri` proporciona los módulos DRI software y Mesa documenta `LIBGL_ALWAYS_SOFTWARE=true` junto con `GALLIUM_DRIVER=llvmpipe` como la forma de seleccionar el rasterizador software. citeturn772000search0turn772000search3turn772000search1

Para compilar un proyecto Bevy con las características Linux predeterminadas, la propia documentación del proyecto recomienda en Ubuntu `g++`, `pkg-config`, `libx11-dev`, `libasound2-dev`, `libudev-dev`, `libxkbcommon-x11-0` y, si Wayland está habilitado, `libwayland-dev` y `libxkbcommon-dev`. Como Bevy 0.20 incluye X11 y Wayland en el conjunto de plataforma por defecto, mantener ambos paquetes evita fallos de compilación por `pkg-config`. citeturn478369search0turn306958search0

Para ejecutar `Screenshot::primary_window()` necesitas un servidor de ventanas real o virtual, porque existe una ventana primaria gestionada por `winit`. En CI, Bevy recomienda `xvfb-run`; el paquete `xvfb` en Ubuntu trae además la dependencia de `xauth`. citeturn182524search5turn977565search0turn933017search0

Un conjunto práctico de paquetes para un job de CI que compile y ejecute tanto Vulkan software como GL software es:

```bash
sudo apt-get update
sudo apt-get install -y \
  g++ pkg-config \
  libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-0 \
  libwayland-dev libxkbcommon-dev \
  xvfb \
  mesa-vulkan-drivers vulkan-tools \
  libgl1-mesa-dri mesa-utils
```

`vulkan-tools` y `mesa-utils` no son estrictamente necesarios para que Bevy renderice, pero sí son muy útiles para **probar qué driver está activo** mediante `vulkaninfo` y `glxinfo`; `mesa-utils` incluye `glxinfo`. citeturn772000search4turn933017search1

Para Lavapipe, la configuración recomendable es:

```bash
export WGPU_BACKEND=vulkan
export WGPU_FORCE_FALLBACK_ADAPTER=1
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json
```

Mesa documenta `VK_DRIVER_FILES` como la variable actual para forzar un ICD y señala expresamente que `VK_ICD_FILENAMES` está **deprecada**; si necesitas compatibilidad con scripts antiguos puedes establecer también:

```bash
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json
```

pero para una configuración nueva usaría `VK_DRIVER_FILES`. citeturn772000search1turn772000search7

Bevy 0.20.1 documenta `WGPU_FORCE_FALLBACK_ADAPTER=1` como forma de intentar forzar un renderer software, y wgpu define `force_fallback_adapter` como “solo devolver un adaptador fallback”, normalmente una implementación software. También puedes usar `WGPU_ADAPTER_NAME=llvmpipe` para exigir por nombre el adaptador Mesa. citeturn514804search2turn754463search5

Para llvmpipe/OpenGL:

```bash
export WGPU_BACKEND=gl
export LIBGL_ALWAYS_SOFTWARE=true
export GALLIUM_DRIVER=llvmpipe
```

Hay una advertencia importante: desde Bevy 0.17 el backend GLES/GL de wgpu **dejó de estar habilitado por defecto** y Bevy lo describe como no probado y con características que pueden no funcionar. En Bevy 0.20 `bevy_render` sigue exponiendo la feature `gles = ["wgpu/gles"]`; por tanto un binario destinado a `WGPU_BACKEND=gl` debe compilarse con `bevy/gles` o la feature equivalente en tu grafo de crates. citeturn306958search5turn306958search2

## Selección del adaptador, Xvfb y determinismo de frames

No confiaría únicamente en `WGPU_BACKEND=vulkan`. En un runner que algún día adquiriese acceso a un dispositivo virtual o físico, eso solo seleccionaría el API, no necesariamente Lavapipe. Para un test reproducible conviene combinar tres niveles: seleccionar el backend, restringir el ICD y comprobar el adaptador resultante. Bevy 0.20.1 expone `RenderAdapterInfo`, que contiene el `AdapterInfo` real de wgpu; éste incluye `name`, `device_type`, `driver`, `driver_info` y `backend`. citeturn754463search0turn754463search3

Una comprobación de shell previa puede ser:

```bash
VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json \
vulkaninfo --summary
```

y, para GL:

```bash
xvfb-run -a env \
  LIBGL_ALWAYS_SOFTWARE=true \
  GALLIUM_DRIVER=llvmpipe \
  glxinfo -B
```

Dentro del test recomiendo además fallar explícitamente si `RenderAdapterInfo.0.backend` no es Vulkan/GL según el caso o si `name`/`driver` no contienen el identificador esperado. Esa segunda comprobación es una recomendación de robustez; la API que permite hacerla sí está documentada. citeturn754463search0turn754463search3

`Screenshot::primary_window()` requiere una ventana primaria, por lo que Xvfb es la opción más directa. Bevy también tiene ejemplos de renderizado off-screen sin ventana, pero eso cambia la ruta que estás intentando probar: si el objeto del test es específicamente la captura de la primary window, conservar Xvfb es más fiel que pasar a `RenderTarget::Image`. citeturn977565search0turn977565search14

Para determinismo temporal, Bevy ofrece `bevy_ci_testing`. La documentación oficial muestra una configuración con timestep fijo y captura en un frame concreto:

```ron
(
    frame_time: Some(0.0166),
    events: [
        (100, Screenshot),
        (101, AppExit),
    ],
)
```

y recomienda, además, usar semillas RNG fijas, escenas estáticas y capturar después de que los assets hayan terminado de cargar. citeturn977565search0

Hay un detalle que merece copiar del propio ejemplo de prepass de Bevy: éste usa `Msaa::Off` y comenta que lo hace “para máxima compatibilidad”, porque prepass con MSAA necesita la capacidad `MULTISAMPLED_SHADING`. Para tests visuales en software, desactivar MSAA también elimina una fuente relevante de diferencias entre drivers. citeturn470884search1

También fijaría resolución, `PresentMode`, cámara, tonemapping, luces, exposición, tiempo y cualquier semilla. La recomendación es evitar animaciones activas o partículas en el frame de referencia; Bevy señala explícitamente que animación, física, aleatoriedad y diferencias de coma flotante entre GPUs rompen una comparación pixel-exacta. citeturn977565search0

## DepthPrepass, NormalPrepass y ExtendedMaterial bajo Lavapipe y llvmpipe

A nivel de **API de Bevy 0.20.1**, `DepthPrepass` y `NormalPrepass` están soportados y documentados para `Camera3d`. La prepass se ejecuta para cada `Material`, incluye meshes opacos y alpha-mask, excluye transparentes, y coloca depth/normals en los view bindings. citeturn182524search3turn470884search3

El ejemplo oficial `shader_prepass` de Bevy 0.20 usa conjuntamente `DepthPrepass`, `NormalPrepass`, materiales personalizados y shaders `.wesl`; por tanto existe evidencia directa de que esa combinación forma parte de la ruta soportada por el engine. El mismo ejemplo avisa de que MSAA debe desactivarse para máxima compatibilidad. citeturn470884search1

`ExtendedMaterial<StandardMaterial, E>` también está presente en Bevy 0.20.1, y su ejemplo oficial carga `shaders/extended_material.wesl`. `MaterialExtension` permite sustituir fragment, vertex, deferred y prepass shaders; si un prepass shader no se proporciona, se utiliza el del material base. citeturn182524search2turn470884search2turn470884search4

Hubo un bug real en Bevy 0.19.0 donde un `MaterialExtension` cuyo shader de prepass leía bindings del material podía provocar un error de layout. El issue #24690 documenta el fallo y fue cerrado por el fix #24843 en julio de 2026, con milestone 0.19.1. Por tanto **no debe atribuirse ese fallo a Lavapipe o llvmpipe**, y Bevy 0.20.1 ya está cronológicamente después del arreglo. citeturn663082view0

Sobre **Lavapipe específicamente**, la evidencia disponible es fuerte pero indirecta para esta combinación exacta: wgpu usa Lavapipe en sus tests Linux/Vulkan y Bevy recomienda Lavapipe para renderizado CI en Linux. No encontré una prueba oficial publicada que diga expresamente “DepthPrepass + NormalPrepass + ExtendedMaterial WESL en Bevy 0.20.1 pasa en Lavapipe”; por ello no presentaría esa compatibilidad exacta como un hecho empírico demostrado. Sí se puede afirmar que Vulkan es un backend first-class de wgpu, que Bevy implementa y documenta esas rutas, y que Lavapipe es el renderer software que Bevy/wgpu recomiendan para CI Linux. citeturn182524search7turn977565search0turn302843search12

Para **llvmpipe/OpenGL**, la evidencia es más débil. wgpu soporta OpenGL en Linux, pero lo clasifica como backend downlevel/best-effort; Bevy además deshabilitó el soporte GLES por defecto precisamente porque no lo prueba regularmente y algunas características pueden no funcionar. Por tanto, usaría llvmpipe como **job secundario de compatibilidad**, no como baseline canónico para tests de prepass/PBR. citeturn302843search12turn306958search5

No hay base documental para afirmar que WESL mismo tenga peor compatibilidad con llvmpipe. La diferencia está en lo que ocurre una vez resuelto WESL: wgpu/Naga debe emitir una ruta válida para el backend GL y el driver debe soportar las capacidades requeridas. Esto es precisamente donde un backend downlevel tiene mayor superficie de incompatibilidad. citeturn704074search1turn302843search12

Conclusión práctica: **Lavapipe/Vulkan debe ser el baseline CI principal** para `DepthPrepass`/`NormalPrepass`/`ExtendedMaterial`; llvmpipe/GL es útil como smoke/compat test adicional, compilado con `bevy/gles`, pero no debería sustituir a Lavapipe como referencia si el objetivo es estabilidad y cobertura de wgpu. Esa es una recomendación derivada del nivel de soporte documentado, no una garantía de que todas las escenas vayan a producir salida idéntica. citeturn302843search12turn306958search5

## Umbral de comparación visual

No existe un umbral universal oficial de Bevy para “pixel difference entre Lavapipe y llvmpipe”. La documentación de testing de Bevy dice explícitamente que debe haber un threshold porque anti-aliasing y redondeos de coma flotante cambian entre plataformas, pero **no prescribe un valor numérico**; además recomienda comparar por plataforma en lugar de usar una única baseline entre GPUs o software renderers diferentes. citeturn977565search0

wgpu aporta una referencia empírica más útil: su suite de ejemplos usa **NV FLIP**, una métrica perceptual, y varios tests fijan `ComparisonType::Mean(0.02)`. Por ejemplo, el test del skybox exige mean FLIP ≤ `0.02`; variantes de compresión usan `0.016` y `0.017`. Esto demuestra que **0.02 es un umbral real usado por wgpu**, pero no demuestra que sea el valor correcto para una escena Bevy concreta ni para comparar Lavapipe contra llvmpipe. citeturn977565search3turn244249search0

NV FLIP genera un mapa de error en el intervalo aproximado 0–1, donde 0 significa ausencia de diferencia y 1 una diferencia máxima; sus autores recomiendan la **media** si se necesita condensar el resultado a un único número. citeturn244249search1turn244249search3

Por eso separaría dos políticas:

```text
Baseline mismo backend + misma Mesa:
  pixel exact o tolerancia RGB muy pequeña

Baseline entre versiones/driver ligeramente distintos:
  FLIP mean <= 0.01–0.02 como punto de partida experimental

Lavapipe vs llvmpipe:
  no usar una baseline cruzada si se puede evitar;
  generar baseline separada por backend
```

El valor `0.01–0.02` es **una recomendación de calibración**, no un valor demostrado por Bevy. `0.02` tiene precedencia empírica en wgpu, pero debe validarse contra un corpus de cambios que quieras detectar. Si un cambio visual real que te importa produce FLIP `0.015`, entonces `0.02` sería demasiado laxo para tu proyecto. citeturn244249search0turn244249search2

Para un diff puramente pixel-wise tampoco encontré un porcentaje oficial de Bevy o wgpu que pueda recomendarse como universal. Una política más robusta que “N % de pixels distintos” es combinar un error por pixel pequeño con un límite sobre el porcentaje de pixels afectados, o usar FLIP. La propia suite de wgpu eligió FLIP precisamente para tolerar variaciones visualmente irrelevantes mejor que un diff RGB ingenuo. citeturn244249search2turn244249search1

Si quieres máxima estabilidad de CI, la mejor reducción de falsos positivos no es aumentar el threshold, sino **no cruzar drivers**: baseline Lavapipe contra Lavapipe, misma resolución, mismo Mesa, mismo timestep y misma configuración de render. Bevy recomienda explícitamente baselines por plataforma/software renderer en lugar de comparar Linux contra otros backends. citeturn977565search0

## Workflow mínimo recomendado

A fecha de **26 de noviembre de 2026**, `ubuntu-latest` está migrando/ha migrado a Ubuntu 26.04; GitHub anunció la ventana de migración del 19 de octubre al 19 de noviembre de 2026 y la documentación del repositorio `runner-images` ya muestra `ubuntu-latest` asociado a Ubuntu 26.04. Para tests visuales reproducibles no usaría `ubuntu-latest`: usaría `ubuntu-24.04` o `ubuntu-26.04` explícitamente. citeturn514804search4turn514804search6

Incluso `ubuntu-24.04` no congela la versión exacta del image ni de Mesa: GitHub publica imágenes actualizadas periódicamente y Ubuntu actualiza `mesa-vulkan-drivers` dentro de la misma release. Si necesitas que una baseline sobreviva meses sin drift, el siguiente nivel es fijar un container por digest o controlar el paquete Mesa mediante un snapshot/repo propio. La imagen Ubuntu 24.04 de GitHub ya mostraba, por ejemplo, Mesa 25.2.8 en `noble-updates`, muy distinta de la 24.0.5 original. citeturn514804search8turn772000search4

Este workflow mantiene un único baseline Vulkan/Lavapipe y verifica el software renderer antes del test:

```yaml
name: visual-tests

on:
  pull_request:
  push:

jobs:
  visual-lavapipe:
    runs-on: ubuntu-24.04

    env:
      WGPU_BACKEND: vulkan
      WGPU_FORCE_FALLBACK_ADAPTER: "1"
      VK_DRIVER_FILES: /usr/share/vulkan/icd.d/lvp_icd.x86_64.json
      # Compatibilidad con loaders/scripts antiguos; VK_DRIVER_FILES es preferible.
      VK_ICD_FILENAMES: /usr/share/vulkan/icd.d/lvp_icd.x86_64.json
      RUST_BACKTRACE: "1"

    steps:
      - uses: actions/checkout@v4

      - name: Install Linux + Mesa dependencies
        run: |
          sudo apt-get update
          sudo apt-get install -y \
            g++ pkg-config \
            libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-0 \
            libwayland-dev libxkbcommon-dev \
            xvfb \
            mesa-vulkan-drivers vulkan-tools

      - name: Verify Lavapipe
        run: |
          vulkaninfo --summary
          test -f "$VK_DRIVER_FILES"

      - name: Rust
        uses: dtolnay/rust-toolchain@stable

      - name: Run deterministic visual test
        run: |
          xvfb-run -a -s "-screen 0 1280x720x24" \
            cargo test --locked --release --test visual
```

El uso de `--locked` evita que las dependencias Rust cambien silenciosamente, pero no fija Mesa ni la imagen de GitHub. citeturn945196search0turn514804search8

Si además quieres un smoke test GL/llvmpipe, añade un segundo job, no una baseline compartida:

```yaml
  visual-llvmpipe:
    runs-on: ubuntu-24.04

    env:
      WGPU_BACKEND: gl
      LIBGL_ALWAYS_SOFTWARE: "true"
      GALLIUM_DRIVER: llvmpipe
      RUST_BACKTRACE: "1"

    steps:
      - uses: actions/checkout@v4

      - name: Install dependencies
        run: |
          sudo apt-get update
          sudo apt-get install -y \
            g++ pkg-config \
            libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-0 \
            libwayland-dev libxkbcommon-dev \
            xvfb libgl1-mesa-dri mesa-utils

      - name: Verify llvmpipe
        run: |
          xvfb-run -a env \
            LIBGL_ALWAYS_SOFTWARE=true \
            GALLIUM_DRIVER=llvmpipe \
            glxinfo -B

      - name: Rust
        uses: dtolnay/rust-toolchain@stable

      - name: GL smoke test
        run: |
          xvfb-run -a -s "-screen 0 1280x720x24" \
            cargo test --locked --release \
              --features bevy/gles \
              --test visual
```

`WGPU_BACKEND` es una variable oficial de wgpu; `LIBGL_ALWAYS_SOFTWARE` y `GALLIUM_DRIVER=llvmpipe` están documentadas por Mesa. El requisito de habilitar `bevy/gles` para la ruta GL se deriva del cambio de Bevy que retiró GLES de las features por defecto. citeturn182524search6turn772000search2turn306958search5

## Recomendación final

Para Bevy 0.20.1 elegiría **Ubuntu fijado + Xvfb + Vulkan + Lavapipe** como la única fuente de verdad para regression snapshots. Bevy 0.20.1 y sus APIs solicitadas existen; usa wgpu 30.x, WESL es el formato nativo de shaders de Bevy 0.20 y `Screenshot::primary_window()`, `DepthPrepass`, `NormalPrepass` y `ExtendedMaterial` están presentes en esa release. citeturn408946search3turn182524search4turn182524search3turn182524search2

La combinación prepass + `ExtendedMaterial` está respaldada por las APIs y ejemplos de Bevy, y un antiguo bug de bindings de prepass fue arreglado antes de 0.20.1; no existe, sin embargo, una prueba publicada que garantice esa combinación exacta en ambos software renderers. Lavapipe tiene una posición claramente más sólida porque Vulkan es first-class en wgpu y es el renderer software Linux usado/recomendado por wgpu y Bevy. OpenGL/llvmpipe debe tratarse como compatibilidad secundaria porque Bevy lo califica como no probado y wgpu como downlevel/best-effort. citeturn470884search1turn470884search2turn663082view0turn302843search12turn306958search5

Para comparar imágenes, **no hay un “threshold Bevy” demostrado**. La referencia cuantitativa más defendible es el uso de mean FLIP `0.02` en tests de wgpu; úsalo como punto de partida, no como contrato. Con la misma versión de Lavapipe/Mesa, intenta primero un threshold mucho más estricto y súbelo solo a partir de mediciones reales. Mantener baselines separadas por backend reduce falsos positivos de forma más fiable que permitir diferencias grandes entre Lavapipe y llvmpipe. citeturn244249search0turn977565search0