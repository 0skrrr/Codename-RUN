import { button, element } from "./dom.ts";
import { failureText } from "./api.ts";

const VISIBLE_MS = 10_000;
const region = element("div", { className: "notices", attributes: { role: "status" } });
document.body.append(region);

export interface NoticeAction {
  label: string;
  run: () => unknown;
}

export function showNotice(text: string, action?: NoticeAction): void {
  const notice = element("div", { className: "notice" }, element("span", {}, text));
  if (action) {
    notice.append(
      button(action.label, () => {
        notice.remove();
        return action.run();
      }),
    );
  }
  region.replaceChildren(notice);
  setTimeout(() => notice.remove(), VISIBLE_MS);
}

export async function orNotice(work: () => Promise<unknown>): Promise<void> {
  try {
    await work();
  } catch (error) {
    showNotice(failureText(error));
  }
}
