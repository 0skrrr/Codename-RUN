import { endHoliday, startHoliday } from "../../shared/api/commands.ts";
import type { Me } from "../../shared/api/types.ts";
import { attempt } from "../../shared/connection.ts";
import { actionButton, el } from "../../shared/dom.ts";
import { field, form } from "../../shared/forms.ts";
import { formatDate, t, tCount } from "../../shared/i18n.ts";
import { section } from "./section.ts";
import type { YouOptions } from "./youScreen.ts";

const USUAL_DAYS = 7;

export function holidaySection({ holiday }: Me, { onChanged }: YouOptions): HTMLElement {
  const { endsAtMs, daysLeftThisYear } = holiday;
  const isAway = endsAtMs !== null && endsAtMs > Date.now();
  return section(
    t("holiday.title"),
    el("p", {}, t("holiday.text")),
    el("p", {}, el("strong", {}, tCount("holiday.daysLeft", daysLeftThisYear))),
    isAway ? el("p", {}, t("holiday.until", { date: formatDate(endsAtMs) })) : null,
    isAway ? endButton(onChanged) : null,
    !isAway && daysLeftThisYear > 0 ? startForm(daysLeftThisYear, onChanged) : null,
  );
}

function startForm(daysLeft: number, onChanged: () => Promise<void>): HTMLElement {
  const attributes = {
    type: "number",
    min: "1",
    max: String(daysLeft),
    value: String(Math.min(USUAL_DAYS, daysLeft)),
    required: true,
  };
  return form({
    fields: [field({ name: "days", label: t("holiday.days"), attributes })],
    submitText: t("holiday.start"),
    onSubmit: async ({ days }) => {
      await startHoliday(Number(days));
      await onChanged();
    },
  });
}

function endButton(onChanged: () => Promise<void>): HTMLElement {
  const message = el("p", { class: "problem", role: "alert" });
  const button = actionButton(t("holiday.end"), () => {
    void attempt(button, message, endHoliday).then(async (isDone) => {
      if (isDone) await onChanged();
    });
  });
  return el("div", { class: "stack" }, button, message);
}
