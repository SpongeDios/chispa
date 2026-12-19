# Chispa

Cliente de chat de Twitch para Windows. Ligero, rápido y con estética neón discreta, minimalista, al estilo de una app
de iOS. Hecho con Rust y [Tauri](https://tauri.app).

Hace pocas cosas y bien:

- Funciona solo con tu cuenta de Twitch.
- Lee el chat de un canal en vivo, con emotes de Twitch, 7TV, BTTV y FFZ.
- Escribe en el chat y responde a los mensajes.
- Junta tus menciones en un panel para responderlas con un clic.

Estado: etapa 2. Inicia sesión con Twitch, lee el chat de un canal con insignias y emotes (Twitch, 7TV, BTTV y FFZ),
escribe y responde a tus menciones. Ver [PLAN.md](PLAN.md).

## Correr

```sh
npm ci
npm run tauri -- dev
```

Solo la interfaz, en el navegador y con datos de muestra: `npm run dev` y abre
`http://127.0.0.1:1420/?login=tu_nombre&sample` (el chat), o `?code` (la pantalla del código de login).

## Documentación

- [AGENTS.md](AGENTS.md): las reglas del proyecto (valen para personas y agentes).
- [docs/development.md](docs/development.md): estructura, cómo correrlo y cómo viaja un pedido.
- [CONTRIBUTING.md](CONTRIBUTING.md): cómo sumar una función o un pedido.

La arquitectura está adaptada de [lazy-worker](https://github.com/rendis/lazy-worker) (MIT); ver
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
