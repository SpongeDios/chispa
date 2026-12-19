/** The only screen of a person who has not logged in: Chispa works only with a Twitch login. */
import type { Feature } from "../app/modules";
import { h } from "../ui/dom";
import { actionButton, glassPanel, statusLabel } from "../ui/ui";
import { t } from "../i18n/messages";
import "./login.css";

export const login: Feature = {
  id: "login",
  mount: () =>
    glassPanel(
      { class: "login" },
      h("div", { class: "login-spark", "aria-hidden": "true" }),
      h("h1", { class: "login-title" }, t("loginTitle")),
      h("p", { class: "login-note" }, t("loginNote")),
      actionButton({ label: t("logIn"), kind: "primary", disabled: true }),
      statusLabel(t("logInSoon")),
    ),
};
