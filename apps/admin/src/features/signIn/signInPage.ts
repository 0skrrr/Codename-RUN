import { call, failureText } from "../../shared/api.ts";
import { element, field } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import type { AdminProfile } from "../admins/types.ts";

export function codeInput(): HTMLInputElement {
  return element("input", {
    type: "text",
    inputMode: "numeric",
    autocomplete: "one-time-code",
    required: true,
    maxLength: 7,
  });
}

export function credentialsForm(
  fields: readonly (HTMLElement | SVGElement)[],
  label: string,
  submit: () => Promise<void>,
): HTMLFormElement {
  const problem = element("p", { className: "problem", attributes: { role: "alert" } });
  const send = element("button", { type: "submit", className: "primary" }, label);
  const form = element("form", {}, ...fields, problem, send);
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    send.disabled = true;
    problem.textContent = "";
    await submit().catch((error: unknown) => {
      problem.textContent = failureText(error);
    });
    send.disabled = false;
  });
  return form;
}

export function signInPage(onSignedIn: (admin: AdminProfile) => void): HTMLElement {
  const name = element("input", { type: "text", autocomplete: "username", required: true });
  const password = element("input", { type: "password", autocomplete: "current-password", required: true });
  const code = codeInput();
  const form = credentialsForm(
    [
      field(t("admin.signIn.name"), name),
      field(t("admin.signIn.password"), password),
      field(t("admin.signIn.code"), code, t("admin.signIn.codeHint")),
    ],
    t("admin.signIn.submit"),
    async () => {
      const credentials = { name: name.value, password: password.value, code: code.value };
      onSignedIn(await call<AdminProfile>("POST", "admin/session", credentials));
    },
  );
  return element(
    "main",
    { className: "entrance" },
    element("h1", {}, t("admin.title")),
    form,
    element("p", { className: "hint" }, t("admin.signIn.lost")),
  );
}
