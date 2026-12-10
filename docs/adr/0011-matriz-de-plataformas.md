# ADR 0011: Matriz de plataformas (escritorio y móvil)

- Estado: aceptado (móvil como objetivo; entrada táctil y verificación de compilación móvil en CI activas, sin soporte declarado en dispositivo aún)
- Fecha: 2026-12-03

## Contexto

El encargo inicial era un juego de PC (Windows, Linux/Steam Deck, macOS). Se
añade el requisito de que funcione también en **Android e iOS**.

Bevy 0.20 soporta escritorio por defecto y móvil con configuración extra
(cadenas de herramientas Android NDK / Xcode). No todo el código actual es
portable:

- La entrada original era solo teclado y mando: `scar_core::input` ya fusiona
  entrada táctil (`TouchActions`) como tercera fuente de `PlayerActions`, pero
  faltan controles visuales en HUD.
- Las rutas de guardado dependían de variables de escritorio (ya unificadas en
  `scar_save::platform_save_directory`, con inyección `SCAR_DATA_DIR` pendiente
  en el arranque Android).
- Los menús asumen texto pequeño legible con teclado.
- El presupuesto de rendimiento de Deck no cubre un móvil de gama media.

## Decisión

1. **Escritorio es la plataforma principal de desarrollo y validación** hasta
   que haya hardware móvil para probar. Windows, Linux y macOS desde hoy.
2. **Android e iOS son objetivos de producto**: el código no debe impedirlos,
   pero no se declaran soportados hasta tener build y prueba real.
3. **Las rutas de guardado son por plataforma y se calculan en una función
   pura** (`platform_save_directory`) con tests en todos los SO:
   - Windows: `%APPDATA%`
   - macOS e iOS: `HOME/Library/Application Support`
   - Linux: `XDG_DATA_HOME` o `HOME/.local/share`
   - Android: directorio inyectado por la app (`SCAR_DATA_DIR`); `HOME` solo
     como último recurso.
4. **La entrada es una capa sustituible**: teclado, mando y táctil ya se fusionan
   en `PlayerActions` sin leer eventos crudos desde el gameplay.
5. **Verificación cruzada obligatoria en CI** (`.github/workflows/ci.yml`):
   - **`build-android` (`ubuntu-latest`)**: configura JDK 17 (`actions/setup-java@v4`),
     reutiliza Android NDK r27 preinstalado o lo instala vía `sdkmanager`
     (`ndk;27.2.12479018`), exporta `CC`/`CXX`/`AR` y linker de Clang API 26
     (`aarch64-linux-android26-clang`) y ejecuta
     `cargo check -p scar_app --target aarch64-linux-android --locked`.
   - **`build-ios` (`macos-latest`)**: comprueba el SDK `iphoneos` de Xcode con
     `xcrun`, fija `IPHONEOS_DEPLOYMENT_TARGET=15.0` y ejecuta
     `cargo check -p scar_app --target aarch64-apple-ios --locked`.
   - Ambos jobs son **obligatorios** (sin `continue-on-error`) porque la
     compilación cruzada de `scar_app` no tiene bloqueos externos.
6. **Por qué `cargo check` y no `cargo build` completo en CI móvil**:
   - Mantiene el mismo criterio de tiempo y memoria que el job de escritorio
     (evita enlaces pesados / OOM en runners de 7 GB de RAM en cada PR) mientras
     verifica tipos, `cfg` por plataforma, macros (`#[bevy_main]`) y scripts
     `build.rs` C/C++ (`basis-universal-sys`, `blake3`, `tracing-oslog`).
   - Empaquetar binarios ejecutables (`.apk`/`.aab` y `.app`/`.ipa`) exige
     proyectos nativos (`Gradle`/`cargo-ndk` + `AndroidManifest.xml`, proyecto
     Xcode + `Info.plist`) y certificados de firma de Apple Developer que aún no
     existen en el repositorio.

## Configuración exigida por Bevy 0.20.1 en `scar_app`

- **`#[bevy_main]` en `crates/app/src/lib.rs`**: comparte el arranque de la app
  entre `src/main.rs` y móvil; en Android genera el punto de entrada
  `android_main` que registra `bevy::android::ANDROID_APP`.
- **`android-native-activity` bajo `cfg(target_os = "android")`**:
  `android-activity 0.6.1` emite un `compile_error!` si no se elige entre
  `native-activity` y `game-activity`. Se fija `bevy/android-native-activity`
  porque no requiere subclase Java/Kotlin `GameActivity`, evita compilar
  pegamento C++ adicional del AGDK y preserva `Cargo.lock` sin cambios bajo
  `--locked`. La transición a `android-game-activity` se hará cuando se añada
  el proyecto Gradle/Kotlin.
- **Features acotadas a escritorio**: `x11`, `wayland` y `file_watcher` se
  restringen a `not(any(target_os = "android", target_os = "ios"))` en
  `crates/app/Cargo.toml` para no compilar vigilancia de disco ni servidores
  gráficos X11/Wayland en móvil; `touch` se declara explícitamente.
- **`crate-type` de `scar_app`**: `["lib", "cdylib"]`. El `cdylib` es necesario
  para el empaquetado Android con `cargo apk` (`libmain.so`); el punto de
  entrada `#[bevy_main]` vive en `src/lib.rs` y el binario de escritorio
  (`src/main.rs`) delega en él. (Actualizado en la auditoría 2026-12-10: este
  bullet afirmaba "se mantiene en lib"; el manifiesto ya cambió cuando se
  incorporó `release.yml` con `package-android`.)

## Consecuencias

- La cámara del Hub sigue a la nave en todas las plataformas.
- El CI valida en cada PR que `scar_app` compila para los cinco objetivos
  (`ubuntu-latest`, `windows-latest`, `macos-latest`, `aarch64-linux-android`
  y `aarch64-apple-ios`).
- Móvil requiere todavía: HUD táctil visual, UI adaptable a pantallas pequeñas,
  ciclo de vida de app (suspensión/reanudación), inyección de `SCAR_DATA_DIR` en
  Android, empaquetado Gradle/Xcode (`.apk`/`.ipa` y `crate-type` `cdylib`/`staticlib`)
  y medición de rendimiento en dispositivos reales.
- Ninguna de estas tareas cambia la arquitectura por capas: son soporte de
  plataforma, no reglas de dominio.
