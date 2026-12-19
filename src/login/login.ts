/**
 * The only screen of a person who has not logged in: Chispa works only with a Twitch login. Twitch's device flow:
 * the app asks for a code, the person enters it at twitch.tv/activate, and the app hears when the session arrives.
 */
import type { Feature } from "../app/modules";
import { desktop, type LoginCode } from "../bridge/desktop";
import { h, show } from "../ui/dom";
import { fadeIn } from "../ui/motion";
import { actionButton, codeDisplay, glassPanel, setStatus, statusLabel } from "../ui/ui";
import { refusal, t } from "../i18n/messages";
import "./login.css";

export const login: Feature = {
  id: "login",
  mount: ({ onUnmount }) => {
    const body = h("div", { class: "login-body" });
    const panel = glassPanel({ class: "login" }, h("div", { class: "login-spark", "aria-hidden": "true" }), body);

    const swap = (...children: HTMLElement[]): void => {
      body.replaceChildren(...children);
      fadeIn(body);
    };

    const ask = async (button: HTMLButtonElement, status: HTMLSpanElement): Promise<void> => {
      button.disabled = true;
      try {
        waiting(await desktop.logIn());
      } catch (code) {
        button.disabled = false;
        setStatus(status, refusal(code), "warning");
        show(status, true);
      }
    };

    /** The first screen; `problem` says why the last try ended. */
    const start = (problem?: string): void => {
      const status = statusLabel(problem ?? "", "warning");
      show(status, Boolean(problem));
      const button = actionButton({ label: t(problem ? "tryAgain" : "logIn"), kind: "primary", onClick: () => void ask(button, status) });
      swap(h("h1", { class: "login-title" }, t("loginTitle")), h("p", { class: "login-note" }, t("loginNote")), button, status);
    };

    const waiting = (code: LoginCode): void => {
      const status = statusLabel(t("loginWaiting"));
      const reopen = actionButton({
        label: t("reopenLoginPage"),
        onClick: () => void desktop.reopenLoginPage().catch(problem => setStatus(status, refusal(problem), "warning")),
      });
      const cancel = actionButton({ label: t("cancel"), onClick: () => void desktop.cancelLogIn().finally(() => start()) });
      swap(
        h("h1", { class: "login-title" }, t("loginCodeTitle")),
        codeDisplay(code.userCode),
        h("p", { class: "login-note" }, t(code.opened ? "loginCodeOpened" : "loginCodeNotOpened")),
        status,
        h("div", { class: "login-actions" }, reopen, cancel),
      );
    };

    // A finished login arrives as a new session, which the frame hears. One that ended without it says why here.
    onUnmount(desktop.onLoginEnded(code => start(refusal(code))));

    if (desktop.previewStartsOnCode) void desktop.logIn().then(waiting);
    else start();
    return panel;
  },
};
