import { type GameArea, openArea } from "../../../../apps/client/src/features/map/board/area.ts";
import type { PackedArea } from "../../../../apps/client/src/features/map/types.ts";
import packedAreaUrl from "../../../../apps/api/map-areas/zlin.json.gz?url";
import type { LngLat } from "../lab/geo.ts";

const GZIP_MAGIC = [0x1f, 0x8b];

export interface LoadedArea {
  area: GameArea;
  roads: LngLat[][];
}

export async function loadZlinArea(): Promise<LoadedArea> {
  const response = await fetch(packedAreaUrl);
  if (!response.ok) throw new Error(`Map area answered ${response.status}`);
  const area = openArea(JSON.parse(await unpackedText(await response.blob())) as PackedArea);
  const roads = area.roads.features.flatMap(({ geometry }) =>
    geometry.type === "LineString" ? [geometry.coordinates as LngLat[]] : [],
  );
  return { area, roads };
}

async function unpackedText(blob: Blob): Promise<string> {
  const start = new Uint8Array(await blob.slice(0, GZIP_MAGIC.length).arrayBuffer());
  const isPacked = GZIP_MAGIC.every((byte, index) => start[index] === byte);
  if (!isPacked) return blob.text();
  return new Response(blob.stream().pipeThrough(new DecompressionStream("gzip"))).text();
}
