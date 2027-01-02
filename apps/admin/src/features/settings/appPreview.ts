import "@fontsource-variable/lexend";
import { applyTheme } from "../../../../client/src/shared/theme/applyTheme.ts";
import type { ThemeMode } from "../../../../client/src/shared/theme/types.ts";
import { element } from "../../shared/dom.ts";
import { language, t } from "../../shared/i18n.ts";
import type { Draft } from "./draft.ts";
import { PreviewMap } from "./previewMap.ts";
import { previewTheme } from "./previewTheme.ts";
import type { Localized } from "./types.ts";

const STATUS_COLORS = ["success", "warning", "danger"] as const;
const map = new PreviewMap();

export interface AppPreview {
  element: HTMLElement;
  show: (draft: Draft, mode: ThemeMode) => void;
}

export function appPreview(): AppPreview {
  const top = element("div", { className: "app-top" });
  const phone = element("div", { className: "phone" }, top, map.element, ...runCard());
  const frame = element(
    "figure",
    { className: "preview", attributes: { "aria-label": t("admin.preview.title") } },
    phone,
    element("figcaption", { className: "hint" }, t("admin.preview.hint")),
  );
  return {
    element: frame,
    show: (draft, mode) => {
      const theme = previewTheme(draft, mode);
      applyTheme(phone, mode, theme.ui);
      top.replaceChildren(...heading(draft));
      map.show(theme);
    },
  };
}

function heading(draft: Draft): HTMLElement[] {
  const inYourLanguage = (key: string): string => (draft.value(key) as Localized)[language] ?? "";
  const header = element(
    "header",
    {},
    element("strong", {}, String(draft.value("app.brand.name"))),
    element("span", { className: "muted" }, inYourLanguage("app.brand.tagline")),
  );
  if (draft.value("app.announcement.isShown") !== true) return [header];
  const level = String(draft.value("app.announcement.level"));
  const text = inYourLanguage("app.announcement.text");
  return [header, element("p", { className: `announcement ${level}` }, text)];
}

function runCard(): HTMLElement[] {
  const statuses = STATUS_COLORS.map((name) =>
    element("b", { className: name }, t(`admin.preview.${name}`)),
  );
  return [
    element(
      "div",
      { className: "app-card" },
      element("strong", {}, t("admin.preview.run")),
      element("span", { className: "muted" }, t("admin.preview.runDetails")),
      element("span", {}, ...statuses),
    ),
    element("div", { className: "app-button" }, t("admin.preview.start")),
  ];
}
