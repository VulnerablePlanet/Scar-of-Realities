# ADR 0012: Localización `es`/`en` por claves estables y actualización en caliente

- Estado: aceptado
- Fecha: 2026-12-04

## Contexto

Los textos visibles de menús, pantalla de ajustes, HUD, avisos de entrada a dimensión, toasts y pantalla final estaban escritos directamente en español dentro de `scar_ui` y `scar_core::messages`. Se requiere soporte bilingüe español/inglés (`es`/`en`), detección automática del idioma del sistema, selector en Ajustes, actualización inmediata de la UI sin reiniciar y persistencia en el save con migración desde el esquema anterior.

## Decisión

### 1. Módulo `scar_core::localization` sin crates adicionales

- La localización vive en `crates/core/src/localization.rs` (`Layer::Core = 0`), reutilizando `ron`, `serde` y `thiserror` ya presentes en `scar_core` sin añadir dependencias externas ni tocar `Cargo.toml`/`Cargo.lock`.
- `Language` (`Resource`, `Serialize`, `Deserialize`, `Default`) define `Es` (por defecto) y `En`.
- `StringId` enumera las 35 claves estables compartidas entre menús, ajustes, pausa, HUD, toasts y cierre del juego.
- `ES_RON` y `EN_RON` almacenan las tablas de traducción en formato RON. `TranslationCatalog::get` resuelve primero en la tabla del idioma activo y, si una clave falta o está vacía en inglés, **cae automáticamente al español** (`self.es` y, en último término, `StringId::builtin_es`), sin provocar `panic!`.

### 2. Detección segura del idioma del sistema

- `detect_system_language()` evalúa en orden `SCAR_LANG`, `LC_ALL`, `LC_MESSAGES`, `LANGUAGE` y `LANG` mediante `parse_locale_tag` (sin código `unsafe` ni dependencias FFI).
- Si las variables de entorno no aportan un idioma soportado, consulta un respaldo cacheado en `OnceLock` del registro de usuario en Windows (`HKCU\Control Panel\International\LocaleName`) o `defaults read -g AppleLocale` en macOS. Si el idioma no se detecta o no es `es`/`en`, cae por defecto a `Language::Es`.
- `CorePlugin`, `SavePlugin` y `UiPlugin` inicializan `Language` con `detect_system_language()` solo si el recurso no fue inyectado previamente (permitiendo fijar un idioma explícito en tests headless).

### 3. Actualización en caliente de `scar_ui`

- `LocalizedText(StringId)` marca textos estáticos para que `sync_localized_texts` los actualice cuando `language.is_changed()`.
- Los menús (`MainMenuOption`, `PauseMenuOption`), ajustes (`SettingsOption::Language` -> `"Idioma"`/`"Language"`), `HUD` (`update_hud`), `ActiveDockPrompt` (`update_dock_prompt`) y `Toast` (`ToastKind`) recalculan sus cadenas dinámicas con `tr` y `tr_args` al cambiar `Language` en tiempo de ejecución.

### 4. Persistencia y migración v1 -> v2 en `scar_save`

- `SaveData` incorpora `pub language: Language` y sube `CURRENT_SCHEMA` de `1` a `2`.
- `MIGRATIONS` registra `migrate_1_to_2` sobre texto RON mediante la forma congelada `SaveDataV1`, preservando posición, ecos, progreso por dimensión y tiempo de juego, e inicializando `language` a `Language::Es` en saves antiguos.
- `SavePlugin` mantiene `SyncedLanguage` para guardar automáticamente cuando el jugador cambia el idioma en caliente, sin generar un save en vacío al arrancar solo por haber detectado el idioma del sistema.

## Consecuencias

- Cambiar el idioma desde Ajustes traduce al instante la propia pantalla de Ajustes, el menú principal subyacente y cualquier texto activo en `InGame`.
- Cualquier clave futura añadida en español seguirá funcionando con respaldo limpio si aún no tiene traducción en inglés.
- Los guiones narrativos de `assets/dialogue/` quedan fuera de este cambio (pertenecen al contenido de `dim_01`).
