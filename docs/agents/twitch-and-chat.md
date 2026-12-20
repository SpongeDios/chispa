# Twitch y chat

## Decidido

- **Solo con sesión.** No hay lectura anónima.
- **Client ID:** `6no0wtov0i7royomekuo8ehl2hmmmt`, cliente **Public**, en `src-tauri/src/twitch/mod.rs`. No es secreto:
  Chatterino hace lo mismo (`src/providers/twitch/TwitchCommon.hpp`). Scopes: `user:read:chat user:write:chat`.
- **Iniciar sesión:** Device Code Grant sin client secret (`twitch/auth.rs`). La app pide un código, abre
  twitch.tv/activate y consulta `/oauth2/token` cada `interval` segundos. Probado el 2026-12-19: `/oauth2/device` con este
  Client ID devolvió un código válido. El refresh token sirve una sola vez y vence a los 30 días sin uso; el access token
  dura unas 4 horas. https://dev.twitch.tv/docs/authentication/getting-tokens-oauth/#device-code-grant-flow
- **La sesión** (`session.rs`) se guarda en el Administrador de credenciales de Windows (servicio `chispa`, cuenta
  `twitch-session`) y nunca llega al webview. Se valida al abrir y cada hora (`service::check_every_hour`), como pide
  Twitch; si el token venció se renueva, y si la renovación falla se borra y la interfaz vuelve al login. Sin internet se
  conserva.
- **Leer:** EventSub por WebSocket (`twitch/eventsub.rs`), suscripción `channel.chat.message` v1 con
  `broadcaster_user_id` y `user_id`. Un token de usuario con `user:read:chat` lee cualquier canal salvo que esté baneado
  (403). La suscripción va dentro de los 10 s después del `session_welcome`. `session_reconnect` mueve la conexión sin
  suscribir de nuevo; un corte reconecta con espera creciente. https://dev.twitch.tv/docs/eventsub/handling-websocket-events/
- **Límites de EventSub:** 3 conexiones por token y 300 suscripciones por conexión. Chispa usa una conexión y una
  suscripción (un canal a la vez).
- **Insignias:** Helix `chat/badges/global` y `chat/badges?broadcaster_id=`; las del canal ganan. Solo se aceptan
  imágenes de `static-cdn.jtvnw.net`, la única dirección de imágenes que permite la CSP.
- **Emotes de Twitch:** `https://static-cdn.jtvnw.net/emoticons/v2/{id}/{animated|static}/dark/2.0`, animado cuando el
  emote lo es.
- **Emotes de 7TV, BTTV y FFZ:** `src-tauri/src/emotes.rs`. Ganan los del canal sobre los globales y, a igualdad,
  7TV, luego BTTV, luego FFZ. Cada palabra del texto que coincide se vuelve emote (`chat::with_emotes`). Los que van encima
  del emote anterior (`overlay`: la marca 256 de 7TV, la lista fija de BTTV) se apilan en `src/ui/ui.ts`. Las imágenes
  salen de `cdn.7tv.app` y `cdn.betterttv.net` (FFZ por la caché de BTTV), los únicos hosts nuevos de la CSP.
- **GIFs:** los suscriptores de nivel 2 y 3 mandan GIFs de GIPHY. Llegan como fragmento `gif` con `gif.url`, que se
  usa entero (Twitch pide no cambiarlo); el texto del fragmento es el título entre corchetes. `chat::gif_url` solo
  acepta `https://` en `giphy.com` o un subdominio suyo (los vistos: `media3.giphy.com`); si no, queda el título como
  texto. La CSP permite `https://*.giphy.com`. Se dibujan en su propia línea, hasta 120 px de alto (`.chat-gif`).
- **Si la ventana se queda en blanco:** `platform::ViewWatch` + `recovery.rs` recargan la página o reinician la app, y
  lo anotan en `%LOCALAPPDATA%\io.github.spongedios.chispa\logs\chispa.log`.
- **Escribir y responder:** `helix::send_chat` (Send Chat Message, `POST /helix/chat/messages`, máximo 500 caracteres).
  Twitch puede contestar 200 y aun así no enviarlo: `drop_reason.code` se vuelve un código con palabras (`helix::sent`).
  La respuesta a un mensaje va en `reply_parent_message_id`; el mensaje elegido vive en `src/bridge/reply.ts`, que
  llenan el botón de responder de cada línea y Menciones, y que Chat lee. Las respuestas que llegan traen el campo
  `reply` de EventSub: `ChatLine.reply` guarda a quién contestan y su texto, y se quita del texto la mención inicial
  `@nombre` que Twitch agrega sola (`strip_reply_mention`). Si el token venció, `Service::send` renueva la sesión y reintenta una vez.
- **Menciones:** `src/bridge/mentions.ts` (`namesMe`) decide qué línea nombra a la persona: una mención de Twitch o su
  nombre como palabra. Chat y Menciones lo comparten.

## Cómo viaja un mensaje

`eventsub::follow` → `chat::ChatLine` (texto, emotes y menciones en `parts`; colores e insignias ya limpios) → evento
`chat` de Tauri → `desktop.onChat` → `chatLine` en `src/ui/ui.ts`. El texto nunca se vuelve HTML.

## Pruebas

Los lectores de Twitch se prueban sin red, con respuestas escritas a partir de la documentación (`#[cfg(test)]` en cada
módulo de `src-tauri/src/twitch/`). Pendiente: reemplazar el evento de chat de muestra por uno real capturado.
