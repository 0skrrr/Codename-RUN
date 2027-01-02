import { el } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { segmented } from "../../shared/segmented.ts";
import type { Signal } from "../../shared/signal.ts";
import type { AppConfig } from "../appConfig/types.ts";
import type { Activity, RunKind, RunPlan } from "./types.ts";

interface PlanPicker {
  readonly element: HTMLElement;
  readonly value: RunPlan;
}

const ACTIVITIES: readonly Activity[] = ["run", "ride"];
const KINDS: readonly RunKind[] = ["territory", "tradeRoute"];

export function planPicker(config: Signal<AppConfig>): PlanPicker {
  let plan: RunPlan = { activity: "run", kind: "territory" };
  const activity = segmented(
    "activity",
    t("runs.plan.activity"),
    ACTIVITIES.map((value) => ({ value, label: t(`runs.plan.${value}`) })),
    plan.activity,
    (value) => (plan = { ...plan, activity: value }),
  );
  const kind = segmented(
    "kind",
    t("runs.plan.kind"),
    KINDS.map((value) => ({ value, label: t(`runs.plan.${value}`) })),
    plan.kind,
    (value) => (plan = { ...plan, kind: value }),
  );
  config.subscribe(({ rules }) => {
    activity.hidden = !rules.rides.isOn;
    kind.hidden = !rules.trade.isOn;
  });
  return {
    element: el("div", { class: "plan" }, activity, kind),
    get value() {
      const { rides, trade } = config.value.rules;
      return {
        activity: rides.isOn ? plan.activity : "run",
        kind: trade.isOn ? plan.kind : "territory",
      };
    },
  };
}
