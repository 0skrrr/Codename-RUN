import { call } from "../../shared/api.ts";
import { openDialog } from "../../shared/dialog.ts";
import { button, element, field } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { orNotice, showNotice } from "../../shared/notice.ts";
import { loadInto, pageTitle } from "../../shared/page.ts";
import { formatTime } from "../../shared/time.ts";
import type { AdminProfile, AdminSummary, Role } from "./types.ts";

const ROLES: readonly Role[] = ["admin", "owner"];
const NAME_PATTERN = "[A-Za-z0-9._@\\-]{3,40}";

export function adminsPage(you: AdminProfile): HTMLElement {
  const isOwner = you.role === "owner";
  const list = element("div", { className: "cards" });
  const draw = (): Promise<void> =>
    loadInto(list, async () => (await call<AdminSummary[]>("GET", "admin/admins")).map(card));
  void draw();
  const add = button(t("admin.admins.add"), openAdd, { className: "primary" });
  return element(
    "div",
    {},
    pageTitle(t("admin.page.admins"), t("admin.page.admins.about"), ...(isOwner ? [add] : [])),
    list,
  );

  function card(admin: AdminSummary): HTMLElement {
    const lastUsed = admin.lastUsedAtMs;
    const status = !admin.hasJoined
      ? t("admin.admins.invited")
      : lastUsed === null
        ? t("admin.admins.signedOut")
        : t("admin.admins.lastUsed", { time: formatTime(lastUsed) });
    return element(
      "section",
      { className: "card" },
      element(
        "header",
        {},
        element("h2", {}, admin.name, element("span", { className: "badge" }, t(`admin.role.${admin.role}`))),
        isOwner &&
          element(
            "div",
            { className: "actions" },
            button(t("admin.admins.newLink"), () => confirmNewLink(admin)),
            admin.id !== you.id && button(t("admin.admins.remove"), () => confirmRemoval(admin)),
          ),
      ),
      element("p", { className: "hint" }, status),
    );
  }

  function openAdd(): void {
    const name = element("input", { type: "text", pattern: NAME_PATTERN, autocomplete: "off" });
    const role = element("select", {}, ...ROLES.map((value) => new Option(t(`admin.role.${value}`), value)));
    openDialog({
      title: t("admin.admins.add"),
      content: [
        field(t("admin.signIn.name"), name, t("admin.admins.nameHint")),
        field(t("admin.admins.role"), role, t("admin.admins.roleHint")),
      ],
      confirmLabel: t("admin.admins.createLink"),
      onConfirm: async () => {
        const request = { name: name.value, role: role.value };
        showLink(name.value, await call<{ token: string }>("POST", "admin/admins", request));
        void draw();
      },
    });
  }

  function confirmNewLink(admin: AdminSummary): void {
    openDialog({
      title: t("admin.admins.newLinkTitle", { name: admin.name }),
      content: [element("p", {}, t("admin.admins.newLinkText"))],
      confirmLabel: t("admin.admins.createLink"),
      onConfirm: async () => {
        showLink(admin.name, await call<{ token: string }>("POST", `admin/admins/${admin.id}/invite`, {}));
      },
    });
  }

  function confirmRemoval(admin: AdminSummary): void {
    openDialog({
      title: t("admin.admins.removeTitle", { name: admin.name }),
      content: [element("p", {}, t("admin.admins.removeText"))],
      confirmLabel: t("admin.admins.remove"),
      isDangerous: true,
      onConfirm: async () => {
        await call("DELETE", `admin/admins/${admin.id}`);
        void draw();
      },
    });
  }
}

function showLink(name: string, { token }: { token: string }): void {
  const link = new URL(`#invite=${token}`, document.baseURI).href;
  const text = element("input", { type: "text", value: link, readOnly: true });
  text.addEventListener("focus", () => text.select());
  openDialog({
    title: t("admin.admins.linkTitle", { name }),
    content: [element("p", {}, t("admin.admins.linkText")), field(t("admin.admins.link"), text)],
    confirmLabel: t("admin.admins.copy"),
    onConfirm: () =>
      orNotice(async () => {
        await navigator.clipboard.writeText(link);
        showNotice(t("admin.admins.copied"));
      }),
  });
}
