import { mountUpdateBanner, mountUpdateSettings } from "./features/updates/updateView.ts";
import { language, t } from "./shared/i18n.ts";

document.documentElement.lang = language;
document.title = t("client.title");
requiredElement("title").textContent = t("client.title");
mountUpdateBanner(requiredElement("update-banner"), {
  onUpdateRequired: () => requiredElement("title").scrollIntoView(),
});
mountUpdateSettings(requiredElement("update-settings"));

function requiredElement(id: string): HTMLElement {
  const element = document.getElementById(id);
  if (!element) throw new Error(`Missing element #${id}`);
  return element;
}
