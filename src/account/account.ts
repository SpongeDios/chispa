/** The Account tab: who is logged in, the version of the app, and the way to log out. */
import type { Feature } from "../app/modules";
import { desktop } from "../bridge/desktop";
import { h, setText } from "../ui/dom";
import { listGroup, listRow, navBar, screen } from "../ui/ui";
import { t } from "../i18n/messages";
import "./account.css";

export const account: Feature = {
  id: "account",
  mount: ({ session, refresh }) => {
    const login = session.state === "loggedIn" ? session.login : "";
    const version = h("span", {}, "");
    void desktop.appInfo().then(info => setText(version, t("accountVersion", { version: info.version })));
    const logOut = listRow({ label: t("logOut"), destructive: true, onClick: () => void desktop.logOut().finally(refresh) });
    return screen({ class: "account" },
      navBar({ title: t("tabAccount") }).bar,
      h("div", { class: "account-body" },
        listGroup({ header: "Twitch", rows: [listRow({ label: t("accountUser"), value: `@${login}` })], footer: t("accountNote") }),
        listGroup({ rows: [logOut], footer: version }),
      ),
    );
  },
};
