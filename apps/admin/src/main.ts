import { call, onSignedOut } from "./shared/api.ts";
import { element, replaceChildren } from "./shared/dom.ts";
import { language, t } from "./shared/i18n.ts";
import type { AdminProfile } from "./features/admins/types.ts";
import { invitePage } from "./features/signIn/invitePage.ts";
import { signInPage } from "./features/signIn/signInPage.ts";
import { openShell } from "./shell.ts";

const INVITE_PREFIX = "#invite=";
const panel = document.getElementById("panel") ?? document.body.appendChild(element("div"));

document.documentElement.lang = language;
document.title = t("admin.title");
onSignedOut(showSignIn);

if (location.hash.startsWith(INVITE_PREFIX)) {
  const token = location.hash.slice(INVITE_PREFIX.length);
  history.replaceState(null, "", location.pathname);
  replaceChildren(panel, invitePage(token, showShell));
} else {
  await call<AdminProfile>("GET", "admin/session").then(showShell, showSignIn);
}

function showSignIn(): void {
  for (const dialog of document.querySelectorAll("dialog")) dialog.close();
  replaceChildren(panel, signInPage(showShell));
}

function showShell(admin: AdminProfile): void {
  void openShell(panel, admin, showSignIn);
}
