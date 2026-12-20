# Plan de Chispa

## Metas medibles

Son objetivos. Cada etapa mide y anota el resultado aquí.

| Meta | Objetivo | Medido |
| :--- | :--- | :--- |
| Ejecutable | un solo `.exe`, < 15 MB | 10,2 MB (`chispa.exe` release, etapa 1; 8,3 MB en la etapa 0) |
| Memoria | lo más bajo posible con un chat activo (WebView2 incluido) | ~267 MB privados en 7 procesos con el chat de un canal en vivo a los 30 s (etapa 2); ~170 MB en el login (etapa 0) |
| Arranque | < 0,5 s hasta ver el chat | — |
| Fluidez | 60 fps con chat rápido y emotes animados | — |

## Decisiones

- **Arquitectura:** copiada de [lazy-worker](https://github.com/rendis/lazy-worker): Tauri 2 (Rust + webview), interfaz
  en TypeScript sin framework, capas por función, frontera hexagonal en `platform/`, una sola puerta `dispatch` y
  guardianes en `verify`. Reemplaza a gpui. Lo que se gana: CSS para la estética (vidrio, desenfoque, animaciones), GIF y
  WebP animados sin código propio, y mucho más fácil de programar con IA. Lo que se paga: WebView2 usa más memoria que una
  ventana dibujada a mano.
- **Solo con login.** No hay modo anónimo.
- **Leer:** EventSub por WebSocket, suscripción `channel.chat.message` (scope `user:read:chat`).
- **Escribir y responder:** API de Twitch (Send Chat Message), con respuesta a un mensaje concreto.
- **Login:** Device Code Grant con cliente Public (sin client secret). El código de dispositivo evita montar un servidor
  local, y Twitch lo aceptó para esta app (etapa 1). El token vive en el Administrador de credenciales de Windows y nunca
  llega al webview.
- **Un canal a la vez.** Varios canales, más adelante si hace falta.
- **Fuera de alcance:** plugins, moderación avanzada, macOS y Linux, historial completo.

## Pendientes por verificar

- Un evento `channel.chat.message` real capturado, para reemplazar el de muestra en las pruebas.

Resuelto en la etapa 1: un token de usuario con `user:read:chat` lee cualquier canal salvo que esté baneado (documentación
de `channel.chat.message`), y el *Client ID* (cliente Public) ya está registrado.

## Etapas

Cada etapa termina con `npm run verify` en `verify: ok` y una captura de la ventana aprobada.

0. **Estructura (hecha).** La arquitectura de lazy-worker adaptada: capas, `platform/` con el Administrador de
   credenciales y el navegador, `dispatch` con `appInfo`, `session` y `logOut`, guardianes, CI en Windows, y las
   pantallas de login y de chat con datos de muestra.
1. **Base (hecha y probada con una cuenta real).** Login con Twitch por código de dispositivo, sesión validada cada hora,
   y leer el chat de un canal por EventSub: nombres con color, insignias y emotes de Twitch. Recuerda el último canal.
2. **Escribir y menciones (hecha y probada enviando con una cuenta real).** Enviar (Send Chat Message), responder
   tocando una mención, resaltado neón, cada rechazo de Twitch con su motivo, y autocompletar con Tab: `@` y letras
   completan nombres de quienes escribieron; letras solas, emotes del canal y luego nombres.
3. **Emotes de terceros (hecho, adelantado).** 7TV, BTTV y FFZ, globales y del canal, animados, y los que van encima de
   otro (sombreros, máscaras) apilados. Las imágenes las guarda la caché de WebView2; las listas se leen al entrar a un
   canal (las globales, una vez por ejecución).
4. **Estética (hecha): una app de iPhone.** Pestañas abajo (Chat, Menciones con contador rojo, Cuenta), títulos
   grandes, listas agrupadas, caja tipo Mensajes con botón redondo, colores de sistema de iOS y su curva de movimiento.
5. **Versión 0.1.0 (hecha).** Barra de título propia (nombre a la izquierda, minimizar, maximizar y cerrar a la
   derecha, arrastrable), responder a cualquier mensaje del chat (botón al pasar el mouse, y cada respuesta muestra a
   qué mensaje contesta), y el instalador `Chispa_0.1.0_x64-setup.exe` (NSIS, 2,4 MB) publicado como release en GitHub.
6. **Versión 0.1.1 (hecha).** Los GIFs que mandan los suscriptores de nivel 2 y 3 (GIPHY) se ven como GIF, no como su
   título. Formato tomado de un mensaje real con GIF.
