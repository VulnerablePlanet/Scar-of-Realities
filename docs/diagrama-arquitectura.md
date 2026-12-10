# Diagrama de arquitectura — Scar of Realities

Generado a partir del workspace Cargo (`Cargo.toml` raíz), el contrato de dimensión
(`crates/core/src/dimension.rs`), la composición de plugins (`crates/app/src/plugins.rs`)
y los doc-comments de cada crate.

Regla general de dependencias (verificada en cada `Cargo.toml`, y reforzada por
`cargo xtask architecture-check`):

```
app -> hub/dims -> kits · art_style · ui · audio · save -> core
```

Ninguna dimensión conoce al Hub; el Hub y `app` son los únicos que conocen las 10 dimensiones.

## 1. Dependencias entre crates por capas

```mermaid
flowchart TD
    subgraph COMPOSICION["Composición (capa superior)"]
        APP["scar_app<br/>binario delgado · #[bevy_main]<br/>ScarPlugins · DimensionsPlugin"]
    end

    subgraph CONTENIDO["Contenido de juego"]
        HUB["scar_hub<br/>hub espacial · anillos 3-4-3<br/>planetas · entrada a dimensiones"]
        DIMS["scar_dim_01 … scar_dim_10<br/>una dimensión por crate<br/>implementan el trait Dimension"]
    end

    subgraph KITS["Kits reutilizables (no conocen dimensiones)"]
        KC["scar_kit_combat"]
        KP["scar_kit_platforming"]
        KZ["scar_kit_puzzle"]
        KR["scar_kit_racing"]
        KS["scar_kit_stealth"]
        KY["scar_kit_rhythm"]
        KD["scar_kit_dialogue"]
        KA["scar_kit_animation"]
        KSC["scar_kit_scenery"]
    end

    subgraph SOPORTE["Crates de soporte"]
        ART["scar_art_style<br/>StyleMaterial · perfiles<br/>contorno de pantalla"]
        UI["scar_ui<br/>HUD y pantallas<br/>se alimentan solo por Messages"]
        AUD["scar_audio<br/>MusicRequest/SfxRequest<br/>SongClock (AudioSink::position)"]
        SV["scar_save<br/>SaveData en RON<br/>schema + migraciones atómicas"]
    end

    subgraph NUCLEO["Núcleo"]
        CORE["scar_core<br/>AppState · contrato Dimension<br/>messages · PlayerActions<br/>localización · errores · MultiverseNoise"]
    end

    subgraph HERRAMIENTAS["Fuera del binario del juego"]
        XT["xtask<br/>automation · architecture-check"]
        SP["crates/spikes/*<br/>style · rhythm · skein · perf_bench"]
    end

    subgraph MOTOR["Motor y librerías externas"]
        BEVY["Bevy 0.20.1 · avian3d 0.8<br/>bevy_enhanced_input · bevy_kira_audio/kira<br/>bevy_asset_loader · bevy_skein (spike)<br/>serde · ron · thiserror · tracing"]
    end

    APP --> HUB
    APP --> DIMS
    APP --> CORE
    APP --> ART
    APP --> UI
    APP --> AUD
    APP --> SV

    HUB --> CORE
    HUB --> KC
    HUB --> ART
    HUB --> SV

    DIMS --> CORE
    DIMS --> ART
    DIMS --> KC
    DIMS --> KP
    DIMS --> KZ
    DIMS --> KR
    DIMS --> KS
    DIMS --> KY
    DIMS --> KD
    DIMS --> KA
    DIMS --> KSC
    DIMS --> AUD

    KC --> CORE
    KP --> CORE
    KZ --> CORE
    KR --> CORE
    KS --> CORE
    KY --> CORE
    KD --> CORE
    KA --> CORE
    KSC --> CORE

    ART --> CORE
    UI --> CORE
    AUD --> CORE
    SV --> CORE

    CORE --> BEVY
    APP --> BEVY
    SP -.->|solo medición| BEVY
```

## 2. Mapa dimensión → kit

Cada crate `dim_XX` compone un kit (o varios) y ajustta su `DimensionStyleProfile`;
ninguno define su propio shader ni reproduce audio directamente.

