# Changelog

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/);
el proyecto se adhiere a [SemVer](https://semver.org/lang/es/).

## [Unreleased]

### Corregido (auditoría de arquitectura y de preparación para producción)

- **Codificación:** reparado el mojibake (UTF-8 doblemente codificado) en 21
  archivos de fuente y manifiestos; el repo queda libre de secuencias
  `Ã…Â`/`â€`/`ï¿½`.
- **COR-01 / ADR 0014:** el temporizador de `dim_01` ahora falla la dimensión
  (`success: false`) en vez de completarla con éxito al expirar; consistente
  con `dim_10`. Test: `timeout_emits_failure_not_success`.
- **COR-02:** botones táctiles de acción (Interactuar, Pausa, Impulso) en
  `scar_ui::touch`; el input táctil ya no deja al jugador sin forma de entrar
  a una dimensión, pausar o impulsar en móvil. Nuevo recurso
  `scar_core::input::TouchButtons` con pulsos de un frame.
- **COR-03 / ADR 0014:** semántica fija de `DimensionCompleted{success}` vs
  `DimensionFailed` (documentada en los mensajes y en el ADR).
- **COR-04:** `GameCompleted` se emite una sola vez por partida (flanco sobre
  `all_completed()`); repetir una dimensión no re-muestra el final.
- **COR-05:** al cargar una partida (`SaveLoaded::Ok`) el Hub resincroniza su
  progreso (reset + restore) en vez de arrastrar el de la sesión anterior.
- **DAT-01:** "Jugar" con partida guardada exige confirmación en el menú y el
  save conserva la anterior en `slot_0.ron.bak` antes de sobrescribir.
- **DAT-02:** test guardia `migrations_cover_every_version_step`: subir
  `CURRENT_SCHEMA` sin migración registrada falla.
- **DAT-03:** autoguardado periódico real (`SaveSettings::autosave_seconds`,
  60 s, en `InGame`); campos `position`/`best_time_seconds`/`best_score`
  documentados como reservados del esquema.
- **RES-01:** el guardado escribe primero en disco y solo actualiza
  `CurrentSave` si la escritura fue exitosa; los fallos emiten `SaveFailed` y
  la UI los muestra como toast.
- **RES-02:** al salir del proceso (`AppExit`) se vuelca a disco lo que haya en
  memoria.
- **SEC-02:** los saves mayores a 10 MB (`SaveSettings::max_save_bytes`) se
  rechazan sin leerse en memoria (`SaveError::TooLarge`).
- **SEC-03:** un save corrupto se cuarentena como `slot_0.ron.corrupt-<ts>`
  antes de cualquier sobrescritura; un save de versión futura no se cuarentena.
- **PER-01:** la política de mezcla de `scar_audio::mix` está conectada:
  `SfxRequest` incorpora prioridad y grupo, `handle_sfx_requests` pasa por
  `admit()` (Play/Steal/Drop) contra `VoiceBudget`/`ActiveVoices`, y el
  registro de voces se sincroniza con las entidades reales. Test:
  `sfx_admission_respects_the_voice_budget`.
- **PER-02:** HUD, dock prompt y valores de ajustes sólo reescriben su `Text`
  cuando el contenido cambia (antes lo hacían cada frame).
- **Auditoría #3 / schema 4:** los ajustes de audio se persisten
  (`SaveData.audio` + `migrate_3_to_4`); el puente `scar_app::bridge` aplica el
  audio cargado a `AudioSettings` y `MenuAudioSettings`.
- **Auditoría #4:** la pantalla de Ajustes usa el catálogo de localización
  (título, etiquetas de opciones, acciones, Sí/No, calidad gráfica, nombre de
  idioma, pista de captura y footer); 14 claves `StringId` nuevas es/en.
- **Auditoría #9:** `CorePlugin` es el dueño único del registro de los mensajes
  de dominio; `SavePlugin`, `MenusPlugin`, `AudioPlugin` y `ArtStylePlugin`
  dejaron de registrarlos duplicado.
- **Auditoría #10 (parcial):** `scar_app` ya no depende de `scar_kit_combat`
  en runtime (movido a `[dev-dependencies]`; sólo lo usan sus tests).
- **Auditoría #15:** la inicialización defensiva de `Language` se consolidó en
  `CorePlugin` (antes la repetían `SavePlugin`, `UiPlugin` y `MenusPlugin`).
- **OPS-02:** el release por tag incluye binario macOS x86_64 (antes sólo
  aarch64).
- **OPS-03a:** el comentario de `visual_style.rs` ya no afirma que el test
  corre en CI (no hay runner con GPU en `ci.yml`).
- **TST-01:** smoke test de composición completa (`full_composition.rs`):
  todos los plugins del juego en headless, Boot -> Menu -> Hub -> dimensión.
- **TST-02:** tests de emisión única de `DimensionCompleted` en `dim_09`
  (éxito y choque), simétricos al resto de dimensiones.

### Documentación

- Nuevo [ADR 0014](docs/adr/0014-semantica-finalizacion-y-progreso.md):
  semántica de finalización de dimensión, progreso persistido y protecciones
  de save.
- ADR 0004 anotado: `avian3d` sigue diferido (ningún crate lo consume).
- ADR 0011 corregido: `scar_app` usa `crate-type = ["lib", "cdylib"]` desde que
  el empaquetado Android (`cargo apk`) necesita el `cdylib`.
- README: controles táctiles y tabla de variables de entorno
  (`SCAR_LANG`, `SCAR_DATA_DIR`, `RUST_LOG`).

### Pendiente conocido (diferido con justificación)

- SEC-01: keystore de release para Android (requiere secretos fuera del repo).
- Auditoría #1: migración de las 9 dimensiones restantes (y el Hub) a
  `StyleMaterial`; es trabajo de arte por dimensión, no un bug de fronteras.
- Auditoría #12: carga de niveles de `dim_07` vía `AssetServer` (hoy `std::fs`
  con respaldo embebido; móvil aún no es shippable por otros frentes).
- OPS-01: logging a fichero (el subscriber global de Bevy/`LogPlugin` entra en
  conflicto; requiere diseño). TST-04: crate `scar_testkit` compartido.