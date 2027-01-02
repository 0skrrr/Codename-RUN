import { playWithoutAccount } from "../../shared/api/commands.ts";
import { attempt } from "../../shared/connection.ts";
import { actionButton, el } from "../../shared/dom.ts";
import { localized, t } from "../../shared/i18n.ts";
import { problemCode } from "../../shared/problems.ts";
import type { AppConfig } from "../appConfig/types.ts";
import { recoveryCodeView, recoveryForm, signInForm, signUpForm } from "./accountForms.ts";

interface WelcomeOptions {
  readonly config: AppConfig;
  readonly notice: string | null;
  readonly onDone: () => void;
}

const LATER_CODES = ["unreachable", "notConfigured"];

export function openWelcome({ config, notice, onDone }: WelcomeOptions): void {
  if (document.querySelector("dialog.welcome")) return;
  const body = el("div", { class: "stack" });
  const brand = el("h1", {}, config.app.brand.name);
  const tagline = el("p", { class: "tagline" }, localized(config.app.brand.tagline));
  const card = el("div", { class: "welcome-card" }, body);
  const dialog = el("dialog", { class: "welcome" }, el("header", {}, brand, tagline), card);
  const finish = () => {
    dialog.remove();
    onDone();
  };
  const showCode = (code: string) => body.replaceChildren(recoveryCodeView(code, finish));
  const step = (title: string, form: HTMLElement, ...more: HTMLElement[]) => {
    const back = actionButton(t("common.back"), showStart, { class: "quiet" });
    body.replaceChildren(el("h2", {}, title), form, ...more, back);
    body.querySelector("input")?.focus();
  };
  const showRecovery = () => step(t("account.recoverTitle"), recoveryForm(showCode));
  const showSignIn = () =>
    step(
      t("account.signIn"),
      signInForm(finish),
      actionButton(t("account.forgot"), showRecovery, { class: "quiet" }),
    );

  function showStart(): void {
    body.replaceChildren(
      el("p", { class: notice ? "notice" : "" }, notice ?? t("welcome.text")),
      actionButton(
        t("account.create"),
        () => step(t("account.create"), signUpForm(showCode)),
        { class: "primary" },
      ),
      actionButton(t("account.signIn"), showSignIn),
      ...(config.rules.runs.isAccountRequired ? [] : playNow(finish)),
    );
  }

  dialog.addEventListener("cancel", (event) => event.preventDefault());
  showStart();
  document.body.append(dialog);
  dialog.showModal();
}

function playNow(onDone: () => void): HTMLElement[] {
  const message = el("p", { class: "problem", role: "alert" });
  const button = actionButton(
    t("welcome.playNow"),
    () =>
      void attempt(button, message, async () => {
        await playWithoutAccount().catch((error: unknown) => {
          if (!LATER_CODES.includes(problemCode(error))) throw error;
        });
        onDone();
      }),
    { class: "quiet" },
  );
  return [button, message, el("small", {}, t("welcome.playNowHint"))];
}
