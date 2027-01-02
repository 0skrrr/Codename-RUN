import { latLngToCell } from "h3-js";
import {
  AttributionControl,
  type GeoJSONSource,
  Map as MapLibreMap,
  type MapMouseEvent,
  setWorkerUrl,
} from "maplibre-gl";
import workerUrl from "maplibre-gl/dist/maplibre-gl-worker.mjs?url";
import "maplibre-gl/dist/maplibre-gl.css";
import type { Places, Territory, Trade } from "../../shared/api/types.ts";
import type { ModeTheme } from "../../shared/theme/types.ts";
import { type GameArea, terrainTiles } from "./board/area.ts";
import { collect, hexCenter, hexFeature, type MapFeatures, pointFeature, type TileShape } from "./board/features.ts";
import { addIcons } from "./board/icons.ts";
import { gameLayers, gameStyle, type SourceName, SOURCES, STRENGTH_ZOOM, TRADE_LAYER } from "./board/layers.ts";
import { assignColorSlots, type ColorSlots } from "./board/ownerColors.ts";
import { placeFeatures } from "./board/places.ts";
import { boundsAround, containsBounds, hexCount, hexEdgePixels, padded, readableResolution } from "./board/resolution.ts";
import { type PlacedHex, placeHexes, strengthFeatures } from "./board/strength.ts";
import { territoryFeatures } from "./board/territory.ts";
import { shipmentPosition, tradeFeatures } from "./board/trade.ts";
import { type Bounds, FINEST_RESOLUTION, type LngLat, NO_PLACES, NO_TERRITORY, NO_TRADE } from "./types.ts";

export interface GameMapOptions {
  readonly theme: ModeTheme;
  readonly center: LngLat;
  readonly zoom: number;
  readonly attribution: string;
  readonly onHexTap?: (cell: string) => void;
  readonly onRouteTap?: (routeId: string) => void;
  readonly onMove?: (bounds: Bounds) => void;
}

const MIN_ZOOM = 9;
const MAX_ZOOM = 18;
const MIN_HEX_EDGE_PIXELS = 5;
const MIN_ROUNDED_EDGE_PIXELS = 9;
const MAX_TILES = 12000;
const TILE_PADDING = 0.3;
const STRENGTH_FADE_ZOOMS = 1;
const DEFAULT_FULL_STRENGTH = 300;
const SHIPMENT_REFRESH_MS = 5000;
const FOLLOW_ZOOM = 16;
const FOCUS_MS = 700;
const FIT_PADDING = 50;

export class GameMap {
  readonly #map: MapLibreMap;
  readonly #options: GameMapOptions;
  readonly #shipmentTimer: number;
  #theme: ModeTheme;
  #area: GameArea | undefined;
  #territory: Territory = NO_TERRITORY;
  #placedHexes: PlacedHex[] = [];
  #fullStrength = DEFAULT_FULL_STRENGTH;
  #places: Places = NO_PLACES;
  #trade: Pick<Trade, "routes" | "shipments"> = NO_TRADE;
  #track: readonly LngLat[][] = [];
  #position: LngLat | undefined;
  #selected: string | undefined;
  #colorSlots: ColorSlots = new Map();
  #tiledBounds: Bounds | undefined;
  #tiledResolution: number | undefined;
  #territoryResolution: number | undefined;

  static async open(container: HTMLElement, options: GameMapOptions): Promise<GameMap> {
    setWorkerUrl(workerUrl);
    const map = new MapLibreMap({
      container,
      style: gameStyle(options.theme),
      center: options.center,
      zoom: options.zoom,
      minZoom: MIN_ZOOM,
      maxZoom: MAX_ZOOM,
      attributionControl: false,
      dragRotate: false,
      pitchWithRotate: false,
    });
    map.touchZoomRotate.disableRotation();
    map.addControl(
      new AttributionControl({ compact: false, customAttribution: options.attribution }),
      "bottom-left",
    );
    await map.once("load");
    return new GameMap(map, options);
  }

