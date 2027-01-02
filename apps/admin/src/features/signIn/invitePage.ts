import { ApiFailure, call } from "../../shared/api.ts";
import { element, field } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { loadInto } from "../../shared/page.ts";
import type { AdminProfile, Role } from "../admins/types.ts";
import { codeInput, credentialsForm } from "./signInPage.ts";

const MIN_PASSWORD_LENGTH = 12;
const SVG = "http://www.w3.org/2000/svg";
const QR_MARGIN = 2;

interface OpenedInvite {
  name: string;
  role: Role;
  authenticator: { secret: string; link: string; qrSize: number; qrPath: string };
}

export function invitePage(token: string, onSignedIn: (admin: AdminProfile) => void): HTMLElement {
  const page = element("main", { className: "entrance" });
  void loadInto(page, async () => {
    const invite = await call<OpenedInvite>("POST", "admin/invite/open", { token });
    return content(invite);
  });
  return page;

  function content(invite: OpenedInvite): HTMLElement[] {
    const name = element("input", { type: "text", autocomplete: "username", value: invite.name, readOnly: true });
    const password = newPassword();
    const repeated = newPassword();
    const code = codeInput();
    const { authenticator } = invite;
    const form = credentialsForm(
      [
        field(t("admin.signIn.name"), name),
        field(t("admin.invite.password"), password, t("admin.invite.passwordHint")),
        field(t("admin.invite.repeat"), repeated),
        element("h2", {}, t("admin.invite.authenticator")),
        element("p", {}, t("admin.invite.authenticatorHint")),
        qrCode(authenticator.qrSize, authenticator.qrPath),
        element("p", {}, element("a", { href: authenticator.link }, t("admin.invite.openApp"))),
        element("p", { className: "hint" }, t("admin.invite.key"), " ", element("code", {}, authenticator.secret)),
        field(t("admin.signIn.code"), code),
      ],
      t("admin.invite.submit"),
      async () => {
        if (password.value !== repeated.value) throw new ApiFailure("passwordsDiffer");
        const request = { token, password: password.value, code: code.value };
        onSignedIn(await call<AdminProfile>("POST", "admin/invite/accept", request));
      },
    );
    return [element("h1", {}, t("admin.invite.title")), form];
  }
}

function newPassword(): HTMLInputElement {
  return element("input", {
    type: "password",
    autocomplete: "new-password",
    required: true,
    minLength: MIN_PASSWORD_LENGTH,
  });
}

function qrCode(size: number, path: string): SVGElement {
  const image = document.createElementNS(SVG, "svg");
  const side = size + 2 * QR_MARGIN;
  image.setAttribute("viewBox", `${-QR_MARGIN} ${-QR_MARGIN} ${side} ${side}`);
  image.setAttribute("class", "qr");
  image.setAttribute("role", "img");
  image.setAttribute("aria-label", t("admin.invite.qr"));
  const modules = document.createElementNS(SVG, "path");
  modules.setAttribute("d", path);
  image.append(modules);
  return image;
}
