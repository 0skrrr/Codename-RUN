import type { DataLayerName } from "../dataset.ts";
import { createTerrainIndex, type GeoCollection, type TerrainIndex } from "./terrain.ts";

export type LayerUrls = Partial<Record<DataLayerName, string>>;

export async function loadTerrainIndex(urls: LayerUrls): Promise<TerrainIndex> {
  const [landcover, water, waterways, buildings] = await Promise.all([
    loadCollection(urls.landcover),
    loadCollection(urls.water),
    loadCollection(urls.waterways),
    loadCollection(urls.buildings),
  ]);
  return createTerrainIndex({ landcover, water, waterways, buildings });
}

async function loadCollection(url: string | undefined): Promise<GeoCollection> {
  if (!url) return {};
  try {
    const response = await fetch(url);
    return response.ok ? ((await response.json()) as GeoCollection) : {};
  } catch {
    return {};
  }
}
