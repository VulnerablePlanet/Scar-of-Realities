# ADR 0014: Semántica de finalización de dimensión y progreso persistido

- Estado: aceptado
- Fecha: 2026-12-10
- Origen: correcciones de las auditorías de arquitectura y de preparación
  para producción (hallazgos COR-01, COR-03, COR-04, COR-05, DAT-01, DAT-03,
  RES-01, RES-02, SEC-02, SEC-03 y #3 de persistencia de audio).

## Contexto

La auditoría encontró reglas de negocio ambiguas o réplicas de estado sin
fuente única:

1. `dim_01` completaba la dimensión con **éxito** al agotar el temporizador
   ("si expira, se completa igual en el prototipo"), mientras `dim_10` lo
   trataba como **fracaso**.
2. Coexistían dos canales para "no completó": `DimensionCompleted{success}` y
   `DimensionFailed`, sin semántica fijada.
3. `GameCompleted` se re-emitía al repetir cualquier dimensión con las 10 ya
   completadas.
4. El progreso vivía en tres réplicas (`CompletedDimensions` del Hub,
   `SaveData.dimensions` en disco, `PlayerModifiers` en memoria) sincronizadas
   solo por mensajes; al cargar otra ranura el Hub conservaba el progreso de la
   sesión anterior.
5. "Jugar" sobrescribía el save sin confirmación ni copia; los ajustes de
   audio se documentaban como persistidos pero no existían en el schema; no
   había autoguardado periódico ni volcado al salir; un save corrupto se
   sobrescribía sin recuperarse.

## Decisión

1. **Semántica de mensajes (fija):**
   - `DimensionCompleted { success: true }`: dimensión completada. Otorga Eco
     y progreso.
   - `DimensionCompleted { success: false }`: el jugador no cumplió el objetivo
     (temporizador agotado, etc.). No otorga progreso; la UI lo muestra como
     "abandonada".
   - `DimensionFailed`: fallo **sistémico o de recuperación** no causado por el
     resultado del juego (p. ej. el error handler pidió volver al Hub). No
     otorga progreso.
2. **Temporizador = fracaso en todas las dimensiones.** `dim_01` se alinea con
   `dim_10` (COR-01): al expirar `TIME_LIMIT` emite `success: false`.
3. **`GameCompleted` con flanco (COR-04):** se emite una sola vez por partida,
   en la transición de "no todo completo" a "todo completo" (latch
   `CompletedDimensions::ending_emitted`); `reset()` (partida nueva) lo limpia.
4. **Fuente única de progreso (COR-05):** `SaveData` (disco) manda;
   `CompletedDimensions` del Hub es una proyección de sesión. `SaveLoaded::Ok`
   resincroniza con reset + restore; `NewGameRequested` vacía ambas; el
   guardado por eventos (`track_game_events_for_save`) mantiene disco al día.
5. **Audio persistido (schema 4):** `SaveData.audio` (`AudioSave`) se migra
   desde v3 con los valores por defecto de `scar_audio`. La sincronización
   recursos<->save vive en `scar_app::bridge` (única capa que ve a `scar_save`,
   `scar_audio` y `scar_ui` a la vez).
6. **Protección de datos:**
   - DAT-01: "Jugar" con partida guardada exige confirmación en el menú y el
     save crea `slot_N.ron.bak` antes de sobrescribir.
   - SEC-02: saves mayores a `SaveSettings::max_save_bytes` (10 MB) se rechazan
     sin leerse (`SaveError::TooLarge`).
   - SEC-03: un save corrupto (`SaveError::Corrupt`) se cuarentena como
     `slot_N.ron.corrupt-<timestamp>` antes de cualquier sobrescritura; un save
     de versión futura NO se cuarentena (es válido para una versión nueva).
   - RES-01: `handle_save_requests` escribe **primero en disco** y solo
     actualiza `CurrentSave` si la escritura fue exitosa; si falla emite
     `SaveFailed` (mensaje de dominio) y la UI lo muestra como toast.
   - RES-02/DAT-03: autoguardado periódico (`SaveSettings::autosave_seconds`,
     60 s, sólo en `AppState::InGame`) y volcado a disco al recibir `AppExit`.
   - Campos reservados del schema (`PlayerState.position`,
     `DimensionProgress.best_time_seconds/best_score`): no los escribe ningún
     sistema todavía; se documentan como reservados en `data.rs` y se
     conservan (eliminarlos obligaría a una migración sin beneficio).

## Reglas de uso

- Toda dimensión nueva emite `DimensionCompleted` **una sola vez** (latch
  `finished`) y usa `success: false` para el fracaso jugable; `DimensionFailed`
  queda reservado a fallos no jugables.
- Subir `CURRENT_SCHEMA` exige registrar su migración: el test
  `migrations_cover_every_version_step` (en `save_roundtrip.rs`) falla si
  `MIGRATIONS.len() != CURRENT_SCHEMA - 1`.
- Ningún crate de soporte depende de otro crate de soporte: la puente save↔audio
  vive en `scar_app`.

## Consecuencias

- La progresión ya no puede "ganarse" esperando 120 s en dim_01.
- Repetir dimensiones post-final no vuelve a mostrar la pantalla de cierre.
- Los ajustes de audio sobreviven a reinicios (antes se perdían y el
  doc-comment de `scar_audio` mentía).
- El harness de tests que compone `SavePlugin` sin `CorePlugin` debe registrar
  a mano los mensajes de dominio que consume (Core es el dueño único desde la
  deduplicación de mensajes); los tests lo hacen y hay smoke test de
  composición completa (`full_composition.rs`).
- Pendiente conocido: la política de ducking de `scar_audio::mix` sigue sin
  solicitores en gameplay (la admisión de voces sí está conectada); el HUD táctil
  es mínimo (glifos, sin layout responsive).