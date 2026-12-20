/**
 * The frame: reads the session and mounts the login, or the three tabs of a logged-in person (Chat, Mentions,
 * Account) over a tab bar, as an iOS app. Every tab stays mounted, so Mentions keeps gathering while Chat is shown.
 */
import "../ui/palette.css";
import "../ui/base.css";
import "./frame.css";
import { desktop, type Session } from "../bridge/desktop";
import { namesMe } from "../bridge/mentions";
import { reply } from "../bridge/reply";
import { show } from "../ui/dom";
import { fadeIn } from "../ui/motion";
import { statusLabel, tabBar, titleBar } from "../ui/ui";
import { refusal, t } from "../i18n/messages";
import { account } from "../account/account";
import { chat } from "../chat/chat";
import { login } from "../login/login";
import { mentions } from "../mentions/mentions";
import type { Context, Feature } from "./modules";

const root = document.getElementById("app") as HTMLElement;
/** What the mounted features started, stopped before the next render replaces them. */
const mounted: (() => void)[] = [];

/** The tabs, in the order of the bar. */
const TABS: { feature: Feature; label: Parameters<typeof t>[0]; symbol: "chat" | "mentions" | "account" }[] = [
  { feature: chat, label: "tabChat", symbol: "chat" },
  { feature: mentions, label: "tabMentions", symbol: "mentions" },
  { feature: account, label: "tabAccount", symbol: "account" },
];

function tabs(context: Context & { session: Session & { state: "loggedIn" } }): HTMLElement[] {
  const screens = new Map(TABS.map(({ feature }) => [feature.id, feature.mount(context)]));
  let current: Feature["id"] = "chat";
  let unread = 0;
  const bar = tabBar(TABS.map(({ feature, label, symbol }) => ({ id: feature.id, label: t(label), symbol })), id => select(id as Feature["id"]));
  const select = (id: Feature["id"]): void => {
    current = id;
    for (const [tab, screen] of screens) show(screen, tab === id);
    bar.select(id);
    if (id === "mentions") bar.setCount("mentions", (unread = 0));
    const shown = screens.get(id);
    if (shown) fadeIn(shown);
  };
  // A mention that arrives while another tab is open counts on the Mentions tab.
  context.onUnmount(desktop.onChat(update => {
    if (update.kind === "line" && current !== "mentions" && namesMe(update.line, context.session.login)) bar.setCount("mentions", ++unread);
  }));
  // Choosing a mention to answer goes back to the chat, where the answer is written.
  context.onUnmount(reply.on(target => {
    if (target) select("chat");
  }));
  select("chat");
  return [...screens.values(), bar.bar];
}

/** The app's own title bar, in place of Windows' (the window has no decorations). */
function windowBar(): HTMLElement {
  return titleBar({
    title: t("appName"),
    labels: { minimize: t("windowMinimize"), maximize: t("windowMaximize"), close: t("windowClose") },
    onAction: action => void desktop.window(action),
  });
}

async function render(): Promise<void> {
  let session: Session;
  try {
    session = await desktop.session();
  } catch (code) {
    root.replaceChildren(windowBar(), statusLabel(refusal(code), "warning"));
    return;
  }
  for (const stop of mounted.splice(0)) stop();
  const context: Context = { session, refresh: () => void render(), onUnmount: stop => mounted.push(stop) };
  root.replaceChildren(windowBar(), ...(session.state === "loggedIn" ? tabs({ ...context, session }) : [login.mount(context)]));
  fadeIn(root);
}

// The app says when the session changes: a login that finished, or a session that ran out.
desktop.onSession(() => void render());
void render();
