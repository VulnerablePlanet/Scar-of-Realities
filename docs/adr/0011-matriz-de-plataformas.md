# ADR 0011: Matriz de plataformas (escritorio y móvil)

- Estado: aceptado (móvil como objetivo, sin implementar aún)
- Fecha: 2026-12-03

## Contexto

El encargo inicial era un juego de PC (Windows, Linux/Steam Deck, macOS). Se
añade el requisito de que funcione también en **Android e iOS**.

Bevy 0.20 soporta escritorio por defecto y móvil con configuración extra
(cadenas de herramientas Android NDK / Xcode). No todo el código actual es
portable:

- La entrada es solo teclado y mando: en móvil hace falta **táctil**.
- Las rutas de guardado dependían de variables de escritorio.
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
4. **La entrada es una capa sustituible**: teclado y mando ya se fusionan en
   `PlayerActions`. El táctil se añadirá como otra fuente de la misma capa,
   nunca como lectura de eventos en gameplay.

## Consecuencias

- La cámara del Hub sigue a la nave en todas las plataformas.
- Móvil requiere todavía: entrada táctil, UI adaptable a pantallas pequeñas,
  ciclo de vida de app (suspensión/reanudación), compilación con NDK/Xcode y
  medición de rendimiento en dispositivos reales.
- El CI actual compila en Windows, Linux y macOS. Añadir Android/iOS exigiría
  runners específicos (macOS para iOS es obligatorio) y no está disponible
  todavía.
- Ninguna de estas tareas cambia la arquitectura por capas: son soporte de
  plataforma, no reglas de dominio.
