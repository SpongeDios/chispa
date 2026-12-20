/** The one door from the interface to the app. Features call `desktop`, never `invoke` or `listen`. */
import type { AppInfo, Channel, ChatUpdate, LoginCode, Session, WindowAction } from "./desktop-types";
import { call, hear, native } from "./native/call";
import * as preview from "./preview";

export * from "./desktop-types";

const never = (): (() => void) => () => {};

export const desktop = {
  native,
  appInfo: (): Promise<AppInfo> => (native ? call({ kind: "appInfo" }) : Promise.resolve(preview.appInfo)),
  session: (): Promise<Session> => (native ? call({ kind: "session" }) : Promise.resolve(preview.session())),
  logIn: (): Promise<LoginCode> => (native ? call({ kind: "logIn" }) : Promise.resolve(preview.loginCode)),
  reopenLoginPage: (): Promise<void> => (native ? call({ kind: "reopenLoginPage" }) : Promise.resolve()),
  cancelLogIn: (): Promise<void> => (native ? call({ kind: "cancelLogIn" }) : Promise.resolve()),
  logOut: (): Promise<void> => (native ? call({ kind: "logOut" }) : Promise.resolve()),
  join: (channel: string): Promise<Channel> => (native ? call({ kind: "join", channel }) : Promise.resolve(preview.join(channel))),
  leave: (): Promise<void> => (native ? call({ kind: "leave" }) : Promise.resolve()),
  /** Minimizes, maximizes or closes the window, from the app's own title bar. */
  window: (action: WindowAction): Promise<void> => (native ? call({ kind: "window", action }) : Promise.resolve()),
  /** Writes in the chat being read; `replyTo` is the id of the message it answers. */
  send: (text: string, replyTo?: string): Promise<void> => (native ? call({ kind: "send", text, replyTo }) : Promise.resolve()),
  /** The session changed: ask for it again. */
  onSession: (handle: () => void): (() => void) => (native ? hear("session", handle) : never()),
  /** The login ended without a session; `code` says why. */
  onLoginEnded: (handle: (code: string) => void): (() => void) =>
    native ? hear<{ code: string }>("login", ended => handle(ended.code)) : never(),
  /** Every status and line of the chat being followed. */
  onChat: (handle: (update: ChatUpdate) => void): (() => void) => (native ? hear("chat", handle) : preview.hearChat(handle)),
  /** The login screen of a preview opens on its code. */
  previewStartsOnCode: !native && preview.startsOnCode,
};