  private constructor(map: MapLibreMap, options: GameMapOptions) {
    this.#map = map;
    this.#options = options;
    this.#theme = options.theme;
    addIcons(map, options.theme);
    map.on("moveend", () => this.#viewMoved());
    map.on("click", (event) => this.#tapped(event));
    this.#shipmentTimer = window.setInterval(() => this.#drawShipments(), SHIPMENT_REFRESH_MS);
    this.#viewMoved();
  }

  get bounds(): Bounds {
    return this.#map.getBounds().toArray().flat() as unknown as Bounds;
  }

  get center(): LngLat {
    return this.#map.getCenter().toArray();
  }

  get zoom(): number {
    return this.#map.getZoom();
  }

  setTheme(theme: ModeTheme): void {
    this.#theme = theme;
    this.#colorSlots = new Map();
    addIcons(this.#map, theme);
    for (const layer of gameLayers(theme)) {
      const values = { ...("paint" in layer ? layer.paint : {}) };
      for (const [property, value] of Object.entries(values)) {
        this.#map.setPaintProperty(layer.id, property as never, value as never);
      }
    }
    this.#tiledBounds = undefined;
    this.#territoryResolution = undefined;
    this.#viewMoved();
    this.#drawPlaces();
  }

  setArea(area: GameArea): void {
    this.#area = area;
    this.#tiledBounds = undefined;
    this.#setData(SOURCES.roads, area.roads);
    this.#drawTiles();
  }

  setTerritory(territory: Territory, fullStrength = DEFAULT_FULL_STRENGTH): void {
    this.#territory = territory;
    this.#placedHexes = placeHexes(territory);
    this.#fullStrength = fullStrength;
    this.#drawTerritory();
    this.#drawStrength();
  }

  setPlaces(places: Places): void {
    this.#places = places;
    this.#drawPlaces();
  }

  setTrade(trade: Pick<Trade, "routes" | "shipments">): void {
    this.#trade = trade;
    this.#drawTrade();
  }

  setTrack(track: readonly LngLat[][]): void {
    this.#track = track;
    this.#setData(
      SOURCES.track,
      collect([
        {
          type: "Feature",
          geometry: { type: "MultiLineString", coordinates: [...this.#track] },
          properties: {},
        },
      ]),
    );
  }

  setPosition(position: LngLat | undefined): void {
    this.#position = position;
    this.#setData(SOURCES.position, collect(position ? [pointFeature(position)] : []));
  }

  select(cell: string | undefined): void {
    this.#selected = cell;
    this.#setData(
      SOURCES.selection,
      collect(cell ? [hexFeature(cell, {}, { scale: 1, rounding: 0.3 })] : []),
    );
  }

  followPosition(): void {
    if (this.#position) this.showPoint(this.#position);
  }

  showPoint(center: LngLat, zoom = Math.max(this.#map.getZoom(), FOLLOW_ZOOM)): void {
    this.#map.easeTo({ center, zoom, duration: FOCUS_MS });
  }

  showHex(cell: string): void {
    this.showPoint(hexCenter(cell));
  }

  showHexes(cells: readonly string[]): void {
    this.showPoints(cells.map(hexCenter));
  }

  showPoints(points: readonly LngLat[]): void {
    if (points.length === 0) return;
    const options = { padding: FIT_PADDING, maxZoom: FOLLOW_ZOOM, duration: FOCUS_MS };
    this.#map.fitBounds(boundsAround(points), options);
  }

  setPadding(padding: { top: number; right: number; bottom: number; left: number }): void {
    this.#map.setPadding(padding);
  }

  zoomBy(steps: number): void {
    this.#map.easeTo({ zoom: this.#map.getZoom() + steps });
  }

  close(): void {
    window.clearInterval(this.#shipmentTimer);
    this.#map.remove();
  }

  #viewMoved(): void {
    this.#drawTiles();
    if (this.#shownResolution() !== this.#territoryResolution) {
      this.#drawTerritory();
      this.#drawTrade();
    }
    this.#drawStrength();
    this.#options.onMove?.(this.bounds);
  }

  #tapped(event: MapMouseEvent): void {
    const route = this.#map.queryRenderedFeatures(event.point, { layers: [TRADE_LAYER] })[0];
    const routeId = route?.properties.routeId as string | undefined;
    if (routeId) this.#options.onRouteTap?.(routeId);
    else {
      this.#options.onHexTap?.(latLngToCell(event.lngLat.lat, event.lngLat.lng, FINEST_RESOLUTION));
    }
  }

  #shownResolution(): number {
    const { lat } = this.#map.getCenter();
    return readableResolution(FINEST_RESOLUTION, this.#map.getZoom(), lat, MIN_HEX_EDGE_PIXELS);
  }

  #drawTiles(): void {
    if (!this.#area) return;
    let resolution = this.#shownResolution();
    while (hexCount(padded(this.bounds, TILE_PADDING), resolution) > MAX_TILES) resolution--;
    const isCovered = this.#tiledBounds && containsBounds(this.#tiledBounds, this.bounds);
    if (isCovered && resolution === this.#tiledResolution) return;
    this.#tiledBounds = padded(this.bounds, TILE_PADDING);
    this.#tiledResolution = resolution;
    this.#setData(
      SOURCES.terrain,
      terrainTiles(this.#area, this.#tiledBounds, resolution, this.#tileShape(resolution)),
    );
  }

  #drawStrength(): void {
    if (this.#map.getZoom() < STRENGTH_ZOOM - STRENGTH_FADE_ZOOMS) return;
    this.#setData(
      SOURCES.strength,
      strengthFeatures(
        this.#placedHexes,
        padded(this.bounds, TILE_PADDING),
        this.#fullStrength,
        this.#colorSlots,
        this.#theme.map,
        this.#tileShape(FINEST_RESOLUTION),
      ),
    );
  }

  #tileShape(resolution: number): TileShape {
    const { tileScale, tileRounding } = this.#theme.map.ground;
    const edge = hexEdgePixels(resolution, this.#map.getZoom(), this.#map.getCenter().lat);
    return { scale: tileScale, rounding: edge < MIN_ROUNDED_EDGE_PIXELS ? 0 : tileRounding };
  }

  #drawTerritory(): void {
    const resolution = this.#shownResolution();
    this.#territoryResolution = resolution;
    const { map } = this.#theme;
    this.#colorSlots = assignColorSlots(
      this.#territory,
      map.rivals.colors.length,
      this.#colorSlots,
    );
    this.#setData(
      SOURCES.territory,
      territoryFeatures(this.#territory, resolution, this.#colorSlots, map),
    );
  }

  #drawTrade(): void {
    const resolution = this.#shownResolution();
    this.#setData(
      SOURCES.trade,
      tradeFeatures(this.#trade.routes, resolution, this.#theme.map.trade),
    );
    this.#drawShipments();
  }

  #drawShipments(): void {
    const { routes, shipments } = this.#trade;
    const features = shipments.flatMap((shipment) => {
      const route = routes.find(({ routeId }) => routeId === shipment.routeId);
      const position = route && shipmentPosition(shipment, route, Date.now());
      return position ? [pointFeature(position)] : [];
    });
    this.#setData(SOURCES.shipments, collect(features));
  }

  #drawPlaces(): void {
    this.#setData(SOURCES.places, placeFeatures(this.#places));
  }

  #setData(name: SourceName, data: MapFeatures): void {
    (this.#map.getSource(name) as GeoJSONSource | undefined)?.setData(data);
  }
}
