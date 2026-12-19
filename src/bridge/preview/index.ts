/**
 * What a browser preview shows without the app, so the interface can be designed with `npm run dev`.
 * `?login=<name>` shows the chat of a logged-in person, and `?sample` fills it with sample messages.
 */
import type { AppInfo, ChatMessage, Session } from "../desktop-types";

const query = new URLSearchParams(typeof location === "undefined" ? "" : location.search);

export const appInfo: AppInfo = { version: "preview", capabilities: { secrets: false, webPage: false } };

export function session(): Session {
  const login = query.get("login");
  return login ? { state: "loggedIn", login } : { state: "loggedOut" };
}

export const sampleMessages: ChatMessage[] = query.has("sample")
  ? [
      { id: "1", login: "luna_dev", displayName: "Luna_Dev", color: "#a78bfa", text: "buenas noches chat 👋" },
      { id: "2", login: "kappa_king", displayName: "KappaKing", color: "#34d399", text: "ese último round estuvo brutal" },
      { id: "3", login: "nico", displayName: "nico", color: "", text: "@{login} ¿a qué hora es el stream mañana?" },
      { id: "4", login: "mod_sara", displayName: "Mod_Sara", color: "#f472b6", text: "recuerden: nada de spoilers" },
    ].map(message => ({ ...message, text: message.text.replace("{login}", query.get("login") ?? "tu_nombre") }))
  : [];
