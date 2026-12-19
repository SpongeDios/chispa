/** The chat of one channel: the lines as they arrive, and the box to write. */
import type { Feature } from "../app/modules";
import { desktop } from "../bridge/desktop";
import { mentions } from "../bridge/mentions";
import { h } from "../ui/dom";
import { enter } from "../ui/motion";
import { actionButton, chatLine, emptyState, glassPanel, textField } from "../ui/ui";
import { t } from "../i18n/messages";
import "./chat.css";

export const chat: Feature = {
  id: "chat",
  mount: ({ session }) => {
    const me = session.state === "loggedIn" ? session.login : "";
    const lines = h("div", { class: "chat-lines", role: "log", "aria-live": "polite" });
    const messages = desktop.sampleMessages();
    if (messages.length === 0) lines.append(emptyState({ title: t("chatEmptyTitle"), note: t("chatEmptyNote") }));
    for (const message of messages) {
      const line = chatLine({ name: message.displayName, color: message.color, text: message.text, highlighted: mentions(message.text, me) });
      lines.append(line);
      enter(line);
    }
    const field = textField({ placeholder: t("writePlaceholder"), label: t("writePlaceholder") });
    const send = actionButton({ label: t("send"), kind: "primary", disabled: true });
    const form = h("form", { class: "chat-write" }, field, send);
    // Sending arrives in stage 2; until then Enter must not reload the page.
    form.addEventListener("submit", event => event.preventDefault());
    return glassPanel({ class: "chat" }, lines, form);
  },
};
