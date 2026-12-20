/**
 * The component library. Every button, field, status line, empty state, panel and chat line of the interface is built
 * here, and only here may their classes be written (`npm run check:ui`). A piece that a view needs and this file lacks
 * is added here first.
 */
import type { Badge, Part, ReplyView } from "../bridge/desktop-types";
import { h, type Child } from "./dom";

/** The icons of the interface, drawn on a 24-unit grid in the current color. Fixed markup, never built from data. */
const ICONS = {
  chat: '<path d="M5 4h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-8l-5 4v-4H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z"/>',
  mentions: '<circle cx="12" cy="12" r="4"/><path d="M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-3.9 7.9"/>',
  account: '<circle cx="12" cy="8" r="4"/><path d="M4 21c0-4.4 3.6-7 8-7s8 2.6 8 7"/>',
  send: '<path d="M12 19V5M5.5 11.5 12 5l6.5 6.5"/>',
  reply: '<path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5V20"/>',
  minimize: '<path d="M6 12h12"/>',
  maximize: '<rect x="6" y="6" width="12" height="12" rx="2.5"/>',
  close: '<path d="M7 7l10 10M17 7 7 17"/>',
  spark: '<path fill="currentColor" stroke="none" d="M12 1.5c.7 5.3 2.9 8.3 10.5 10.5-7.6 2.2-9.8 5.2-10.5 10.5C11.3 17.2 9.1 14.2 1.5 12 9.1 9.8 11.3 6.8 12 1.5z"/>',
} as const;

export type IconName = keyof typeof ICONS;

