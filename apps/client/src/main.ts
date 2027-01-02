import { appVersion, checkServer, findUpdate, installUpdate } from "./features/updates/commands.ts";
import {
  errorMessage,
  serverMessage,
  updateMessage,
  type StatusMessage,
} from "./features/updates/statusMessages.ts";
import { startRunScreen } from "./features/runs/runScreen.ts";
import { requiredElement } from "./shared/elements.ts";
import { language, t } from "./shared/i18n.ts";

const serverStatus = requiredElement("server-status");
const updateStatus = requiredElement("update-status");
const installButton = requiredElement<HTMLButtonElement>("install-update");

document.documentElement.lang = language;
document.title = t("client.title");
requiredElement("title").textContent = t("client.title");
installButton.textContent = t("client.update.install");
installButton.addEventListener("click", () => void startInstall());

await Promise.all([startRunScreen(), showVersion(), showServerStatus(), showUpdateStatus()]);

async function showVersion(): Promise<void> {
  requiredElement("version").textContent = t("client.version", { version: await appVersion() });
}

async function showServerStatus(): Promise<void> {
  show(serverStatus, { key: "client.server.checking" });
  try {
    show(serverStatus, serverMessage(await checkServer()));
  } catch (error) {
    show(serverStatus, errorMessage("server", error));
  }
}

async function showUpdateStatus(): Promise<void> {
  show(updateStatus, { key: "client.update.checking" });
  try {
    const update = await findUpdate();
    show(updateStatus, updateMessage(update));
    installButton.hidden = update === null;
  } catch (error) {
    show(updateStatus, errorMessage("update", error));
  }
}

async function startInstall(): Promise<void> {
  installButton.disabled = true;
  show(updateStatus, { key: "client.update.installing" });
  try {
    await installUpdate();
  } catch (error) {
    show(updateStatus, errorMessage("update", error));
  } finally {
    installButton.disabled = false;
  }
}

function show(element: HTMLElement, message: StatusMessage): void {
  element.textContent = t(message.key, message.values);
}
