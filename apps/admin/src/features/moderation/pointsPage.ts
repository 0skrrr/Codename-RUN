import { ApiFailure, call } from "../../shared/api.ts";
import { openDialog } from "../../shared/dialog.ts";
import { button, element, field } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { showNotice } from "../../shared/notice.ts";
import { loadInto, pageTitle } from "../../shared/page.ts";
import type { StrategicPoint } from "./types.ts";

const MAX_NAME_LENGTH = 60;
const MAP_ZOOM = 17;
const COORDINATES = /^\s*(-?\d+(?:\.\d+)?)\s*[,;\s]\s*(-?\d+(?:\.\d+)?)\s*$/;

export function pointsPage(): HTMLElement {
  const list = element("div", { className: "cards" });
  void show();
  const add = button(t("admin.points.add"), () => openEditor(null), { className: "primary" });
  return element("div", {}, pageTitle(t("admin.page.points"), t("admin.page.points.about"), add), list);

  function show(): Promise<void> {
    return loadInto(list, async () => {
      const points = await call<StrategicPoint[]>("GET", "admin/strategic-points");
      if (points.length === 0) return [element("p", { className: "empty" }, t("admin.points.empty"))];
      return points.map(card);
    });
  }

  function card(point: StrategicPoint): HTMLElement {
    const { latitude, longitude } = point;
    const map = `https://www.openstreetmap.org/?mlat=${latitude}&mlon=${longitude}#map=${MAP_ZOOM}/${latitude}/${longitude}`;
    return element(
      "section",
      { className: "card" },
      element(
        "header",
        {},
        element("h2", {}, point.name),
        element(
          "div",
          { className: "actions" },
          button(t("admin.points.edit"), () => openEditor(point)),
          button(t("admin.points.remove"), () => confirmRemoval(point)),
        ),
      ),
      element(
        "p",
        { className: "hint" },
        point.ownerId
          ? element("a", { href: `#players/${point.ownerId}` }, t("admin.points.owner"))
          : t("admin.points.free"),
        point.ownerId && ` · ${t("admin.points.strength", { percent: String(point.strengthPercent) })}`,
        " · ",
        element("a", { href: map, target: "_blank", rel: "noreferrer" }, t("admin.points.map")),
      ),
    );
  }

  function openEditor(point: StrategicPoint | null): void {
    const name = element("input", { type: "text", maxLength: MAX_NAME_LENGTH, value: point?.name ?? "" });
    const place = element("input", { type: "text", value: point ? `${point.latitude}, ${point.longitude}` : "" });
    openDialog({
      title: t(point ? "admin.points.edit" : "admin.points.add"),
      content: [
        field(t("admin.signIn.name"), name),
        field(t("admin.points.place"), place, t("admin.points.placeHint")),
      ],
      confirmLabel: t("admin.points.save"),
      onConfirm: async () => {
        if (!COORDINATES.test(place.value)) throw new ApiFailure("invalidPlace");
        const [, latitude, longitude] = COORDINATES.exec(place.value) ?? [];
        const change = { name: name.value, latitude: Number(latitude), longitude: Number(longitude) };
        const path = `admin/strategic-points${point ? `/${point.id}` : ""}`;
        await call(point ? "PUT" : "POST", path, change);
        showNotice(t("admin.points.saved"));
        void show();
      },
    });
  }

  function confirmRemoval(point: StrategicPoint): void {
    openDialog({
      title: t("admin.points.removeTitle", { name: point.name }),
      content: [element("p", {}, t("admin.points.removeText"))],
      confirmLabel: t("admin.points.remove"),
      isDangerous: true,
      onConfirm: async () => {
        await call("DELETE", `admin/strategic-points/${point.id}`);
        void show();
      },
    });
  }
}
