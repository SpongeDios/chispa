# Windows y versiones

## Plataforma

- Chispa es solo para Windows 10 y 11. El webview es WebView2, que ya viene en Windows 11.
- Cada asunto del sistema es un trait en `src-tauri/src/platform/<intencion>.rs` (hoy `secrets.rs` y `web_page.rs`):
  - el adaptador real en `platform/windows/`;
  - la respuesta de un sistema sin adaptador en `platform/unsupported/`;
  - el falso de los tests en `platform/fake/`.
- `platform/mod.rs` es el único archivo que elige adaptador con `cfg`. `main.rs` construye `System` una vez y lo guarda
  en el estado de Tauri.
- Un intento nuevo suma: su trait, los tres adaptadores, su campo en `System`, su bandera en `Capabilities` y los
  mensajes de sus códigos de error en `src/i18n/messages.ts`.

## Seguridad de la ventana

- `tauri.conf.json` fija la política de contenido. Un dominio nuevo de imágenes (los CDN de emotes en la etapa 3) se
  agrega a `img-src` con su motivo en el commit.
- `src-tauri/capabilities/main.json` solo permite `dispatch` a la ventana `main`.

## Íconos

El ícono nace de `assets/icon.svg`. Para regenerarlo: `npx tauri icon assets/icon.svg -o src-tauri/icons` y borrar
después lo que no es de Windows (`android/`, `ios/`, `Square*.png`, `StoreLogo.png`, `icon.icns`, `64x64.png`).

## Compilar

- Desarrollo: `npm run tauri -- dev`.
- Instalador: `npm run tauri -- build` deja el instalador NSIS en `src-tauri/target/release/bundle/nsis/`.

## CI

`.github/workflows/check.yml` corre `npm run verify` en `windows-latest` en cada push a `main` y en cada pull request.
