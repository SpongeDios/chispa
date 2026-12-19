# Chispa: reglas del proyecto

Invariantes globales. Las reglas de cada área viven en `docs/agents/`: lee la guía que corresponde antes de cambiar código
de esa área. Valen para todo cambio, lo haga una persona o un agente. La arquitectura copia la de
[lazy-worker](https://github.com/rendis/lazy-worker) (MIT, ver `THIRD_PARTY_NOTICES.md`).

## Guías por área (leer antes de editar)

| Área | Guía | Léela cuando cambies… |
| --- | --- | --- |
| Interfaz y vistas | [docs/agents/ui-and-views.md](docs/agents/ui-and-views.md) | `src/ui/`, `src/app/`, `src/login/`, `src/chat/`, `src/mentions/`, `index.html` o cualquier CSS |
| Twitch y chat | [docs/agents/twitch-and-chat.md](docs/agents/twitch-and-chat.md) | el login, el token, EventSub, la API de Twitch, los emotes o las menciones |
| Windows y versiones | [docs/agents/windows-and-releases.md](docs/agents/windows-and-releases.md) | `src-tauri/src/platform/`, `tauri.conf.json`, íconos, el instalador o la CI |

## Invariantes globales

- **Idioma:** código, identificadores y comentarios en inglés. Documentación en español. Las palabras que lee la persona
  viven todas en `src/i18n/messages.ts`, en español e inglés lado a lado.
- **Capas del frontend (`src/`):** una carpeta por función (`login`, `chat`, `mentions`); las piezas compartidas en
  `src/ui/`; el puente con Rust y los datos de muestra del navegador en `src/bridge/`; las palabras en `src/i18n/`; y el
  marco en `src/app/`. Una función importa solo su carpeta, `ui`, `bridge`, `i18n` y `app/modules.ts`, nunca otra
  función. Lo que necesitan dos funciones va a `ui` o `bridge`. `npm run check:layers` lo hace cumplir.
- **Frontera hexagonal (`src-tauri/src/platform/`):** la lógica no conoce el sistema. Todo lo del sistema va detrás de un
  trait por intención en `platform/<intencion>.rs`, con adaptadores en `windows/`, `unsupported/` y `fake/`, elegidos una
  sola vez en `platform/mod.rs`. Nada de `cfg(windows)`, `keyring::`, `open::` ni rutas de Windows fuera de `platform/`.
  `npm run check:platform` lo hace cumplir con una lista que solo puede achicarse (`scripts/platform-leaks.allow`).
- **Una sola puerta (`src-tauri/src/dispatch.rs`):** toda llamada del webview pasa por `dispatch`. Cada variante de
  `Request` declara `access` e `is_read` explícitamente, sin brazo por defecto. El origen sale de la etiqueta de la
  ventana, nunca de los datos del pedido. Un error viaja como un código que es una clave de `messages.ts`, nunca como el
  texto de un error del sistema.
- **El token nunca sale de Rust:** vive en el Administrador de credenciales de Windows (`platform::SecretStore`). El
  webview solo sabe si hay sesión y el nombre de usuario. Un test lo comprueba (`session.rs`).
- **Ligero:** antes de sumar una dependencia, de npm o de Cargo, di qué pesa y por qué no alcanza con lo que hay. El
  frontend no usa framework.
- **Chequeos obligatorios:** `npm run verify` (tipos, guardianes de interfaz, capas y plataforma, tests web, build,
  Clippy con `-D warnings` y `cargo test`). Un cambio no está listo si `verify` no termina en `verify: ok`.

## Construir vistas

Toda pantalla se arma con `src/ui/ui.ts` y `src/ui/dom.ts`. Nunca escribas a mano una clase de la librería ni cambies
`.hidden` directo (usa `show`): `npm run check:ui` lo hace cumplir. Si falta una pieza, se agrega primero a `ui.ts`.
Las reglas completas de estética y movimiento están en [docs/agents/ui-and-views.md](docs/agents/ui-and-views.md).

## Palabras

Un comportamiento usa una sola palabra en cada idioma (`src/i18n/messages.test.ts` prohíbe las demás):

- **Iniciar sesión / Log in**, **Cerrar sesión / Log out**: nunca "loguear", "login" como verbo, "sign in" ni "sign out".
- **Mención / Mention**: un mensaje que nombra a la persona.
- **Enviar / Send**, **Responder / Reply**.
