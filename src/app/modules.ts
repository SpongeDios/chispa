/**
 * The registry of the features. A feature exports one `Feature`, and `main.ts` mounts it. This is the one file of
 * `app` a feature may import (`npm run check:layers`).
 */
import type { Session } from "../bridge/desktop";

/** What a feature gets when it mounts: the session, and a way to ask the frame to read the session again. */
export type Context = { session: Session; refresh: () => void };

export type Feature = {
  id: "login" | "chat" | "mentions";
  /** Builds the feature's piece of the screen. */
  mount: (context: Context) => HTMLElement;
};
