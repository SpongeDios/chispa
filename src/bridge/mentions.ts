/**
 * Whether a message names the person. Chat and Mentions both need it, so it lives in bridge: features never import
 * each other.
 */
import type { ChatMessage } from "./desktop-types";

/** True when `text` says `@login`, or `login` as a whole word, in any case. */
export function mentions(text: string, login: string): boolean {
  if (!login) return false;
  const name = login.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`(^|[^\\w])@?${name}(?![\\w])`, "iu").test(text);
}

/** The messages that name the person and that they did not write. */
export function mentionsOf(messages: ChatMessage[], login: string): ChatMessage[] {
  return messages.filter(message => message.login.toLowerCase() !== login.toLowerCase() && mentions(message.text, login));
}
