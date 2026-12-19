# Interfaz y vistas

## Estética: neón discreto, tipo iOS

- **Fondo:** la ventana usa el Mica de Windows 11 (`tauri.conf.json`, `windowEffects`). Encima van superficies de
  vidrio casi negras (`glassPanel`, `--glass`) con desenfoque.
- **Un solo acento:** `--accent` en `src/ui/palette.css`. Se usa poco: una mención, el cursor, el botón principal, el
  foco. Un color nuevo se agrega como variable en `palette.css`, nunca suelto en otro CSS.
- **Formas:** esquinas de `--radius` (14 px) en paneles y pastillas redondas en botones y campos.
- **Letra:** Segoe UI Variable (la de Windows 11). Títulos con `--font-display`.
- **Un botón principal por pantalla**, como mucho (`kind: "primary"`).

## Movimiento

- Toda animación toma su curva y su duración de `src/ui/motion.ts` (y de las `--motion-*` de `base.css`, que tienen
  los mismos valores).
- Un mensaje nuevo entra con `enter`. Un contenido que reemplaza a otro, con `fadeIn`.
- Con "reducir movimiento" activado en Windows no se anima nada (`reducedMotion`).

## Librería de componentes

- `src/ui/ui.ts` construye cada botón, campo, estado, estado vacío, panel, línea de chat y contador. Solo `ui.ts` y
  `dom.ts` escriben esas clases; `npm run check:ui` lo hace cumplir.
- Una vista nunca cambia `.hidden` directo: usa `show` de `src/ui/dom.ts`.
- Cada función tiene su CSS al lado (`src/chat/chat.css`) para su disposición, sin redefinir las piezas de la librería.

## Probar el diseño sin la app

`npm run dev` abre la interfaz en el navegador con los datos de `src/bridge/preview/`:

- `http://127.0.0.1:1420/`: la pantalla de inicio de sesión.
- `http://127.0.0.1:1420/?login=tu_nombre`: el chat de alguien con sesión.
- `http://127.0.0.1:1420/?login=tu_nombre&sample`: el mismo chat con mensajes de muestra y una mención.

Toda pantalla nueva suma su caso de muestra en `src/bridge/preview/`.
