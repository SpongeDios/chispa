/**
 * The chat of one channel: which channel, the lines as they arrive, and the box to write and answer. The last
 * channel is remembered and joined again at start.
 */
import type { Feature } from "../app/modules";
import { desktop, type ChatStatus, type ChatUpdate } from "../bridge/desktop";
import { namesMe } from "../bridge/mentions";
import { reply, type ReplyTarget } from "../bridge/reply";
import { completer, remember as rememberName } from "./complete";
import { h, setText, show } from "../ui/dom";
import { enter, fadeIn } from "../ui/motion";
import { actionButton, chatLine, emptyState, listGroup, listRow, navBar, screen, sendButton, setStatus, statusLabel, textField, type Tone } from "../ui/ui";
import { refusal, t, type Message } from "../i18n/messages";
import "./chat.css";

const REMEMBERED = "chispa.channel";
/** Lines kept on screen; older ones leave so a busy chat stays light. */
const KEPT = 400;
/** How close to the bottom still counts as reading the newest line, in pixels. */
const NEAR_BOTTOM = 48;
/** The most characters Twitch takes in one message (`twitch::MESSAGE_LIMIT`). */
const MESSAGE_LIMIT = 500;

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
    const panel = screen({ class: "chat" });
    /** The lines of the channel being read; null while choosing one. */
    let lines: HTMLElement | null = null;
    let status: HTMLSpanElement | null = null;
    /** What Tab completes: the people who wrote lately, and the emotes of the chat. */
    const names: string[] = [];
    let channelEmotes: string[] = [];
    const seenEmotes = new Set<string>();
    const complete = completer(() => ({ names, emotes: [...channelEmotes, ...seenEmotes] }));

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
      rememberName(names, line.displayName);
      for (const part of line.parts) if (part.kind === "emote" && seenEmotes.size < 2000) seenEmotes.add(part.text);
      const piece = chatLine({
        name: line.displayName, color: line.color, badges: line.badges, parts: line.parts, action: line.action,
        highlighted: namesMe(line, me), reply: line.reply, replyLabel: t("answer"),
        onReply: () => reply.set({ id: line.id, name: line.displayName }),
      });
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
      names.length = 0;
      channelEmotes = [];
      seenEmotes.clear();
      // An answer belongs to the chat it was chosen in.
      reply.set(null);
      const field = textField({ placeholder: t("channelPlaceholder"), label: t("channelPrompt") });
      field.value = name;
      const join = actionButton({ label: t("join"), kind: "primary", type: "submit" });
      const note = statusLabel(problem ?? "", "warning");
      show(note, Boolean(problem));
      const form = h("form", { class: "chat-choose" },
        listGroup({ header: t("channelPrompt"), rows: [listRow({ field })], footer: t("channelNote") }),
        h("div", { class: "chat-choose-actions" }, join, note),
      );
      form.addEventListener("submit", event => {
        event.preventDefault();
        const name = field.value.trim().replace(/^[@#]/, "");
        if (name) void open(name);
      });
      panel.replaceChildren(navBar({ title: t("tabChat") }).bar, form);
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
        channelEmotes = channel.emotes;
      } catch (code) {
        remember(null);
        choose(refusal(code), name);
      }
    };

    const reading = (name: string): HTMLElement => {
      status = statusLabel(t("statusConnecting"));
      lines = h("div", { class: "chat-lines", role: "log", "aria-live": "polite" }, emptyState({ title: t("chatEmptyTitle"), note: t("chatEmptyNote"), symbol: "chat" }));
      const change = actionButton({
        label: t("changeChannel"),
        kind: "plain",
        onClick: () => {
          remember(null);
          void desktop.leave().finally(() => choose());
        },
      });
      const nav = navBar({ title: name, subtitle: status, trailing: change });
      panel.replaceChildren(nav.bar, lines, composer());
      fadeIn(panel);
      return nav.title;
    };

    /**
     * The box to write. Enter sends; while a reply is chosen (a tapped mention) the message answers it, and Escape or
     * the ✕ drops the reply. A refusal stays under the box until the next try.
     */
    const composer = (): HTMLElement => {
      const field = textField({ placeholder: t("writePlaceholder"), label: t("writePlaceholder"), maxLength: MESSAGE_LIMIT });
      const send = sendButton(t("send"));
      send.disabled = true;
      const replying = statusLabel("");
      const dropReply = actionButton({ label: "✕", kind: "plain", onClick: () => reply.set(null) });
      dropReply.setAttribute("aria-label", t("cancel"));
      const replyBar = h("div", { class: "chat-reply" }, replying, dropReply);
      const problem = statusLabel("", "warning");
      show(problem, false);

      const showReply = (target: ReplyTarget | null): void => {
        show(replyBar, target !== null);
        if (target) {
          setStatus(replying, t("replyingTo", { name: target.name }), "neutral");
          field.focus();
        }
      };
      showReply(reply.get());
      stopHearingReply();
      stopHearingReply = reply.on(showReply);

      field.addEventListener("keydown", event => {
        if (event.key === "Escape") reply.set(null);
        if (event.key !== "Tab" || event.ctrlKey || event.altKey) return;
        const done = complete.next(field.value, field.selectionStart ?? field.value.length, event.shiftKey);
        // In an empty box Tab moves on, as usual; with text it stays in the box even when nothing matches.
        if (!done && field.value.trim() === "") return;
        event.preventDefault();
        if (!done) return;
        field.value = done.value;
        field.setSelectionRange(done.caret, done.caret);
        ready();
      });
      // As in Messages, the send button lights up only when there is something to send.
      const ready = (): void => {
        send.disabled = sending || field.value.trim() === "";
      };
      let sending = false;
      field.addEventListener("input", () => {
        show(problem, false);
        ready();
      });
      const form = h("form", { class: "chat-write" }, replyBar, h("div", { class: "chat-write-row" }, field, send), problem);
      form.addEventListener("submit", event => {
        event.preventDefault();
        const text = field.value.trim();
        if (!text || sending) return;
        sending = true;
        ready();
        show(problem, false);
        desktop.send(text, reply.get()?.id)
          .then(() => {
            field.value = "";
            reply.set(null);
          })
          .catch(code => {
            setStatus(problem, refusal(code), "warning");
            show(problem, true);
          })
          .finally(() => {
            sending = false;
            ready();
            field.focus();
          });
      });
      return form;
    };
    let stopHearingReply = (): void => {};
    onUnmount(() => stopHearingReply());

    const last = remembered();
    if (last) void open(last);
    else choose();
    return panel;
  },
};
