/**
 * What a browser preview shows without the app, so the interface can be designed with `npm run dev`.
 * - `?login=<name>` shows the chat of a logged-in person.
 * - `?sample` streams sample lines, one of them a mention.
 * - `?code` shows the login code screen.
 * - `?channel=<name>` opens the chat of that channel, as if it were the one remembered.
 */
import type { AppInfo, Channel, ChatLine, ChatUpdate, LoginCode, Session } from "../desktop-types";

const query = new URLSearchParams(typeof location === "undefined" ? "" : location.search);
const me = query.get("login") ?? "tu_nombre";
// The chat remembers its channel under this key (src/chat/chat.ts).
if (query.has("channel")) localStorage.setItem("chispa.channel", query.get("channel") ?? "");

export const appInfo: AppInfo = { version: "preview", capabilities: { secrets: false, webPage: false, viewWatch: false } };

export function session(): Session {
  return query.has("login") ? { state: "loggedIn", login: me } : { state: "loggedOut" };
}

export const loginCode: LoginCode = { userCode: "ABCD1234", verificationUri: "https://www.twitch.tv/activate", expiresIn: 1800, opened: true };

/** The login screen opens on its code with `?code`. */
export const startsOnCode = query.has("code");

export function join(channel: string): Channel {
  return { login: channel.toLowerCase(), displayName: channel, emotes: ["Clap", "catJAM", "LULW", "peepoHappy"] };
}

const line = (id: string, displayName: string, color: string, parts: ChatLine["parts"]): ChatLine =>
  ({ id, login: displayName.toLowerCase(), displayName, color, badges: [], parts, action: false, reply: null });

export const sampleLines: ChatLine[] = [
  line("1", "Luna_Dev", "#a78bfa", [{ kind: "text", text: "buenas noches chat 👋" }]),
  line("2", "KappaKing", "#34d399", [{ kind: "text", text: "ese último round estuvo brutal" }]),
  line("3", "nico", "", [{ kind: "mention", text: `@${me}`, login: me }, { kind: "text", text: " ¿a qué hora es el stream mañana?" }]),
  line("4", "Mod_Sara", "#f472b6", [{ kind: "text", text: "recuerden: nada de spoilers" }]),
  {
    ...line("5", "KappaKing", "#34d399", [{ kind: "text", text: "a las 8, como siempre" }]),
    reply: { id: "3", login: "nico", displayName: "nico", text: `@${me} ¿a qué hora es el stream mañana?` },
  },
  // A real GIF read in a channel's chat: Twitch sends the GIPHY address whole.
  line("6", "Luna_Dev", "#a78bfa", [{
    kind: "gif",
    text: "[The L Word GIF by SHOWTIME]",
    url: "https://media3.giphy.com/media/1Yd70DhNIgWbNVfhvI/giphy.gif?cid=095d7a5d19yvzfpy5p9m4wo1ae87br8dp4bczphl6imiycmv&ep=v1_gifs_search&rid=giphy.gif&ct=g",
  }]),
];

/** Plays the sample stream to whoever hears the chat. */
export function hearChat(handle: (update: ChatUpdate) => void): () => void {
  const timers = [window.setTimeout(() => handle({ kind: "status", status: "live", code: null }), 300)];
  if (query.has("sample")) sampleLines.forEach((sample, index) => timers.push(window.setTimeout(() => handle({ kind: "line", line: sample }), 600 + index * 500)));
  return () => timers.forEach(timer => window.clearTimeout(timer));
}
