import { createAccount, recoverAccount, signIn } from "../../shared/api/commands.ts";
import { actionButton, el } from "../../shared/dom.ts";
import { field, form, NAME_RULES, passwordField } from "../../shared/forms.ts";
import { t } from "../../shared/i18n.ts";

type OnCode = (recoveryCode: string) => void;

export function signUpForm(onCode: OnCode): HTMLElement {
  return form({
    fields: [nameField(t("account.nameHint")), newPasswordField()],
    submitText: t("account.create"),
    onSubmit: async ({ name = "", password = "" }) => {
      onCode((await createAccount(name.trim(), password)).recoveryCode);
    },
  });
}

export function signInForm(onDone: () => void): HTMLElement {
  return form({
    fields: [nameField(), passwordField({ name: "password", label: t("account.password") }, false)],
    submitText: t("account.signIn"),
    onSubmit: async ({ name = "", password = "" }) => {
      await signIn(name.trim(), password);
      onDone();
    },
  });
}

export function recoveryForm(onCode: OnCode): HTMLElement {
  const code = field({
    name: "code",
    label: t("account.recoveryCode"),
    attributes: { required: true, autocomplete: "off", autocapitalize: "characters" },
  });
  return form({
    fields: [nameField(), code, newPasswordField()],
    submitText: t("account.recover"),
    onSubmit: async (values) => {
      const { name = "", password = "" } = values;
      onCode(await recoverAccount(name.trim(), (values.code ?? "").trim(), password));
    },
  });
}

export function recoveryCodeView(code: string, onDone: () => void): HTMLElement {
  const copied = el("p", { role: "status" });
  const copy = actionButton(t("account.copyCode"), () => {
    void navigator.clipboard.writeText(code).then(
      () => (copied.textContent = t("account.codeCopied")),
      () => (copied.textContent = t("account.codeNotCopied")),
    );
  });
  return el(
    "div",
    { class: "stack" },
    el("h2", {}, t("account.codeTitle")),
    el("p", {}, t("account.codeText")),
    el("output", { class: "recovery-code" }, code),
    copy,
    copied,
    actionButton(t("account.codeSaved"), onDone, { class: "primary" }),
  );
}

function nameField(hint?: string): HTMLElement {
  const label = t("account.name");
  return field({ name: "name", label, attributes: NAME_RULES, ...(hint ? { hint } : {}) });
}

function newPasswordField(): HTMLElement {
  const hint = t("account.passwordHint");
  return passwordField({ name: "password", label: t("account.password"), hint }, true);
}
