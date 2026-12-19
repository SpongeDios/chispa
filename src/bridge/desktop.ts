/** The one door from the interface to the app. Features call `desktop`, never `invoke`. */
import type { AppInfo, ChatMessage, Session } from "./desktop-types";
import { call, native } from "./native/call";
import * as preview from "./preview";

export * from "./desktop-types";

export const desktop = {
  native,
  appInfo: (): Promise<AppInfo> => (native ? call({ kind: "appInfo" }) : Promise.resolve(preview.appInfo)),
  session: (): Promise<Session> => (native ? call({ kind: "session" }) : Promise.resolve(preview.session())),
  logOut: (): Promise<void> => (native ? call({ kind: "logOut" }) : Promise.resolve()),
  /** The messages a preview shows. The app streams real ones from stage 1. */
  sampleMessages: (): ChatMessage[] => (native ? [] : preview.sampleMessages),
};
