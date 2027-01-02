import { fetchHex, placeBase, reportPlayer, type ReportReason } from "../../../shared/api/commands.ts";
import type { HexDetail } from "../../../shared/api/types.ts";
import { attempt } from "../../../shared/connection.ts";
import { actionButton, confirmButton, el } from "../../../shared/dom.ts";
import { type Fact, factList } from "../../../shared/facts.ts";
import { formatDate, formatNumber, t } from "../../../shared/i18n.ts";
import { playerName } from "../../../shared/playerName.ts";
import { problemText } from "../../../shared/problems.ts";
import type { AppConfig } from "../../appConfig/types.ts";

const PERCENT_PER_STRENGTH = 100;
const STRENGTH_ROUNDING = 10;
const REPORT_REASONS: readonly ReportReason[] = ["cheating", "offensiveName"];

export async function hexCard(
  hex: string,
  rules: AppConfig["rules"],
  onChanged: () => void,
): Promise<HTMLElement[]> {
  try {
    const detail = await fetchHex(hex);
    return [
      title(detail),
      strengthPips(detail.strengthPercent, rules.hexes.maxStrength),
      factList(hexFacts(detail), "facts"),
      ...actions(detail, rules, onChanged),
    ];
  } catch (error) {
    return [el("h2", {}, t("hex.title")), el("p", { class: "problem" }, problemText(error))];
  }
}

export function hexFacts({ owner, fadesAtMs, myProgressPercent }: HexDetail): Fact[] {
  const facts: Fact[] = [];
  if (owner?.isMe && fadesAtMs) facts.push([t("hex.fades"), formatDate(fadesAtMs)]);
  if (!owner?.isMe && myProgressPercent > 0) {
    facts.push([t("hex.progress"), t("common.percent", { percent: String(myProgressPercent) })]);
  }
  return facts;
}

function title({ owner, isBase }: HexDetail): HTMLElement {
  const kind = t(isBase ? "hex.base" : "hex.title");
  if (!owner) return heading(t("hex.free"), t("hex.freeHint"));
  return heading(owner.isMe ? t("hex.yours") : playerName(owner), kind);
}

function heading(text: string, subtitle: string): HTMLElement {
  return el("div", {}, el("h2", {}, text), el("p", { class: "muted" }, subtitle));
}

function strengthPips(percent: number, maxStrength: number): HTMLElement {
  const strength = formatNumber(Math.round(percent / STRENGTH_ROUNDING) / STRENGTH_ROUNDING);
  const label = t("hex.strength", { strength, max: String(maxStrength) });
  const pips = Array.from({ length: maxStrength }, (_, index) => {
    const fill = Math.min(Math.max(percent - index * PERCENT_PER_STRENGTH, 0), PERCENT_PER_STRENGTH);
    const pip = el("span", { class: "pip" });
    pip.style.setProperty("--fill", `${fill}%`);
    return pip;
  });
  return el("div", { class: "pips", role: "img", "aria-label": label }, ...pips, el("span", {}, label));
}

function actions(
  { owner, hex, isBase }: HexDetail,
  rules: AppConfig["rules"],
  onChanged: () => void,
): HTMLElement[] {
  const message = el("p", { class: "problem", role: "alert" });
  if (owner?.isMe && rules.bases.isOn && !isBase) {
    const button = confirmButton(
      t("base.place"),
      t("base.confirm"),
      () => void attempt(button, message, () => placeBase(hex)).then((isDone) => isDone && onChanged()),
    );
    return [button, message];
  }
  return owner && !owner.isMe ? [reportActions(owner.playerId)] : [];
}

function reportActions(playerId: string): HTMLElement {
  const message = el("p", { role: "status" });
  const buttons = REPORT_REASONS.map((reason) => {
    const button = actionButton(t(`report.${reason}`), () => {
      const report = attempt(button, message, () => reportPlayer(playerId, reason));
      void report.then((isDone) => {
        if (isDone) message.textContent = t("report.sent");
      });
    });
    return button;
  });
  const choices = el("div", { class: "row" }, ...buttons);
  return el("details", {}, el("summary", {}, t("report.title")), choices, message);
}
