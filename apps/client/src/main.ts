import { isRunActive, startRunScreen } from "./features/runs/runScreen.ts";
import { mountUpdateBanner, mountUpdateSettings } from "./features/updates/updateView.ts";
import { requiredElement } from "./shared/elements.ts";
import { language, t } from "./shared/i18n.ts";

document.documentElement.lang = language;
document.title = t("client.title");
requiredElement("title").textContent = t("client.title");
mountUpdateBanner(requiredElement("update-banner"), {
  onUpdateRequired: () => requiredElement("title").scrollIntoView(),
  isRunActive,
});
mountUpdateSettings(requiredElement("update-settings"));
await startRunScreen();
