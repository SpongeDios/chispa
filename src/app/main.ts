/** The frame: reads the session and mounts the login, or the chat with its mentions. */
import "../ui/palette.css";
import "../ui/base.css";
import "./frame.css";
import { desktop, type Session } from "../bridge/desktop";
import { h } from "../ui/dom";
import { actionButton, statusLabel } from "../ui/ui";
import { fadeIn } from "../ui/motion";
import { isMessage, t } from "../i18n/messages";
import { chat } from "../chat/chat";
import { login } from "../login/login";
import { mentions } from "../mentions/mentions";
import type { Context } from "./modules";

const root = document.getElementById("app") as HTMLElement;

function header(session: Session & { state: "loggedIn" }, refresh: () => void): HTMLElement {
  const logOut = actionButton({ label: t("logOut"), onClick: () => void desktop.logOut().then(refresh) });
  return h("header", { class: "frame-header" }, statusLabel(t("loggedInAs", { login: session.login }), "live"), logOut);
}

async function render(): Promise<void> {
  let session: Session;
  try {
    session = await desktop.session();
  } catch (code) {
    root.replaceChildren(statusLabel(isMessage(code) ? t(code) : t("workerUnavailable"), "warning"));
    return;
  }
  const context: Context = { session, refresh: () => void render() };
  const pieces = session.state === "loggedIn"
    ? [header(session, context.refresh), mentions.mount(context), chat.mount(context)]
    : [login.mount(context)];
  root.replaceChildren(...pieces);
  fadeIn(root);
}

void render();
