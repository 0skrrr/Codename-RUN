import { changeName, changePassword, deleteAccount, signOut } from "../../shared/api/commands.ts";
import type { Me } from "../../shared/api/types.ts";
import { attempt } from "../../shared/connection.ts";
import { confirmButton, el } from "../../shared/dom.ts";
import { field, form, NAME_RULES, passwordField } from "../../shared/forms.ts";
import { t } from "../../shared/i18n.ts";
import { recoveryCodeView, signInForm, signUpForm } from "../accounts/accountForms.ts";
import { section } from "./section.ts";
import type { YouOptions } from "./youScreen.ts";

export function accountSections(me: Me, options: YouOptions): HTMLElement[] {
  return me.name === null ? withoutAccount(options) : withAccount(me.name, options);
}

function withoutAccount({ onChanged }: YouOptions): HTMLElement[] {
  const create = el("div", { class: "stack" });
  create.append(
    el("p", {}, t("you.saveProgress")),
    signUpForm((code) =>
      create.replaceChildren(recoveryCodeView(code, () => void onChanged())),
    ),
  );
  const saving = section(t("account.create"), create);
  saving.setAttribute("open", "");
  return [
    saving,
    section(
      t("account.signIn"),
      el("p", {}, t("you.signInSwitches")),
      signInForm(() => void onChanged()),
    ),
    deletion(null, onChanged),
  ];
}

function withAccount(name: string, { onChanged }: YouOptions): HTMLElement[] {
  const attributes = { ...NAME_RULES, value: name };
  const rename = form({
    fields: [field({ name: "name", label: t("account.name"), attributes })],
    submitText: t("you.saveName"),
    onSubmit: async (values) => {
      await changeName((values.name ?? "").trim());
      await onChanged();
    },
  });
  return [
    section(t("you.account"), rename, passwordForm(), signOutButton(onChanged)),
    deletion(name, onChanged),
  ];
}

function passwordForm(): HTMLElement {
  const hint = t("account.passwordHint");
  const element = form({
    fields: [
      passwordField({ name: "current", label: t("you.currentPassword") }, false),
      passwordField({ name: "next", label: t("you.newPassword"), hint }, true),
    ],
    submitText: t("you.changePassword"),
    onSubmit: async ({ current = "", next = "" }) => {
      await changePassword(current, next);
      element.reset();
      element.append(el("p", { role: "status", class: "success" }, t("you.passwordChanged")));
    },
  });
  return element;
}

function signOutButton(onChanged: () => Promise<void>): HTMLElement {
  const message = el("p", { class: "problem", role: "alert" });
  const button = confirmButton(t("you.signOut"), t("you.confirmSignOut"), () => {
    void attempt(button, message, signOut).then(async (isDone) => {
      if (isDone) await onChanged();
    });
  });
  return el("div", { class: "stack" }, button, message);
}

function deletion(name: string | null, onChanged: () => Promise<void>): HTMLElement {
  const password = passwordField({ name: "password", label: t("account.password") }, false);
  const confirmation = field({
    name: "confirmation",
    label: t("you.confirmDeletion"),
    attributes: { type: "checkbox", required: true },
  });
  return section(
    t("you.delete"),
    el("p", {}, t("you.deleteText")),
    form({
      fields: name === null ? [confirmation] : [password, confirmation],
      submitText: t("you.delete"),
      isDanger: true,
      onSubmit: async (values) => {
        await deleteAccount(values.password ?? null);
        await onChanged();
      },
    }),
  );
}
