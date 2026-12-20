# Interfaz y vistas

## Estética: una app de iPhone en modo oscuro

- **Estructura de iOS:** cada pestaña es una `screen` con su `navBar` arriba (título grande, una línea de estado y una
  acción a la derecha) y la `tabBar` abajo (Chat, Menciones, Cuenta), con el contador rojo de iOS. Las listas de
  ajustes son `listGroup` + `listRow` (agrupadas, con separadores que empiezan en el texto). La caja de mensaje imita a
  Mensajes: una cápsula con el botón redondo de enviar (`sendButton`), que solo se enciende con texto.
- **Colores de sistema de iOS** (Human Interface Guidelines, modo oscuro) en `src/ui/palette.css`: fondo negro, grises
  agrupados, etiquetas con sus opacidades. **Un solo tinte:** `--accent`, el systemCyan de iOS (#64D2FF), que conserva el
  neón de Chispa. Se usa poco: la pestaña activa, una mención, el cursor, el botón principal. Un color nuevo se agrega
  como variable en `palette.css`, nunca suelto en otro CSS.
- **Letra:** la de Apple si está instalada (`-apple-system`, SF Pro); en Windows, Segoe UI Variable. Tamaños de iOS:
  título grande de 30 px, cuerpo de 15–17 px, notas de 13 px.
- **Íconos:** `icon()` en `ui.ts`, trazos de 24 unidades en el color del texto. Marcado fijo, nunca armado con datos.
- **Un botón principal por pantalla**, como mucho (`kind: "primary"`). Las acciones de barra son `kind: "plain"`.
- **Barra de título propia:** la ventana no tiene marco de Windows (`decorations: false` en `tauri.conf.json`).
  `titleBar` en `ui.ts` dibuja el nombre y los tres botones; arrastrar la barra mueve la ventana
  (`data-tauri-drag-region`) y doble clic la maximiza. Los botones piden `window` por `dispatch` (minimizar,
  maximizar o restaurar, cerrar). `main.ts` la pone arriba de toda pantalla.
- **Responder:** cada línea de chat trae un botón de responder que aparece al pasar el mouse (`chatLine` con
  `onReply`), y una respuesta muestra arriba, en gris, a quién y qué contesta.

## Movimiento

- Toda animación toma su curva y su duración de `src/ui/motion.ts` (y de las `--motion-*` de `base.css`, que tienen
  los mismos valores).
- Un mensaje nuevo entra con `enter`. Un contenido que reemplaza a otro, con `fadeIn`.
- La curva es la de iOS, `cubic-bezier(.32, .72, 0, 1)`.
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
- `http://127.0.0.1:1420/?login=tu_nombre&sample&channel=Nissaxter`: el chat de un canal con mensajes de muestra y
  una mención.
- `http://127.0.0.1:1420/?code`: la pantalla del código de inicio de sesión.

Toda pantalla nueva suma su caso de muestra en `src/bridge/preview/`.
