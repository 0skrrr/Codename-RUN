import { failureText } from "./api.ts";
import { button, element } from "./dom.ts";
import { t } from "./i18n.ts";

export interface DialogOptions {
  title: string;
  content: readonly Node[];
  confirmLabel: string;
  isDangerous?: boolean;
  onConfirm: () => Promise<unknown>;
}

export function openDialog(options: DialogOptions): void {
  const problem = element("p", { className: "problem", attributes: { role: "alert" } });
  const confirm = button(options.confirmLabel, submit, {
    className: options.isDangerous ? "danger" : "primary",
  });
  const dialog: HTMLDialogElement = element(
    "dialog",
    { attributes: { "aria-label": options.title } },
    element("h2", {}, options.title),
    ...options.content,
    problem,
    element(
      "div",
      { className: "dialog-actions" },
      button(t("admin.dialog.cancel"), (): void => dialog.close()),
      confirm,
    ),
  );
  dialog.addEventListener("close", () => dialog.remove());
  document.body.append(dialog);
  dialog.showModal();

  async function submit(): Promise<void> {
    confirm.disabled = true;
    problem.textContent = "";
    try {
      await options.onConfirm();
      dialog.close();
    } catch (error) {
      problem.textContent = failureText(error);
    } finally {
      confirm.disabled = false;
    }
  }
}
