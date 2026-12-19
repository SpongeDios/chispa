/** The frame: reads the session and mounts the login, or the chat with its mentions. */
import "../ui/palette.css";
import "../ui/base.css";
import "./frame.css";
import { desktop, type Session } from "../bridge/desktop";
import { h } from "../ui/dom";
import { actionButton, statusLabel } from "../ui/ui";
import { fadeIn } from "../ui/motion";
import { refusal, t } from "../i18n/messages";
import { chat } from "../chat/chat";
import { login } from "../login/login";
import { mentions } from "../mentions/mentions";
import type { Context } from "./modules";

const root = document.getElementById("app") as HTMLElement;
/** What the mounted features started, stopped before the next render replaces them. */
const mounted: (() => void)[] = [];

function header(session: Session & { state: "loggedIn" }, refresh: () => void): HTMLElement {
  const logOut = actionButton({ label: t("logOut"), onClick: () => void desktop.logOut().finally(refresh) });
  return h("header", { class: "frame-header" }, statusLabel(t("loggedInAs", { login: session.login }), "live"), logOut);
}

async function render(): Promise<void> {
  let session: Session;
  try {
    session = await desktop.session();
  } catch (code) {
    root.replaceChildren(statusLabel(refusal(code), "warning"));
    return;
  }
  for (const stop of mounted.splice(0)) stop();
  const context: Context = { session, refresh: () => void render(), onUnmount: stop => mounted.push(stop) };
  const pieces = session.state === "loggedIn"
    ? [header(session, context.refresh), mentions.mount(context), chat.mount(context)]
    : [login.mount(context)];
  root.replaceChildren(...pieces);
  fadeIn(root);
}

// The app says when the session changes: a login that finished, or a session that ran out.
desktop.onSession(() => void render());
void render();
