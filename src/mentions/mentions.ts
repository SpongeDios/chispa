/** The messages that name the person, gathered so they can answer each one. */
import type { Feature } from "../app/modules";
import { desktop } from "../bridge/desktop";
import { mentionsOf } from "../bridge/mentions";
import { h } from "../ui/dom";
import { chatLine, countBadge, emptyState, glassPanel } from "../ui/ui";
import { t } from "../i18n/messages";
import "./mentions.css";

export const mentions: Feature = {
  id: "mentions",
  mount: ({ session }) => {
    const me = session.state === "loggedIn" ? session.login : "";
    const found = mentionsOf(desktop.sampleMessages(), me);
    const list = h("div", { class: "mentions-list" });
    if (found.length === 0) list.append(emptyState({ title: t("mentionsEmpty") }));
    for (const message of found) list.append(chatLine({ name: message.displayName, color: message.color, text: message.text, highlighted: false }));
    return glassPanel({ class: "mentions" }, h("header", { class: "mentions-header" }, h("h2", {}, t("mentionsTitle")), countBadge(found.length)), list);
  },
};
