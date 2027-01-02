import { language, t } from "../../shared/i18n.ts";
import { appVersion, checkServer, findUpdate, installUpdate } from "./commands.ts";
import { serverMessage, updateMessage, type StatusMessage } from "./statusMessages.ts";
import { keepChecking } from "./updateSchedule.ts";
import { isUpdateRequired, UpdateChecker, type UpdateStatus } from "./updateState.ts";

export interface UpdateBannerOptions {
  readonly onUpdateRequired: (minimumVersion: string) => void;
  readonly isRunActive?: () => boolean;
}

const checker = new UpdateChecker({ checkServer, findUpdate, installUpdate });
let isStarted = false;
let isRunActive: () => boolean = () => false;

export function mountUpdateBanner(container: HTMLElement, options: UpdateBannerOptions): void {
  isRunActive = options.isRunActive ?? isRunActive;
  const text = statusLine();
  const button = installButton(text);
  let isShown = false;
  let requiredVersion: string | null = null;
  start((status) => {
    show(text, updateMessage(status.update, language));
    showInstallButton(button, status);
    const shouldShow = "update" in status.update;
    if (shouldShow !== isShown) container.replaceChildren(...(shouldShow ? [text, button] : []));
    isShown = shouldShow;
    const { server } = status;
    if (server.step !== "answered" || !isUpdateRequired(status)) return;
    const { minimumVersion } = server.compatibility;
    if (minimumVersion === requiredVersion) return;
    requiredVersion = minimumVersion;
    options.onUpdateRequired(minimumVersion);
  });
}

export function mountUpdateSettings(container: HTMLElement): void {
  const version = document.createElement("p");
  const server = statusLine();
  const update = statusLine();
  const install = installButton(update);
  const checkAgain = document.createElement("button");
  checkAgain.type = "button";
  checkAgain.textContent = t("client.update.checkAgain");
  checkAgain.addEventListener("click", () => void checkNow(checkAgain));
  container.replaceChildren(version, server, update, install, checkAgain);
  void appVersion().then((value) => show(version, { key: "client.version", values: { version: value } }));
  start((status) => {
    show(server, serverMessage(status.server));
    show(update, updateMessage(status.update, language));
    showInstallButton(install, status);
  });
}

function start(listener: (status: UpdateStatus) => void): void {
  checker.subscribe(listener);
  if (isStarted) return;
  isStarted = true;
  keepChecking(checker);
}

async function checkNow(button: HTMLButtonElement): Promise<void> {
  button.disabled = true;
  await checker.check();
  button.disabled = false;
}

function installButton(text: HTMLElement): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "primary";
  button.textContent = t("client.update.install");
  button.addEventListener("click", () => {
    if (isRunActive()) show(text, { key: "client.update.afterRun" });
    else void checker.install();
  });
  return button;
}

function showInstallButton(button: HTMLButtonElement, { update }: UpdateStatus): void {
  button.hidden = !("update" in update);
  button.disabled = update.step === "downloading";
}

function statusLine(): HTMLElement {
  const line = document.createElement("p");
  line.setAttribute("role", "status");
  return line;
}

function show(element: HTMLElement, { key, values }: StatusMessage): void {
  const text = t(key, values);
  if (element.textContent !== text) element.textContent = text;
}
