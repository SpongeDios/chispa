/** The lines that name the person, gathered from the chat as they arrive. Tapping one answers it in the chat. */
import type { Feature } from "../app/modules";
import { desktop } from "../bridge/desktop";
import { namesMe } from "../bridge/mentions";
import { reply } from "../bridge/reply";
import { h } from "../ui/dom";
import { enter } from "../ui/motion";
import { chatLine, countBadge, emptyState, glassPanel, setCount } from "../ui/ui";
import { t } from "../i18n/messages";
import "./mentions.css";

/** Mentions kept; the oldest leave first. */
const KEPT = 50;

export const mentions: Feature = {
  id: "mentions",
  mount: ({ session, onUnmount }) => {
    const me = session.state === "loggedIn" ? session.login : "";
    const list = h("div", { class: "mentions-list" }, emptyState({ title: t("mentionsEmpty"), note: t("mentionsHint") }));
    const count = countBadge(0);
    let found = 0;
    onUnmount(desktop.onChat(update => {
      if (update.kind !== "line" || !namesMe(update.line, me)) return;
      const { line } = update;
      list.querySelector(":scope > .empty-state")?.remove();
      const piece = chatLine({ name: line.displayName, color: line.color, badges: line.badges, parts: line.parts, action: line.action, highlighted: false });
      const answer = (): void => reply.set({ id: line.id, name: line.displayName });
      piece.tabIndex = 0;
      piece.setAttribute("role", "button");
      piece.title = t("mentionsHint");
      piece.addEventListener("click", answer);
      piece.addEventListener("keydown", event => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          answer();
        }
      });
      list.prepend(piece);
      while (list.childElementCount > KEPT) list.lastElementChild?.remove();
      setCount(count, ++found);
      enter(piece);
    }));
    return glassPanel({ class: "mentions" }, h("header", { class: "mentions-header" }, h("h2", {}, t("mentionsTitle")), count), list);
  },
};
