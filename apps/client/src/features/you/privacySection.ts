import { setPrivateZone } from "../../shared/api/commands.ts";
import type { Me } from "../../shared/api/types.ts";
import { attempt } from "../../shared/connection.ts";
import { actionButton, el } from "../../shared/dom.ts";
import { formatNumber, t } from "../../shared/i18n.ts";
import { section } from "./section.ts";
import type { YouOptions } from "./youScreen.ts";

export function privacySection(me: Me, { onPickZone, onChanged }: YouOptions): HTMLElement {
  const message = el("p", { class: "problem", role: "alert" });
  const remove = actionButton(t("zone.remove"), () => {
    const removal = attempt(remove, message, () => setPrivateZone(null));
    void removal.then(async (isDone) => {
      if (isDone) await onChanged();
    });
  });
  const { privateZone } = me;
  const state = privateZone
    ? t("zone.on", { meters: formatNumber(privateZone.radiusMeters) })
    : t("zone.off");
  return section(
    t("zone.title"),
    el("p", {}, t("zone.text")),
    el("p", {}, el("strong", {}, state)),
    actionButton(t(privateZone ? "zone.change" : "zone.pick"), onPickZone),
    privateZone ? remove : null,
    message,
  );
}