```mermaid
flowchart LR
    subgraph DIMS["Dimensiones"]
        D01["dim_01<br/>shooter en arena"]
        D02["dim_02<br/>placas y puertas"]
        D03["dim_03<br/>plataformas con física"]
        D04["dim_04<br/>carrera contra IA"]
        D05["dim_05<br/>sigilo y patrullas"]
        D06["dim_06<br/>ritmo con reloj de audio"]
        D07["dim_07<br/>puzle deslizante"]
        D08["dim_08<br/>deriva sin gravedad"]
        D09["dim_09<br/>shooter de precisión"]
        D10["dim_10<br/>plataformas con tiempo"]
    end

    KC["kit_combat"]
    KP["kit_platforming"]
    KZ["kit_puzzle"]
    KR["kit_racing"]
    KS["kit_stealth"]
    KY["kit_rhythm"]
    KD["kit_dialogue"]
    KA["kit_animation"]
    KSC["kit_scenery"]
    AUD["scar_audio"]

    D01 --> KC
    D01 --> KD
    D01 --> AUD
    D02 --> KZ
    D03 --> KP
    D03 --> KA
    D03 --> KSC
    D04 --> KR
    D05 --> KS
    D06 --> KY
    D06 --> AUD
    D07 --> KZ
    D08 --> KR
    D09 --> KC
    D10 --> KP
    D10 --> AUD
```

## 3. Árbol de estados y ciclo de vida de una dimensión

Definido en `scar_core::states` y garantizado por `add_dimension` (el contrato
gestiona assets automáticamente; la dimensión no puede olvidarse la limpieza).

```mermaid
stateDiagram-v2
    direction LR
    state AppState {
        Boot --> Loading
        Loading --> Menu
        Menu --> InGame
        state InGameState {
            Hub --> Dimension
            Dimension --> Hub
            state CurrentDimension {
                Dim01
                Dim02
                Dim03
                Dim04
                Dim05
                Dim06
                Dim07
                Dim08
                Dim09
                Dim10
            }
        }
    }
```

```mermaid
flowchart TD
    A["Hub: jugador interactúa con un planeta"] --> B["OnEnter(CurrentDimension::DimXX)"]
    B --> C["DimensionLifecycle::Setup<br/>ensure_assets: init_resource&lt;D::Assets&gt;"]
    C --> D["DimensionLifecycle::Load<br/>la dimensión carga sus assets"]
    D --> E["Gameplay<br/>sistemas filtrados por run_if(in_state(DimXX))<br/>entidades marcadas DespawnOnExit(InGameState::Dimension)"]
    E --> F{"¿Resultado?"}
    F -->|éxito| G["Message DimensionCompleted"]
    F -->|fallo| H["Message DimensionFailed"]
    G --> I["OnExit: release_assets<br/>el contrato elimina el resource de assets"]
    H --> I
    I --> J["Vuelta a Hub con el Eco aplicado<br/>los anillos 3-4-3 se desbloquean por dimensiones completadas"]
    J --> A
```

## Flujo de datos entre capas (reglas no obvias)

- **UI desacoplada por mensajes**: `scar_ui` nunca lee resources internos de una dimensión;
  se alimenta de `Messages` del dominio (`DimensionCompleted`, `EchoUnlocked`, …) y usa
  claves de `scar_core::localization::StringId`.
- **Audio como servicio**: ningún sistema de gameplay reproduce audio directamente; se pide
  por `MusicRequest`/`SfxRequest`. El reloj rítmico (`SongClock`) lee la posición del backend
  (`AudioSink::position`), no el `Time` del frame (ADR 0006/0010).
- **Save como datos puros**: `SaveData` serializable en RON con `CURRENT_SCHEMA` y migraciones
  en cadena; escritura atómica (`.tmp` + rename). Un save corrupto no tumba el juego.
- **Arte centralizado**: todos los materiales pasan por `scar_art_style::StyleMaterial`;
  cada dimensión ajusta su perfil (`DimensionStyleProfile`), no su shader.
- **Entradas de un solo canal**: el input se abstrae en `PlayerActions` (ADR 0005); los kits
  leen acciones, nunca `KeyCode`.