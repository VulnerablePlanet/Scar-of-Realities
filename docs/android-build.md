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

## APK de release (distribuible)

El APK de release pesa **43,7 MB** frente a 1 081 MB del de debug (medido el
2026-12-05): el perfil release y `strip = "strip"` del manifiesto son lo que lo
hacen manejable.

`cargo-apk` **no firma un release con la clave de debug**: hace falta un
keystore propio. La clave de release identifica al editor y es irrecuperable:
si se pierde, no se pueden publicar actualizaciones. Debe crearla y custodiarla
el responsable del lanzamiento (nunca se versiona en el repositorio).

```powershell
$jdk = 'C:\Program Files\Android\Android Studio\jbr\bin'
# UNA VEZ, y guarda el keystore y la contraseña en lugar seguro:
& "$jdk\keytool.exe" -genkeypair -v -keystore "$env:USERPROFILE\.android\scar-release.keystore" `
  -alias scar -keyalg RSA -keysize 2048 -validity 10000 `
  -dname "CN=Scar of Realities, O=VulnerablePlanet, C=CO"
```

Y después, para compilar:

```powershell
$env:CARGO_APK_RELEASE_KEYSTORE = "$env:USERPROFILE\.android\scar-release.keystore"
$env:CARGO_APK_RELEASE_KEYSTORE_PASSWORD = '<tu contraseña>'
cargo apk build -p scar_app --lib --target aarch64-linux-android --release
# Salida: target\release\apk\scar.apk
```

En CI (`.github/workflows/release.yml`, job `package-android`) la firma de release
se hará con secretos del repositorio (`CARGO_APK_RELEASE_KEYSTORE` en base64 y su
contraseña) cuando se configuren.

## Limitaciones conocidas

- APK de **debug**: grande y sin optimizar (1 081 MB). El de release con
  `strip` queda en 43,7 MB.
- Firma de debug automática (`~/.android/debug.keystore`) para pruebas; la
  distribución requiere el keystore de release (ver arriba).
- No probado todavía en un dispositivo físico: la verificación de este
  documento llega hasta la generación y firma de los APK (debug y release).
