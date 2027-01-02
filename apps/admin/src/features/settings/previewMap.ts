import type { GameMap } from "../../../../client/src/features/map/gameMap.ts";
import type { ModeTheme } from "../../../../client/src/shared/theme/types.ts";
import { element, replaceChildren } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";

export class PreviewMap {
  readonly element = element("div", { className: "app-map" });
  #theme: ModeTheme | undefined;
  #map: GameMap | undefined;
  #wasOpened = false;
  #isDrawing = false;

  show(theme: ModeTheme): void {
    this.#theme = theme;
    if (this.#map) this.#redraw();
    else if (!this.#wasOpened) void this.#open(theme);
  }

  async #open(theme: ModeTheme): Promise<void> {
    this.#wasOpened = true;
    const canvas = element("div", { className: "app-map-canvas" });
    replaceChildren(this.element, canvas);
    try {
      const { openSampleMap } = await import("./sampleMap.ts");
      this.#map = await openSampleMap(canvas, theme);
      this.#redraw();
    } catch {
      replaceChildren(this.element, element("p", {}, t("admin.preview.mapFailed")));
    }
  }

  #redraw(): void {
    if (this.#isDrawing) return;
    this.#isDrawing = true;
    requestAnimationFrame(() => {
      this.#isDrawing = false;
      if (this.#theme) this.#map?.setTheme(this.#theme);
    });
  }
}
