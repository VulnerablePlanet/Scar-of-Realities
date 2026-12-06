# Compilar y probar en Android

Empaquetado con `cargo apk` (crate `cargo-apk`). Verificado el 2026-12-05 en
Windows 11 con SDK de Android, NDK 28.2 y JDK de Android Studio.

## Requisitos

- Rust 1.98.0 y los targets de Android:
  ```
  rustup target add aarch64-linux-android
  # emulador: rustup target add x86_64-linux-android
  ```
- Android SDK + NDK (por ejemplo con Android Studio).
- JDK 17 o superior (el de Android Studio vale: `jbr`).
- `cargo install cargo-apk --locked`

## Variables de entorno (PowerShell)

```powershell
$sdk = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_HOME = $sdk
$env:ANDROID_NDK_HOME = "$sdk\ndk\28.2.13676358"   # versión instalada
$env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr'
$env:Path = "$($env:JAVA_HOME)\bin;$env:Path"
$env:CARGO_INCREMENTAL = '0'
```

## Compilar

```powershell
# Comprobación rápida (tipos y cfg de Android, ~7 min en frío)
cargo apk check -p scar_app --lib --target aarch64-linux-android

# APK de depuración (~20 min en frío; 1,08 GB por símbolos + libc++_shared)
cargo apk build -p scar_app --lib --target aarch64-linux-android
# Salida: target\debug\apk\scar.apk
```

Para el teléfono real basta `aarch64-linux-android`. El emulador requiere
`x86_64-linux-android` en `build_targets` (`crates/app/Cargo.toml`).

## Instalar y probar

1. Activa "Opciones de desarrollador" y "Depuración USB" en el teléfono.
2. Conéctalo y comprueba que aparece:
   ```powershell
   & "$env:ANDROID_HOME\platform-tools\adb.exe" devices
   ```
3. Instala y ejecuta:
   ```powershell
   & "$env:ANDROID_HOME\platform-tools\adb.exe" install -r target\debug\apk\scar.apk
   & "$env:ANDROID_HOME\platform-tools\adb.exe" shell monkey -p com.vulnerableplanet.scarofrealities 1
   ```
4. Logs del juego:
   ```powershell
   & "$env:ANDROID_HOME\platform-tools\adb.exe" logcat -s RustStdoutStderr
   ```

## Configuración en el manifiesto

En `crates/app/Cargo.toml`:

```toml
[package.metadata.android]
package = "com.vulnerableplanet.scarofrealities"
apk_name = "scar"
build_targets = ["aarch64-linux-android"]
assets = "../../assets"
```

Los assets viajan dentro del APK: `AssetPlugin` usa la ruta por defecto en
Android (ver `workspace_asset_path` en `crates/app/src/plugins.rs`).

## Limitaciones conocidas

- APK de **debug**: grande y sin optimizar. Para un APK pequeño hace falta
  `--release` (ThinLTO) y `strip`.
- Firma de debug automática (`~/.android/debug.keystore`). Para publicar hace
  falta un keystore propio y `[package.metadata.android.signing.release]`.
- No probado todavía en un dispositivo físico: la verificación de este
  documento llega hasta la generación y firma del APK.
