import { actionButton, el } from "../../../shared/dom.ts";
import { t } from "../../../shared/i18n.ts";
import { icon } from "../../../shared/icons.ts";

export class MapCards {
  readonly #container: HTMLElement;
  #onClose: (() => void) | undefined;
  #opened = 0;

  constructor(container: HTMLElement) {
    this.#container = container;
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && !document.querySelector("dialog[open]")) this.close();
    });
  }

  async open(content: Promise<HTMLElement[]> | HTMLElement[], onClose?: () => void): Promise<void> {
    this.close();
    const card = ++this.#opened;
    this.#onClose = onClose;
    const elements = await content;
    if (card !== this.#opened) return;
    const close = actionButton("", () => this.close(), {
      class: "icon-button card-close",
      "aria-label": t("common.close"),
    });
    close.append(icon("close"));
    this.#container.replaceChildren(el("section", { class: "card" }, close, ...elements));
  }

  close(): void {
    this.#opened++;
    this.#container.replaceChildren();
    const onClose = this.#onClose;
    this.#onClose = undefined;
    onClose?.();
  }
}
