# Twitch y chat

Esta guía crece en la etapa 1. Lo decidido hasta ahora:

- **Solo con sesión.** No hay lectura anónima.
- **Leer:** EventSub por WebSocket, suscripción `channel.chat.message`, scope `user:read:chat`
  (https://dev.twitch.tv/docs/chat/irc-migration/).
- **Escribir y responder:** la API de Twitch (Send Chat Message), con respuesta a un mensaje concreto.
- **Iniciar sesión:** Device Code Grant con un cliente **Public**, sin client secret. Twitch recomienda PKCE para apps
  sin servidor; se eligió el código de dispositivo porque no necesita un servidor local de redirección. Confirmar en la
  etapa 1 que Twitch lo acepta para esta app (https://dev.twitch.tv/docs/authentication/getting-tokens-oauth/).
- **El Client ID** no es secreto y vive en la configuración del código. El token sí, y vive solo en
  `platform::SecretStore` (`src-tauri/src/session.rs`).
- **Menciones:** `src/bridge/mentions.ts` decide qué mensaje nombra a la persona. Chat y Menciones lo comparten.

## Pendiente de verificar

- Si un token de usuario puede leer por WebSocket el chat de canales que no son suyos ni modera:
  https://discuss.dev.twitch.com/t/giving-broadcasters-control-concurrent-join-limits-for-irc-and-eventsub/54997
- Los límites de suscripciones de EventSub por conexión.

## Pruebas

El lector de eventos se prueba con eventos reales de Twitch guardados como fixtures en `src-tauri/tests/fixtures/`,
sin red.
