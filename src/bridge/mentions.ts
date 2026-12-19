/**
 * Whether a line names the person. Chat and Mentions both need it, so it lives in bridge: features never import
 * each other.
 */
import type { ChatLine } from "./desktop-types";

/** True when `text` says `@login`, or `login` as a whole word, in any case. */
export function mentions(text: string, login: string): boolean {
  if (!login) return false;
  const name = login.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`(^|[^\\w])@?${name}(?![\\w])`, "iu").test(text);
}

/** True when a line that someone else wrote names the person, by a Twitch mention or by name in the text. */
export function namesMe(line: ChatLine, login: string): boolean {
  if (!login || line.login.toLowerCase() === login.toLowerCase()) return false;
  return line.parts.some(part =>
    part.kind === "mention" ? part.login.toLowerCase() === login.toLowerCase() : part.kind === "text" && mentions(part.text, login));
}
