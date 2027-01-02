import { isWebsite } from "../../shared/api/backend.ts";
import type { Me } from "../../shared/api/types.ts";
import { actionButton, el } from "../../shared/dom.ts";
import { factList } from "../../shared/facts.ts";
import { formatNumber, t } from "../../shared/i18n.ts";
import { playerName } from "../../shared/playerName.ts";
import type { AppConfig } from "../appConfig/types.ts";
import { mountUpdateSettings } from "../updates/updateView.ts";
import { accountSections, deletionSection } from "./accountSections.ts";
import { appSections } from "./appSections.ts";
import { holidaySection } from "./holidaySection.ts";
import { privacySection } from "./privacySection.ts";
import { section } from "./section.ts";
import { watchSection } from "./watchSection.ts";

export interface YouOptions {
  readonly me: Me | null;
  readonly config: AppConfig;
  readonly isPhone: boolean;
  readonly onChanged: () => Promise<void>;
  readonly onSignIn: () => void;
  readonly onPickZone: () => void;
}

export function youScreen(options: YouOptions): HTMLElement {
  const { me, config, isPhone } = options;
  return el(
    "div",
    { class: "page" },
    ...(me ? profile(me) : [signedOut(options)]),
    ...(me ? accountSections(me, options) : []),
    me ? privacySection(me, options) : null,
    me && config.rules.holidays.isOn ? holidaySection(me, options) : null,
    me && config.app.switches.watchEnabled ? watchSection() : null,
    ...appSections(config, isPhone),
    isWebsite ? null : updateSection(),
    me ? deletionSection(me, options) : null,
    el("p", { class: "muted" }, t("you.mapCredit")),
  );
}

function updateSection(): HTMLElement {
  const content = el("div", { class: "stack" });
  mountUpdateSettings(content);
  return section(t("you.version"), content);
}

function profile(me: Me): HTMLElement[] {
  const badge = el("span", { class: "badge", "aria-hidden": "true" }, me.rank ? `${me.rank}` : "–");
  const rank = me.rank ? t("you.rank", { rank: formatNumber(me.rank) }) : t("you.noRank");
  const heading = el("div", {}, el("h1", {}, playerName(me)), el("p", { class: "muted" }, rank));
  return [
    el("header", { class: "profile" }, badge, heading),
    me.isLimited ? el("p", { class: "notice warning" }, t("you.limited")) : el("span", {}),
    factList(
      [
        [t("you.hexes"), formatNumber(me.hexes)],
        [t("you.points"), formatNumber(me.strategicPoints)],
        [t("you.goods"), formatNumber(me.goods)],
        [t("you.score"), formatNumber(me.score)],
      ],
      "numbers",
    ),
  ];
}

function signedOut({ onSignIn }: YouOptions): HTMLElement {
  return el(
    "div",
    { class: "stack" },
    el("h1", {}, t("navigation.you")),
    el("p", {}, t("you.signedOut")),
    actionButton(t("you.start"), onSignIn, { class: "primary" }),
  );
}
