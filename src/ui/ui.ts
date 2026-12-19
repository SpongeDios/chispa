/**
 * The component library. Every button, field, status line, empty state and panel of the interface is built here, and
 * only here may their classes be written (`npm run check:ui`). A piece that a view needs and this file lacks is added
 * here first.
 */
import { h, type Child } from "./dom";

type ButtonOptions = {
  label: string;
  /** `primary` carries the neon accent; use it for one action per screen at most. */
  kind?: "primary" | "quiet";
  disabled?: boolean;
  onClick?: () => void;
};

export function actionButton({ label, kind = "quiet", disabled = false, onClick }: ButtonOptions): HTMLButtonElement {
  const button = h("button", { class: `button button-${kind}`, type: "button", disabled }, label);
  if (onClick) button.addEventListener("click", onClick);
  return button;
}

export function textField({ placeholder, label }: { placeholder: string; label: string }): HTMLInputElement {
  return h("input", { class: "field", type: "text", placeholder, "aria-label": label, autocomplete: "off", spellcheck: "false" });
}

/** A short line of state. `tone` colors it; the words always say the state too. */
export function statusLabel(text: string, tone: "neutral" | "live" | "warning" = "neutral"): HTMLSpanElement {
  return h("span", { class: `status status-${tone}`, role: "status" }, text);
}

export function emptyState({ title, note }: { title: string; note?: string }): HTMLDivElement {
  return h("div", { class: "empty-state" }, h("p", { class: "empty-title" }, title), note && h("p", { class: "empty-note" }, note));
}

/** A frosted surface over the window's Mica. */
export function glassPanel(attributes: Record<string, string>, ...children: Child[]): HTMLElement {
  return h("section", { ...attributes, class: `glass ${attributes.class ?? ""}`.trim() }, ...children);
}

/** One line of chat. `highlighted` marks a mention of the person with the accent. */
export function chatLine({ name, color, text, highlighted }: { name: string; color: string; text: string; highlighted: boolean }): HTMLElement {
  const author = h("span", { class: "chat-author" }, name);
  if (color) author.style.color = color;
  return h("article", { class: highlighted ? "chat-line chat-line-mention" : "chat-line" }, author, h("span", { class: "chat-text" }, text));
}

/** A count on a title, such as unread mentions. Hidden at zero. */
export function countBadge(count: number): HTMLSpanElement {
  return h("span", { class: "count-badge", hidden: count === 0 }, String(count));
}
