/** The shapes that cross the bridge, as `src-tauri/src/dispatch.rs` writes them. */

export type Request =
  | { kind: "appInfo" }
  | { kind: "session" }
  | { kind: "logOut" };

export type Capabilities = { secrets: boolean; webPage: boolean };

export type AppInfo = { version: string; capabilities: Capabilities };

export type Session = { state: "loggedOut" } | { state: "loggedIn"; login: string };

/** One line of chat as the view draws it. Stage 1 fills it from EventSub. */
export type ChatMessage = {
  id: string;
  login: string;
  displayName: string;
  /** `#rrggbb`, or empty when the person never chose one. */
  color: string;
  text: string;
};
