import { isWebsite } from "../../shared/api/backend.ts";
import { isOnline, isUpdateRequired } from "../../shared/connection.ts";
import { actionButton, el } from "../../shared/dom.ts";
import { localized, t } from "../../shared/i18n.ts";
import type { Signal } from "../../shared/signal.ts";
import { mountUpdateBanner, mountUpdateSettings } from "../updates/updateView.ts";
import { announcementText } from "./announcement.ts";
import type { AppConfig } from "./types.ts";

const ANNOUNCEMENT_CHECK_MS = 30_000;

export function mountNotices(
  container: HTMLElement,
  config: Signal<AppConfig>,
  isRunActive: () => boolean,
): void {
  const offline = el("p", { class: "pill", role: "status" });
  const announcement = el("div", { class: "notice-slot" });
  const update = el("div", { class: "notice update-notice" });
  container.append(offline, announcement, update);

  isOnline.subscribe((isLive) => {
    offline.textContent = isLive ? "" : t("connection.offline");
  });
  mountAnnouncement(announcement, config);
  if (isWebsite) return;
  mountUpdateBanner(update, { onUpdateRequired: () => isUpdateRequired.set(true), isRunActive });
}

export function mountCovers(config: Signal<AppConfig>, isRunActive: () => boolean): void {
  const maintenance = cover("maintenance");
  config.subscribe(({ app }) => {
    const text = localized(app.maintenance.text) || t("maintenance.text");
    maintenance.show(app.maintenance.isOn && !isRunActive(), [
      el("h1", {}, t("maintenance.title")),
      el("p", {}, text),
    ]);
  });
  if (isWebsite) return;
  const required = cover("update-required");
  isUpdateRequired.subscribe((isNeeded) => {
    if (!isNeeded) return;
    const settings = el("div", { class: "stack" });
    const content = [el("h1", {}, t("updateRequired.title")), el("p", {}, t("updateRequired.text"))];
    mountUpdateSettings(settings);
    const later = actionButton(t("updateRequired.later"), () => required.show(false, []), {
      class: "quiet",
    });
    required.show(true, [...content, settings, later]);
  });
}

function mountAnnouncement(slot: HTMLElement, config: Signal<AppConfig>): void {
  let dismissed = "";
  const show = () => {
    const { announcement } = config.value.app;
    const text = announcementText(announcement, Date.now(), localized);
    if (!text || text === dismissed) return slot.replaceChildren();
    if (slot.dataset.text === text && slot.hasChildNodes()) return;
    slot.dataset.text = text;
    const close = actionButton(t("common.close"), () => {
      dismissed = text;
      slot.replaceChildren();
    });
    const level = announcement.level === "warning" ? "notice warning" : "notice";
    slot.replaceChildren(el("div", { class: level, role: "status" }, el("p", {}, text), close));
  };
  config.subscribe(show);
  setInterval(show, ANNOUNCEMENT_CHECK_MS);
}

function cover(name: string) {
  const dialog = el("dialog", { class: "cover", id: name });
  dialog.addEventListener("cancel", (event) => event.preventDefault());
  document.body.append(dialog);
  return {
    show(isShown: boolean, content: readonly HTMLElement[]): void {
      if (isShown) dialog.replaceChildren(el("div", { class: "stack" }, ...content));
      if (isShown && !dialog.open) dialog.showModal();
      if (!isShown && dialog.open) dialog.close();
    },
  };
}
