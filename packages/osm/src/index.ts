export { parseOsm } from "./parse.ts";
export { buildLayers, layersBoundingBox, type MapLayers } from "./layers.ts";
export { classifyArea, classifyBoundary, classifyLine, LAYER_NAMES, type LayerName } from "./classify.ts";
export { joinIntoRings, isClosedPath } from "./rings.ts";
export type * from "./geojson.ts";
export type * from "./types.ts";
export * from "./area/packArea.ts";
export { COORDINATE_SCALE, ROAD_CLASSES, type PackedRoad, type RoadClass } from "./area/roads.ts";
export { TERRAINS, type Terrain } from "./area/terrain.ts";
