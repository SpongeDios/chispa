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
- **Escribir y responder (etapa 2):** la API de Twitch (Send Chat Message), con respuesta a un mensaje concreto.
- **Menciones:** `src/bridge/mentions.ts` (`namesMe`) decide qué línea nombra a la persona: una mención de Twitch o su
  nombre como palabra. Chat y Menciones lo comparten.

## Cómo viaja un mensaje

`eventsub::follow` → `chat::ChatLine` (texto, emotes y menciones en `parts`; colores e insignias ya limpios) → evento
`chat` de Tauri → `desktop.onChat` → `chatLine` en `src/ui/ui.ts`. El texto nunca se vuelve HTML.

## Pruebas

Los lectores de Twitch se prueban sin red, con respuestas escritas a partir de la documentación (`#[cfg(test)]` en cada
módulo de `src-tauri/src/twitch/`). Pendiente: reemplazar el evento de chat de muestra por uno real capturado.
