import { call } from "../../shared/api.ts";
import { openDialog } from "../../shared/dialog.ts";
import { button, element, field } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { showNotice } from "../../shared/notice.ts";
import { loadInto, pageTitle } from "../../shared/page.ts";
import { formatTime } from "../../shared/time.ts";
import { duration, kilometers, playerName, signalList } from "./format.ts";
import { MAX_NOTE_LENGTH, facts } from "./runsPage.ts";
import type { PlayerDetail, PlayerOverview, PlayerRun } from "./types.ts";

const COUNTED = "counted";

interface Step {
  name: string;
  method: string;
  path: string;
  isDangerous?: boolean;
  nameInput?: HTMLInputElement;
}

export function playerPage(playerId: string): HTMLElement {
  const root = `admin/players/${encodeURIComponent(playerId)}`;
  const page = element("div", { className: "list" });
  void show();
  return page;

  function show(): Promise<void> {
    return loadInto(page, async () => {
      const { player, newestRuns } = await call<PlayerDetail>("GET", root);
      const since = player.suspendedSinceMs;
      return [
        element("p", {}, element("a", { href: "#players" }, t("admin.players.back"))),
        pageTitle(
          playerName(player.name, player.number),
          since === null
            ? t("admin.players.active")
            : t("admin.players.suspendedSince", { time: formatTime(since) }),
          ...actions(player),
        ),
        element("section", { className: "card" }, overview(player)),
        element("h2", {}, t("admin.players.newestRuns")),
        element("div", { className: "cards" }, ...newestRuns.map(runCard)),
        newestRuns.length === 0 && element("p", { className: "empty" }, t("admin.players.noRuns")),
      ].filter((child) => child !== false);
    });
  }

  function actions(player: PlayerOverview): HTMLElement[] {
    const suspension = `${root}/suspension`;
    const suspend: Step =
      player.suspendedSinceMs === null
        ? { name: "suspend", method: "POST", path: suspension, isDangerous: true }
        : { name: "restore", method: "DELETE", path: suspension };
    const nameInput = element("input", { type: "text", value: player.name ?? "" });
    const rename: Step = { name: "rename", method: "PUT", path: `${root}/name`, nameInput };
    const remove: Step = { name: "delete", method: "DELETE", path: root, isDangerous: true };
    return [
      stepButton(suspend),
      stepButton(rename),
      button(t("admin.players.resetPassword"), confirmPasswordReset),
      stepButton(remove),
    ];
  }

  function stepButton(step: Step): HTMLElement {
    return button(t(`admin.players.${step.name}`), () => confirmStep(step));
  }

  function confirmStep({ name, method, path, isDangerous = false, nameInput }: Step): void {
    const note = element("input", { type: "text", maxLength: MAX_NOTE_LENGTH });
    openDialog({
      title: t(`admin.players.${name}Title`),
      content: [
        element("p", {}, t(`admin.players.${name}Text`)),
        ...(nameInput ? [field(t("admin.signIn.name"), nameInput)] : []),
        field(t("admin.publish.note"), note),
      ],
      confirmLabel: t(`admin.players.${name}`),
      isDangerous,
      onConfirm: async () => {
        await call(method, path, { note: note.value, ...(nameInput && { name: nameInput.value }) });
        showNotice(t("admin.players.done"));
        if (path === root) location.hash = "#players";
        else void show();
      },
    });
  }

  function confirmPasswordReset(): void {
    openDialog({
      title: t("admin.players.resetPasswordTitle"),
      content: [element("p", {}, t("admin.players.resetPasswordText"))],
      confirmLabel: t("admin.players.resetPassword"),
      onConfirm: async () => {
        const path = `${root}/password-reset`;
        const { recoveryCode } = await call<{ recoveryCode: string }>("POST", path, { note: "" });
        openDialog({
          title: t("admin.players.recoveryCode"),
          content: [
            element("p", {}, t("admin.players.recoveryCodeText")),
            element("p", {}, element("code", {}, recoveryCode)),
          ],
          confirmLabel: t("admin.players.recoveryCodeDone"),
          onConfirm: show,
        });
      },
    });
  }

  function runCard(run: PlayerRun): HTMLElement {
    const { status, reason, distanceMeters, claimedHexes } = run.result;
    const revoke: Step = {
      name: "revoke",
      method: "POST",
      path: `${root}/runs/${run.runId}/revocation`,
      isDangerous: true,
    };
    return element(
      "section",
      { className: "card" },
      element(
        "header",
        {},
        element(
          "h2",
          {},
          formatTime(run.startedAtMs),
          element("span", { className: "badge" }, t(`admin.runStatus.${status}`)),
        ),
        status === COUNTED && stepButton(revoke),
      ),
      element(
        "p",
        { className: "hint" },
        [
          kilometers(distanceMeters),
          duration(run.finishedAtMs - run.startedAtMs),
          t("admin.runs.claimed", { count: String(claimedHexes) }),
          ...(reason ? [t(`admin.runReason.${reason}`)] : []),
        ].join(" · "),
      ),
      signalList(run.signals),
    );
  }
}

function overview(player: PlayerOverview): HTMLElement {
  return facts([
    ["joined", formatTime(player.createdAtMs)],
    ["hexes", String(player.hexes)],
    ["countedRuns", String(player.countedRuns)],
    ["heldRuns", String(player.heldRuns)],
    ["rejectedRuns", String(player.rejectedRuns)],
    ["openReports", String(player.openReports)],
  ]);
}
