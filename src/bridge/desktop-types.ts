/** The shapes that cross the bridge, as `src-tauri/src/dispatch.rs` and `service.rs` write them. */

export type Request =
  | { kind: "appInfo" }
  | { kind: "session" }
  | { kind: "logIn" }
  | { kind: "reopenLoginPage" }
  | { kind: "cancelLogIn" }
  | { kind: "logOut" }
  | { kind: "join"; channel: string }
  | { kind: "leave" }
  | { kind: "send"; text: string; replyTo?: string }
  | { kind: "window"; action: WindowAction };

/** What the buttons of the app's own title bar ask of the window. */
export type WindowAction = "minimize" | "toggleMaximize" | "close";

export type Capabilities = { secrets: boolean; webPage: boolean; viewWatch: boolean };

export type AppInfo = { version: string; capabilities: Capabilities };

export type Session = { state: "loggedOut" } | { state: "loggedIn"; login: string };

/** The code the person enters at twitch.tv/activate. */
export type LoginCode = { userCode: string; verificationUri: string; expiresIn: number; opened: boolean };

/** `emotes`: the emote words of 7TV, BTTV and FFZ in this chat, for Tab completion. */
export type Channel = { login: string; displayName: string; emotes: string[] };

export type Badge = { title: string; url: string };

export type Part =
  | { kind: "text"; text: string }
  /** `overlay`: the emote sits on top of the one before it, such as a hat. */
  | { kind: "emote"; text: string; url: string; overlay: boolean }
  | { kind: "mention"; text: string; login: string }
  /** A GIF from GIPHY; `text` is its title, such as `[The L Word GIF by SHOWTIME]`. */
  | { kind: "gif"; text: string; url: string };

/** One line of chat. Every address in it points to a host the CSP allows (Twitch, 7TV, BTTV, GIPHY). */
export type ChatLine = {
  id: string;
  login: string;
  displayName: string;
  /** `#rrggbb`, or empty when the person never chose one. */
  color: string;
  badges: Badge[];
  parts: Part[];
  /** A `/me` message. */
  action: boolean;
  /** The message this one answers, or null. */
  reply: ReplyView | null;
};

/** The message a line answers: who wrote it and what it said. */
export type ReplyView = { id: string; login: string; displayName: string; text: string };

export type ChatStatus = "connecting" | "live" | "reconnecting" | "failed";

export type ChatUpdate =
  | { kind: "status"; status: ChatStatus; code: string | null }
  | { kind: "line"; line: ChatLine };
