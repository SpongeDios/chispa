# Contribuir

1. Lee [AGENTS.md](AGENTS.md) y la guía del área que vas a tocar en `docs/agents/`.
2. Haz el cambio más chico que resuelva una cosa.
3. Corre `npm run verify` hasta que diga `verify: ok`.
4. Si cambia algo que se ve, adjunta una captura de la ventana.

## Sumar una función de la interfaz

1. Crea su carpeta en `src/<funcion>/` con un `Feature` (`src/app/modules.ts`).
2. Agrega su nombre a `FEATURES` en `scripts/check-layers.mjs` y a `Feature["id"]`.
3. Móntala en `src/app/main.ts`.
4. Sus palabras van a `src/i18n/messages.ts`, en los dos idiomas.
5. Suma su caso de muestra en `src/bridge/preview/`.

## Sumar un pedido a Rust

1. Agrega la variante a `Request` (`src-tauri/src/dispatch/request.rs`) y decide su `access` e `is_read`.
2. Ejecútalo en `run` (`src-tauri/src/dispatch.rs`).
3. Agrega su forma a `Request` en `src/bridge/desktop-types.ts` y su llamada en `src/bridge/desktop.ts`, con su respuesta
   de muestra.
4. Cada código de error nuevo necesita su mensaje; `messages.test.ts` lo comprueba.
