import { openDialog } from "../../shared/dialog.ts";
import { button, element, field } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { orNotice, showNotice } from "../../shared/notice.ts";
import { changeList } from "./changeList.ts";
import { fullLabel, problemText } from "./labels.ts";
import type { Workspace } from "./workspace.ts";

const MAX_NOTE_LENGTH = 200;

export function publishBar(workspace: Workspace, redraw: () => void): HTMLElement {
  const status = element("p", { attributes: { role: "status" } });
  const problems = element("ul", { className: "problem" });
  const review = button(t("admin.publish.review"), openReview, { className: "primary" });
  const discard = button(t("admin.publish.discard"), confirmDiscard);
  const bar = element(
    "aside",
    { className: "publish-bar", attributes: { "aria-label": t("admin.publish.title") } },
    element("div", {}, status, problems),
    element("div", { className: "actions" }, discard, review),
  );
  const update = (): void => {
    const count = workspace.draft.entries().length;
    bar.hidden = count === 0;
    status.textContent = t("admin.publish.waiting", { count: String(count) });
    review.disabled = workspace.problems.length > 0;
    problems.replaceChildren(
      ...workspace.problems.map((problem) =>
        element("li", {}, `${fullLabel(problem.key)}: ${problemText(problem)}`),
      ),
    );
  };
  workspace.onUpdate(update);
  update();
  return bar;

  function openReview(): void {
    const note = element("input", { type: "text", maxLength: MAX_NOTE_LENGTH });
    openDialog({
      title: t("admin.publish.title"),
      content: [
        element("p", {}, t("admin.publish.explanation")),
        changeList(workspace.draft.changes()),
        field(t("admin.publish.note"), note, t("admin.publish.noteHint")),
      ],
      confirmLabel: t("admin.publish.confirm"),
      onConfirm: async () => {
        const revision = await workspace.publish(note.value);
        redraw();
        showNotice(t("admin.publish.done", { revision: String(revision) }), {
          label: t("admin.publish.undo"),
          run: () => orNotice(() => undo(revision)),
        });
      },
    });
  }

  async function undo(revision: number): Promise<void> {
    await workspace.restore(revision - 1);
    redraw();
    showNotice(t("admin.publish.undone"));
  }

  function confirmDiscard(): void {
    openDialog({
      title: t("admin.publish.discardTitle"),
      content: [changeList(workspace.draft.changes())],
      confirmLabel: t("admin.publish.discard"),
      isDangerous: true,
      onConfirm: async () => {
        workspace.draft.discard();
        redraw();
      },
    });
  }
}
