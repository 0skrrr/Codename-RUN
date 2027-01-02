import type { LngLat } from "../types.ts";

export interface MapView {
  readonly center: LngLat;
  readonly zoom: number;
}

const VIEW_KEY = "map-view";

export function savedView(): MapView | null {
  try {
    const view = JSON.parse(localStorage.getItem(VIEW_KEY) ?? "null") as MapView | null;
    const numbers = [...(view?.center ?? []), view?.zoom];
    return numbers.length === 3 && numbers.every(Number.isFinite) ? view : null;
  } catch {
    return null;
  }
}

export function saveView(view: MapView): void {
  localStorage.setItem(VIEW_KEY, JSON.stringify(view));
}
