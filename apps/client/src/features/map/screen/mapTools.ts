import { actionButton } from "../../../shared/dom.ts";
import { t } from "../../../shared/i18n.ts";
import { type Icon, icon } from "../../../shared/icons.ts";
import type { GameMap } from "../gameMap.ts";

const LOCATE_TIMEOUT_MS = 15_000;
const LATEST_POSITION_MS = 30_000;

export function mountMapTools(
  container: HTMLElement,
  map: GameMap,
  canLocate: boolean,
  onProblem: (text: string) => void,
): void {
  const tools = [
    tool("plus", "map.zoomIn", () => map.zoomBy(1)),
    tool("minus", "map.zoomOut", () => map.zoomBy(-1)),
  ];
  if (canLocate) {
    const locate = tool("locate", "map.locate", () => showPosition(map, onProblem));
    container.append(locate);
  }
  container.append(...tools);
}

function tool(name: Icon, labelKey: string, onClick: () => void): HTMLButtonElement {
  const button = actionButton("", onClick, { class: "icon-button", "aria-label": t(labelKey) });
  button.append(icon(name));
  return button;
}

function showPosition(map: GameMap, onProblem: (text: string) => void): void {
  navigator.geolocation.getCurrentPosition(
    ({ coords }) => {
      map.setPosition([coords.longitude, coords.latitude]);
      map.followPosition();
    },
    () => onProblem(t("map.locateFailed")),
    { enableHighAccuracy: true, timeout: LOCATE_TIMEOUT_MS, maximumAge: LATEST_POSITION_MS },
  );
}
