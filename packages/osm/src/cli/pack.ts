import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { constants, gzipSync } from "node:zlib";
import type { LayerName } from "../classify.ts";
import type { FeatureCollection } from "../geojson.ts";
import { packArea } from "../area/packArea.ts";

const BYTES_PER_KILOBYTE = 1024;

const [inputDirectory, outputPath] = process.argv.slice(2);
if (!inputDirectory || !outputPath) {
  process.stderr.write("Usage: node src/cli/pack.ts <geojson-directory> <output.json.gz>\n");
  process.exit(1);
}

const area = packArea({
  roads: await readLayer("roads"),
  landcover: await readLayer("landcover"),
  water: await readLayer("water"),
  waterways: await readLayer("waterways"),
  buildings: await readLayer("buildings"),
});
const packed = gzipSync(JSON.stringify(area), { level: constants.Z_BEST_COMPRESSION });
await writeFile(outputPath, packed);
process.stdout.write(
  `Packed ${area.roads.length} roads and ${Object.keys(area.terrain).length} terrain blocks into ${Math.round(packed.length / BYTES_PER_KILOBYTE)} KB\n`,
);

async function readLayer(name: LayerName): Promise<FeatureCollection> {
  const text = await readFile(join(inputDirectory as string, `${name}.geojson`), "utf8");
  return JSON.parse(text) as FeatureCollection;
}