export function icon(name: IconName): HTMLSpanElement {
  const node = h("span", { class: "icon", "aria-hidden": "true" });
  node.innerHTML = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${ICONS[name]}</svg>`;
  return node;
}

type ButtonOptions = {
  label: string;
  /** `primary` carries the tint; use it for one action per screen at most. `plain` is a bar button: tinted text. */
  kind?: "primary" | "quiet" | "plain";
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

export function emptyState({ title, note, symbol }: { title: string; note?: string; symbol?: IconName }): HTMLDivElement {
  return h("div", { class: "empty-state" }, symbol && icon(symbol), h("p", { class: "empty-title" }, title), note && h("p", { class: "empty-note" }, note));
}

/** A rounded grey surface, as iOS groups content. */
export function glassPanel(attributes: Record<string, string>, ...children: Child[]): HTMLElement {
  return h("section", { ...attributes, class: `glass ${attributes.class ?? ""}`.trim() }, ...children);
}

/** One whole screen of the app, under its navigation bar. */
export function screen(attributes: Record<string, string>, ...children: Child[]): HTMLElement {
  return h("section", { ...attributes, class: `screen ${attributes.class ?? ""}`.trim() }, ...children);
}

/** The bar at the top of a screen: a large title, a line under it, and an action at the right. */
export function navBar({ title, subtitle, trailing }: { title: string; subtitle?: HTMLElement; trailing?: HTMLElement }): {
  bar: HTMLElement; title: HTMLElement;
} {
  const heading = h("h1", { class: "nav-title" }, title);
  const titles = h("div", { class: "nav-titles" }, heading, subtitle && h("div", { class: "nav-subtitle" }, subtitle));
  return { bar: h("header", { class: "nav-bar" }, titles, trailing), title: heading };
}

export type Tab = { id: string; label: string; symbol: IconName };

/** The bar of tabs at the bottom of the app. Each tab can carry a red count. */
export function tabBar(tabs: Tab[], onSelect: (id: string) => void): {
  bar: HTMLElement; select: (id: string) => void; setCount: (id: string, count: number) => void;
} {
  const buttons = new Map<string, { button: HTMLButtonElement; count: HTMLSpanElement }>();
  const bar = h("nav", { class: "tab-bar", role: "tablist" });
  for (const tab of tabs) {
    const count = countBadge(0);
    const button = h("button", { class: "tab", type: "button", role: "tab", "aria-selected": "false" }, icon(tab.symbol), tab.label, count);
    button.addEventListener("click", () => onSelect(tab.id));
    buttons.set(tab.id, { button, count });
    bar.append(button);
  }
  return {
    bar,
    select: id => {
      for (const [tab, { button }] of buttons) {
        button.className = tab === id ? "tab tab-active" : "tab";
        button.setAttribute("aria-selected", String(tab === id));
      }
    },
    setCount: (id, count) => {
      const tab = buttons.get(id);
      if (tab) setCount(tab.count, count);
    },
  };
}

/** A grouped inset list: an optional header above, rows on one rounded surface, and a footnote below. */
export function listGroup({ header, footer, rows }: { header?: string; footer?: HTMLElement | string; rows: HTMLElement[] }): HTMLElement {
  return h("section", { class: "list-group" },
    header && h("h2", { class: "list-header" }, header),
    h("div", { class: "list-rows" }, ...rows),
    footer && h("div", { class: "list-footer" }, footer),
  );
}

/** One row of a list: a label with a value at the right, a field, or an action (`onClick`; `destructive` in red). */
export function listRow({ label, value, field, destructive = false, onClick }: {
  label?: string; value?: string; field?: HTMLElement; destructive?: boolean; onClick?: () => void;
}): HTMLElement {
  const children = [label, value !== undefined && h("span", { class: "list-row-value" }, value), field];
  const className = destructive ? "list-row list-row-destructive" : "list-row";
  if (!onClick) return h("div", { class: className }, ...children);
  const row = h("button", { class: className, type: "button" }, ...children);
  row.addEventListener("click", onClick);
  return row;
}

/** The round send button of the message bar. */
export function sendButton(label: string): HTMLButtonElement {
  return h("button", { class: "send-button", type: "submit", "aria-label": label, title: label }, icon("send"));
}

/** The app's icon, for the first screen. */
export function appIcon(): HTMLElement {
  return h("div", { class: "app-icon" }, icon("spark"));
}

/** The login code, large and spaced, so it reads at a glance. */
export function codeDisplay(code: string): HTMLElement {
  return h("output", { class: "code-display", "aria-label": code }, code);
}

/**
 * One line of chat. `highlighted` marks a mention of the person with the accent; `reply` shows above the text the
 * message it answers; `onReply` adds the Reply button that shows when the pointer is over the line. Text never
 * becomes HTML.
 */
export function chatLine({ name, color, badges, parts, action, highlighted, reply, onReply, replyLabel = "" }: {
  name: string; color: string; badges: Badge[]; parts: Part[]; action: boolean; highlighted: boolean;
  reply?: ReplyView | null; onReply?: () => void; replyLabel?: string;
}): HTMLElement {
  const author = h("span", { class: "chat-author" }, ...badges.map(badge => h("img", { class: "badge", src: badge.url, alt: badge.title, title: badge.title })), name);
  if (color) author.style.color = color;
  const text = h("span", { class: action ? "chat-text chat-text-action" : "chat-text" }, ...messageParts(parts));
  const context = reply ? h("div", { class: "chat-line-context" }, icon("reply"), h("span", {}, `@${reply.displayName}: ${reply.text}`)) : undefined;
  let button: HTMLButtonElement | undefined;
  if (onReply) {
    button = h("button", { class: "line-reply", type: "button", "aria-label": replyLabel, title: replyLabel }, icon("reply"));
    button.addEventListener("click", event => {
      event.stopPropagation();
      onReply();
    });
  }
  return h("article", { class: highlighted ? "chat-line chat-line-mention" : "chat-line" }, context, author, text, button);
}

/** The app's own title bar: the name at the left, the three window buttons at the right, draggable everywhere else. */
export function titleBar({ title, labels, onAction }: {
  title: string;
  labels: { minimize: string; maximize: string; close: string };
  onAction: (action: "minimize" | "toggleMaximize" | "close") => void;
}): HTMLElement {
  const control = (action: "minimize" | "toggleMaximize" | "close", symbol: IconName, label: string): HTMLButtonElement => {
    const button = h("button", { class: action === "close" ? "window-button window-close" : "window-button", type: "button", "aria-label": label, title: label }, icon(symbol));
    button.addEventListener("click", () => onAction(action));
    return button;
  };
  return h("header", { class: "title-bar", "data-tauri-drag-region": true },
    h("span", { class: "title-bar-title" }, icon("spark"), title),
    control("minimize", "minimize", labels.minimize),
    control("toggleMaximize", "maximize", labels.maximize),
    control("close", "close", labels.close),
  );
}

/** The pieces of a message. An overlay emote joins the emote before it in one stack, drawn on top of it. */
function messageParts(parts: Part[]): (Node | string)[] {
  const nodes: (Node | string)[] = [];
  for (const part of parts) {
    if (part.kind === "text") nodes.push(part.text);
    else if (part.kind === "mention") nodes.push(h("span", { class: "mention" }, part.text));
    else if (part.kind === "gif") nodes.push(h("img", { class: "chat-gif", src: part.url, alt: part.text, title: part.text, loading: "lazy" }));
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
