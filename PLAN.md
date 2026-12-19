# Plan de Chispa

## Metas medibles

Son objetivos, no cifras ya medidas. Cada etapa las mide y anota el resultado aquí.

| Meta | Objetivo | Medido |
| :--- | :--- | :--- |
| Ejecutable | un solo `.exe`, < 15 MB | — |
| Memoria | < 80 MB de RAM con un chat activo | — |
| Arranque | < 0,5 s hasta ver el chat | — |
| Fluidez | 60 fps con chat rápido y emotes animados | — |

## Decisiones

- **Solo con login.** No hay modo anónimo.
- **Leer:** EventSub por WebSocket, suscripción `channel.chat.message` (scope `user:read:chat`).
  Es la vía que recomienda Twitch: https://dev.twitch.tv/docs/chat/irc-migration/
- **Escribir y responder:** API de Twitch (Send Chat Message), con respuesta a un mensaje concreto.
- **Login:** Device Code Grant (código en twitch.tv/activate, sin client secret). *Sin verificar:
  confirmar en la etapa 1 que Twitch lo permite para esta app.* Token en el Administrador de
  credenciales de Windows.
- **Ventana:** gpui (el motor de Zed), versión fijada. Plan B: iced, si gpui no cumple la meta de
  fluidez en la etapa 1.
- **Un canal a la vez.** Varios canales, más adelante si hace falta.
- **Fuera de alcance:** plugins, moderación avanzada, macOS y Linux, historial completo.

## Pendientes por verificar

- Si un token de usuario puede leer por WebSocket el chat de canales que no son suyos ni modera.
  Hay un hilo que sugiere condiciones:
  https://discuss.dev.twitch.com/t/giving-broadcasters-control-concurrent-join-limits-for-irc-and-eventsub/54997
- Si gpui puede usar el desenfoque translúcido de Windows 11 (Mica o acrílico).
- El *Client ID*: hay que registrar la app en https://dev.twitch.tv/console (lo hace el dueño de la cuenta).

## Etapas

Cada etapa termina con sus tests pasando y una captura de la ventana aprobada.

1. **Base.** Login y leer el chat de un canal: nombres con color, insignias y emotes de Twitch.
   Prueba de rendimiento de gpui con 2.000 mensajes y emotes animados.
2. **Escribir y menciones.** Caja para escribir, panel lateral de menciones (clic para responder),
   resaltado neón de las menciones, autocompletar con Tab.
3. **Emotes de terceros.** 7TV, BTTV y FFZ, animados, con caché en disco.
4. **Estética.** Fondo casi negro translúcido, un solo acento neón usado poco (menciones, cursor,
   enviar), esquinas redondeadas, tipografía limpia, mensajes que entran deslizándose.
5. **Final.** Un `.exe` con ícono.

## Cómo se trabaja (vibecoding sin que se rompa)

- Módulos chicos y separados: `auth`, `twitch` (EventSub y API), `emotes`, `ui`, `config`.
  Un cambio toca un módulo.
- El lector de mensajes se prueba con eventos reales de Twitch guardados como fixtures.
- Con gpui no se adivina la API: se lee el código fuente de la versión fijada.
