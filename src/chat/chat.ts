/**
 * The chat of one channel: which channel, the lines as they arrive, and the box to write (stage 2). The last channel
 * is remembered and joined again at start.
 */
import type { Feature } from "../app/modules";
import { desktop, type ChatStatus, type ChatUpdate } from "../bridge/desktop";
import { namesMe } from "../bridge/mentions";
import { h, setText, show } from "../ui/dom";
import { enter, fadeIn } from "../ui/motion";
import { actionButton, chatLine, emptyState, glassPanel, setStatus, statusLabel, textField, type Tone } from "../ui/ui";
import { refusal, t, type Message } from "../i18n/messages";
import "./chat.css";

const REMEMBERED = "chispa.channel";
/** Lines kept on screen; older ones leave so a busy chat stays light. */
const KEPT = 400;
/** How close to the bottom still counts as reading the newest line, in pixels. */
const NEAR_BOTTOM = 48;

const STATUS: Record<ChatStatus, [Message, Tone]> = {
  connecting: ["statusConnecting", "neutral"],
  live: ["statusLive", "live"],
  reconnecting: ["statusReconnecting", "warning"],
  failed: ["workerUnavailable", "warning"],
};

function remembered(): string {
  try {
    return localStorage.getItem(REMEMBERED) ?? "";
  } catch {
    return "";
  }
}

function remember(channel: string | null): void {
  try {
    if (channel) localStorage.setItem(REMEMBERED, channel);
    else localStorage.removeItem(REMEMBERED);
  } catch {
    // A window without storage just asks for the channel each time.
  }
}

export const chat: Feature = {
  id: "chat",
  mount: ({ session, onUnmount }) => {
    const me = session.state === "loggedIn" ? session.login : "";
    const panel = glassPanel({ class: "chat" });
    /** The lines of the channel being read; null while choosing one. */
    let lines: HTMLElement | null = null;
    let status: HTMLSpanElement | null = null;

    const hear = (update: ChatUpdate): void => {
      if (update.kind === "status") {
        if (!status) return;
        const [words, tone] = STATUS[update.status];
        setStatus(status, update.code ? refusal(update.code) : t(words), tone);
        return;
      }
      if (!lines) return;
      const atBottom = lines.scrollHeight - lines.scrollTop - lines.clientHeight < NEAR_BOTTOM;
      lines.querySelector(":scope > .empty-state")?.remove();
      const { line } = update;
      const piece = chatLine({ name: line.displayName, color: line.color, badges: line.badges, parts: line.parts, action: line.action, highlighted: namesMe(line, me) });
      lines.append(piece);
      while (lines.childElementCount > KEPT) lines.firstElementChild?.remove();
      if (atBottom) {
        lines.scrollTop = lines.scrollHeight;
        enter(piece);
      }
    };
    onUnmount(desktop.onChat(hear));

    /** Asks for a channel; `problem` says why the last one failed, and `name` was the one typed. */
    const choose = (problem?: string, name = ""): void => {
      lines = null;
      status = null;
      const field = textField({ placeholder: t("channelPlaceholder"), label: t("channelPrompt") });
      field.value = name;
      const join = actionButton({ label: t("join"), kind: "primary", type: "submit" });
      const note = statusLabel(problem ?? "", "warning");
      show(note, Boolean(problem));
      const form = h("form", { class: "chat-choose" },
        h("h2", { class: "chat-choose-title" }, t("channelPrompt")),
        h("p", { class: "chat-choose-note" }, t("channelNote")),
        h("div", { class: "chat-choose-row" }, field, join),
        note,
      );
      form.addEventListener("submit", event => {
        event.preventDefault();
        const name = field.value.trim().replace(/^[@#]/, "");
        if (name) void open(name);
      });
      panel.replaceChildren(form);
      fadeIn(panel);
      field.focus();
    };

    /**
     * Shows the channel at once and joins it. The screen is built before the app answers, so no status or line that
     * arrives with the answer is lost. A refusal goes back to choosing, with the name and the reason.
     */
    const open = async (name: string): Promise<void> => {
      const title = reading(name);
      try {
        const channel = await desktop.join(name);
        remember(channel.login);
        setText(title, channel.displayName);
      } catch (code) {
        remember(null);
        choose(refusal(code), name);
      }
    };

    const reading = (name: string): HTMLElement => {
      status = statusLabel(t("statusConnecting"));
      lines = h("div", { class: "chat-lines", role: "log", "aria-live": "polite" }, emptyState({ title: t("chatEmptyTitle"), note: t("chatEmptyNote") }));
      const change = actionButton({
        label: t("changeChannel"),
        onClick: () => {
          remember(null);
          void desktop.leave().finally(() => choose());
        },
      });
      const field = textField({ placeholder: t("writePlaceholder"), label: t("writePlaceholder"), disabled: true });
      const send = actionButton({ label: t("send"), kind: "primary", type: "submit", disabled: true });
      const form = h("form", { class: "chat-write" }, field, send);
      // Sending arrives in stage 2; until then Enter must not reload the page.
      form.addEventListener("submit", event => event.preventDefault());
      const title = h("h2", { class: "chat-channel" }, name);
      panel.replaceChildren(h("header", { class: "chat-header" }, title, status, change), lines, form);
      fadeIn(panel);
      return title;
    };

    const last = remembered();
    if (last) void open(last);
    else choose();
    return panel;
  },
};
