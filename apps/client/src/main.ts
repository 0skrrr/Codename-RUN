import "@fontsource-variable/lexend";
import { startApp } from "./app.ts";
import { actionButton, el } from "./shared/dom.ts";
import { t } from "./shared/i18n.ts";
import { problemText } from "./shared/problems.ts";

startApp().catch((error: unknown) => {
  console.error(error);
  const reload = actionButton(t("common.tryAgain"), () => location.reload());
  const message = el("p", { role: "alert" }, problemText(error));
  document.body.replaceChildren(el("main", { class: "start-problem stack" }, message, reload));
});
