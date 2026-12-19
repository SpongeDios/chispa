/**
 * The component library. Every button, field, status line, empty state, panel and chat line of the interface is built
 * here, and only here may their classes be written (`npm run check:ui`). A piece that a view needs and this file lacks
 * is added here first.
 */
import type { Badge, Part } from "../bridge/desktop-types";
import { h, type Child } from "./dom";

type ButtonOptions = {
  label: string;
  /** `primary` carries the neon accent; use it for one action per screen at most. */
  kind?: "primary" | "quiet";
  disabled?: boolean;
  /** `submit` sends its form. */
  type?: "button" | "submit";
  onClick?: () => void;
};

export function actionButton({ label, kind = "quiet", disabled = false, type = "button", onClick }: ButtonOptions): HTMLButtonElement {
  const button = h("button", { class: `button button-${kind}`, type, disabled }, label);
  if (onClick) button.addEventListener("click", onClick);
  return button;
}

export function textField({ placeholder, label, disabled = false, maxLength }: { placeholder: string; label: string; disabled?: boolean; maxLength?: number }): HTMLInputElement {
  return h("input", {
    class: "field", type: "text", placeholder, "aria-label": label, autocomplete: "off", spellcheck: "false", disabled,
    maxlength: maxLength === undefined ? undefined : String(maxLength),
  });
}

export type Tone = "neutral" | "live" | "warning";

/** A short line of state. `tone` colors it; the words always say the state too. */
export function statusLabel(text: string, tone: Tone = "neutral"): HTMLSpanElement {
  return h("span", { class: `status status-${tone}`, role: "status" }, text);
}

/** Changes the words and the tone of a status line built by `statusLabel`. */
export function setStatus(label: HTMLSpanElement, text: string, tone: Tone): void {
  label.textContent = text;
  label.className = `status status-${tone}`;
}

export function emptyState({ title, note }: { title: string; note?: string }): HTMLDivElement {
  return h("div", { class: "empty-state" }, h("p", { class: "empty-title" }, title), note && h("p", { class: "empty-note" }, note));
}

/** A frosted surface over the window's Mica. */
export function glassPanel(attributes: Record<string, string>, ...children: Child[]): HTMLElement {
  return h("section", { ...attributes, class: `glass ${attributes.class ?? ""}`.trim() }, ...children);
}

/** The login code, large and spaced, so it reads at a glance. */
export function codeDisplay(code: string): HTMLElement {
  return h("output", { class: "code-display", "aria-label": code }, code);
}

/** One line of chat. `highlighted` marks a mention of the person with the accent. Text never becomes HTML. */
export function chatLine({ name, color, badges, parts, action, highlighted }: {
  name: string; color: string; badges: Badge[]; parts: Part[]; action: boolean; highlighted: boolean;
}): HTMLElement {
  const author = h("span", { class: "chat-author" }, ...badges.map(badge => h("img", { class: "badge", src: badge.url, alt: badge.title, title: badge.title })), name);
  if (color) author.style.color = color;
  const text = h("span", { class: action ? "chat-text chat-text-action" : "chat-text" }, ...messageParts(parts));
  return h("article", { class: highlighted ? "chat-line chat-line-mention" : "chat-line" }, author, text);
}

/** The pieces of a message. An overlay emote joins the emote before it in one stack, drawn on top of it. */
function messageParts(parts: Part[]): (Node | string)[] {
  const nodes: (Node | string)[] = [];
  for (const part of parts) {
    if (part.kind === "text") nodes.push(part.text);
    else if (part.kind === "mention") nodes.push(h("span", { class: "mention" }, part.text));
    else {
      const picture = h("img", { class: part.overlay ? "emote emote-overlay" : "emote", src: part.url, alt: part.text, title: part.text, loading: "lazy" });
      // The space between an emote and its overlay goes, so the two can stack.
      const gap = nodes.length >= 2 && typeof nodes.at(-1) === "string" && (nodes.at(-1) as string).trim() === "" ? 1 : 0;
      const below = nodes.at(-1 - gap);
      if (part.overlay && below instanceof HTMLElement && (below.matches("img.emote") || below.matches(".emote-stack"))) {
        nodes.length -= gap;
        if (below.matches(".emote-stack")) below.append(picture);
        else nodes[nodes.length - 1] = h("span", { class: "emote-stack" }, below, picture);
      } else {
        // An overlay with no emote under it shows on its own.
        nodes.push(picture);
      }
    }
  }
  return nodes;
}

/** A count on a title, such as unread mentions. Hidden at zero. */
export function countBadge(count: number): HTMLSpanElement {
  return h("span", { class: "count-badge", hidden: count === 0 }, String(count));
}

/** Changes the number of a `countBadge`. */
export function setCount(badge: HTMLSpanElement, count: number): void {
  badge.textContent = String(count);
  badge.hidden = count === 0;
}
