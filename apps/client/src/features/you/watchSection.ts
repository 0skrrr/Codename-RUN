import { fetchWatches, linkWatch, unlinkWatch } from "../../shared/api/commands.ts";
import type { Watch } from "../../shared/api/types.ts";
import { attempt } from "../../shared/connection.ts";
import { confirmButton, el } from "../../shared/dom.ts";
import { field, form } from "../../shared/forms.ts";
import { formatDateTime, t } from "../../shared/i18n.ts";
import { problemText } from "../../shared/problems.ts";
import { section } from "./section.ts";

export function watchSection(): HTMLElement {
  const list = el("ul", { class: "list" });
  const message = el("p", { class: "problem", role: "alert" });
  const show = async () => {
    try {
      const { watches } = await fetchWatches();
      list.replaceChildren(...watches.map((watch) => watchItem(watch, message, show)));
    } catch (error) {
      message.textContent = problemText(error);
    }
  };
  const attributes = { required: true, autocomplete: "off", autocapitalize: "characters" };
  const element = section(
    t("watch.title"),
    el("p", {}, t("watch.text")),
    list,
    message,
    form({
      fields: [field({ name: "code", label: t("watch.code"), attributes })],
      submitText: t("watch.link"),
      onSubmit: async ({ code = "" }) => {
        await linkWatch(code.trim());
        await show();
      },
    }),
  );
  element.addEventListener("toggle", () => void show(), { once: true });
  return element;
}

function watchItem(watch: Watch, message: HTMLElement, onChanged: () => Promise<void>): HTMLElement {
  const remove = confirmButton(t("watch.unlink"), t("watch.confirmUnlink"), () => {
    const removal = attempt(remove, message, () => unlinkWatch(watch.watchId));
    void removal.then(async (isDone) => {
      if (isDone) await onChanged();
    });
  });
  const used = t("watch.lastUsed", { time: formatDateTime(watch.lastUsedAtMs) });
  return el("li", { class: "list-row" }, el("span", {}, used), remove);
}
