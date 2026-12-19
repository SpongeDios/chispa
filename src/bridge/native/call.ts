import { invoke } from "@tauri-apps/api/core";
import type { Request } from "../desktop-types";

/** True inside the app. In a browser (`npm run dev`) the preview answers instead. */
export const native = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** Sends one request through `dispatch`, the one command of the app. A refusal arrives as a message key. */
export function call<T>(request: Request): Promise<T> {
  return invoke<T>("dispatch", { request });
}
