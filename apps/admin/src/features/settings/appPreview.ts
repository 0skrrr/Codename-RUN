import { element } from "../../shared/dom.ts";
import { language, t } from "../../shared/i18n.ts";
import type { Draft } from "./draft.ts";
import { previewMap } from "./previewMap.ts";
import type { Localized } from "./types.ts";

const UI_COLORS = [
  "background",
  "surface",
  "surfaceRaised",
  "text",
  "mutedText",
  "accent",
  "onAccent",
  "line",
  "danger",
  "success",
  "warning",
] as const;
const STATUS_COLORS = ["success", "warning", "danger"] as const;

export interface AppPreview {
  element: HTMLElement;
  show: (draft: Draft, mode: string) => void;
}

export function appPreview(): AppPreview {
  const phone = element("div", { className: "phone" });
  const frame = element(
    "figure",
    { className: "preview", attributes: { "aria-label": t("admin.preview.title") } },
    phone,
    element("figcaption", { className: "hint" }, t("admin.preview.hint")),
  );
  return {
    element: frame,
    show: (draft, mode) => {
      const ui = (name: string) => draft.value(`theme.${mode}.ui.${name}`);
      for (const name of UI_COLORS) phone.style.setProperty(`--app-${name}`, String(ui(name)));
      phone.style.setProperty("--app-radius", `${Number(ui("cornerRadius"))}px`);
      phone.style.setProperty("--app-scale", String(ui("fontScale")));
      phone.replaceChildren(...screen(draft, mode));
    },
  };
}

function screen(draft: Draft, mode: string): Node[] {
  const inYourLanguage = (key: string): string => (draft.value(key) as Localized)[language] ?? "";
  const isAnnounced = draft.value("app.announcement.isShown") === true;
  const level = String(draft.value("app.announcement.level"));
  return [
    element(
      "header",
      {},
      element("strong", {}, String(draft.value("app.brand.name"))),
      element("span", { className: "muted" }, inYourLanguage("app.brand.tagline")),
    ),
    isAnnounced
      ? element("p", { className: `announcement ${level}` }, inYourLanguage("app.announcement.text"))
      : "",
    previewMap((name) => draft.value(`theme.${mode}.map.${name}`)),
    element(
      "div",
      { className: "app-card" },
      element("strong", {}, t("admin.preview.run")),
      element("span", { className: "muted" }, t("admin.preview.runDetails")),
      element(
        "span",
        {},
        ...STATUS_COLORS.map((name) => element("b", { className: name }, t(`admin.preview.${name}`))),
      ),
    ),
    element("div", { className: "app-button" }, t("admin.preview.start")),
  ].map((child) => (typeof child === "string" ? document.createTextNode(child) : child));
}
