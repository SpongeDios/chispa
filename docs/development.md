# Desarrollo

## Estructura

| Ruta | Contiene |
| --- | --- |
| `src/` | La interfaz: TypeScript y CSS, sin framework. Una carpeta por función (`login`, `chat`, `mentions`), la librería de componentes en `ui`, el puente con Rust (`desktop.ts`, con los datos de muestra del navegador en `bridge/preview`) en `bridge`, las palabras en español e inglés (`messages.ts`) en `i18n`, y el marco en `app` (`modules.ts` registra cada función). |
| `src-tauri/src/` | La app en Rust: `main.rs` arma todo, `dispatch.rs` es la única puerta del webview, y hay un módulo por tema (`session.rs`). |
| `src-tauri/src/platform/` | Todo lo del sistema: un trait por intención, los adaptadores de Windows, el adaptador de un sistema sin soporte y los falsos de los tests. |
| `scripts/` | Los guardianes (`check-ui`, `check-layers`, `check-platform`) y `verify`. |
| `docs/agents/` | Las reglas de cada área. |
| [`AGENTS.md`](../AGENTS.md) | Las reglas del proyecto. |

## Correr en local

Requiere Node.js 22.18 o más nuevo, Rust estable y los
[requisitos de Tauri para Windows](https://v2.tauri.app/start/prerequisites/#windows) (Visual Studio Build Tools con
C++ y WebView2).

```sh
npm ci
npm run tauri -- dev
```

`npm run dev` abre solo la interfaz en el navegador, con datos de muestra. Los casos están en
[docs/agents/ui-and-views.md](agents/ui-and-views.md#probar-el-diseño-sin-la-app).

## Antes de un commit

```sh
npm run verify
```

Termina en `verify: ok` o no está listo.

## Cómo viaja un pedido

1. Una función llama a `desktop` (`src/bridge/desktop.ts`), nunca a `invoke`.
2. `desktop` manda `{ kind: "...", ... }` al comando `dispatch`. En el navegador, sin app, responde `bridge/preview`.
3. `dispatch` saca el origen de la etiqueta de la ventana, interpreta el pedido como `Request` y revisa su `access`.
4. `run` lo ejecuta con los adaptadores de `System`. Un error vuelve como un código, que el webview traduce con
   `messages.ts`.
