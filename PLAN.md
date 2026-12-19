# Plan de Chispa

## Metas medibles

Son objetivos. Cada etapa mide y anota el resultado aquí.

| Meta | Objetivo | Medido |
| :--- | :--- | :--- |
| Ejecutable | un solo `.exe`, < 15 MB | 8,3 MB (`chispa.exe` release, etapa 0) |
| Memoria | lo más bajo posible con un chat activo (WebView2 incluido) | ~170 MB privados en 7 procesos (la app + 6 de WebView2), pantalla de login, etapa 0 |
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
- **Login:** Device Code Grant con cliente Public (sin client secret). Twitch recomienda PKCE para apps sin servidor;
  el código de dispositivo evita montar un servidor local. Confirmar en la etapa 1. El token vive en el Administrador de
  credenciales de Windows y nunca llega al webview.
- **Un canal a la vez.** Varios canales, más adelante si hace falta.
- **Fuera de alcance:** plugins, moderación avanzada, macOS y Linux, historial completo.

## Pendientes por verificar

- Si un token de usuario puede leer por WebSocket el chat de canales que no son suyos ni modera.
- El *Client ID*: registrar la app en https://dev.twitch.tv/console con Client Type **Public**.

## Etapas

Cada etapa termina con `npm run verify` en `verify: ok` y una captura de la ventana aprobada.

0. **Estructura (hecha).** La arquitectura de lazy-worker adaptada: capas, `platform/` con el Administrador de
   credenciales y el navegador, `dispatch` con `appInfo`, `session` y `logOut`, guardianes, CI en Windows, y las
   pantallas de login y de chat con datos de muestra.
1. **Base.** Login con Twitch y leer el chat de un canal: nombres con color, insignias y emotes de Twitch.
2. **Escribir y menciones.** Enviar, responder desde el panel de menciones, resaltado neón, autocompletar con Tab.
3. **Emotes de terceros.** 7TV, BTTV y FFZ, animados, con caché en disco.
4. **Estética.** Pulir vidrio, acento, tipografía y movimiento con capturas.
5. **Final.** Instalador con ícono.
