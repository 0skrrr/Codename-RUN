import { gridDisk } from "h3-js";

const MAX_PASSES = 6;

export function absorbIslands(owners: ReadonlyMap<string, number>, minimumHexes: number): Map<string, number> {
  let current = new Map(owners);
  if (minimumHexes <= 1) return current;
  for (let pass = 0; pass < MAX_PASSES; pass++) {
    const { owners: next, hasChanged } = absorbOnce(current, minimumHexes);
    current = next;
    if (!hasChanged) break;
  }
  return current;
}

function absorbOnce(owners: ReadonlyMap<string, number>, minimumHexes: number): { owners: Map<string, number>; hasChanged: boolean } {
  const result = new Map(owners);
  let hasChanged = false;
  const visited = new Set<string>();
  for (const [cell, owner] of owners) {
    if (visited.has(cell)) continue;
    const { cells, surroundings } = connectedArea(owners, cell, owner, visited);
    if (cells.length >= minimumHexes) continue;
    hasChanged = true;
    const absorber = mostCommonOwner(surroundings);
    for (const member of cells) {
      if (absorber === undefined) result.delete(member);
      else result.set(member, absorber);
    }
  }
  return { owners: result, hasChanged };
}

function connectedArea(
  owners: ReadonlyMap<string, number>,
  start: string,
  owner: number,
  visited: Set<string>,
): { cells: string[]; surroundings: Map<number, number> } {
  const cells = [start];
  const surroundings = new Map<number, number>();
  visited.add(start);
  for (const cell of cells) {
    for (const neighbour of gridDisk(cell, 1)) {
      const other = owners.get(neighbour);
      if (other !== undefined && other !== owner) surroundings.set(other, (surroundings.get(other) ?? 0) + 1);
      if (other !== owner || visited.has(neighbour)) continue;
      visited.add(neighbour);
      cells.push(neighbour);
    }
  }
  return { cells, surroundings };
}

function mostCommonOwner(surroundings: ReadonlyMap<number, number>): number | undefined {
  return [...surroundings].sort(([, first], [, second]) => second - first)[0]?.[0];
}
