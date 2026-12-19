/**
 * The registry of the features. A feature exports one `Feature`, and `main.ts` mounts it. This is the one file of
 * `app` a feature may import (`npm run check:layers`).
 */
import type { Session } from "../bridge/desktop";

/**
 * What a feature gets when it mounts: the session, a way to ask the frame to read the session again, and `onUnmount`
 * to stop what it started (a listener, a timer) when the frame replaces it.
 */
export type Context = { session: Session; refresh: () => void; onUnmount: (stop: () => void) => void };

export type Feature = {
  id: "login" | "chat" | "mentions" | "account";
  /** Builds the feature's piece of the screen. */
  mount: (context: Context) => HTMLElement;
};
