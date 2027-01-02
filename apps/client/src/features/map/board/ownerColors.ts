import { gridDisk } from "h3-js";
import type { OwnedHex, Territory } from "../types.ts";

export type ColorSlots = ReadonlyMap<string, number>;

const HASH_MULTIPLIER = 31;

export function assignColorSlots(
  territory: Territory,
  colorCount: number,
  previous: ColorSlots = new Map(),
): ColorSlots {
  const rivals = territory.owners.filter(({ isYou }) => !isYou).map(({ id }) => id);
  const slots = new Map<string, number>();
  for (const id of rivals) {
    const slot = previous.get(id);
    if (slot !== undefined && slot < colorCount) slots.set(id, slot);
  }
  const borders = sharedBorders(territory.hexes);
  for (const id of rivals.sort()) {
    if (!slots.has(id)) slots.set(id, leastUsedNearby(id, borders.get(id), slots, colorCount));
  }
  return slots;
}

function leastUsedNearby(
  id: string,
  neighbours: ReadonlyMap<string, number> | undefined,
  slots: ColorSlots,
  colorCount: number,
): number {
  const conflicts = new Array<number>(colorCount).fill(0);
  for (const [neighbour, length] of neighbours ?? []) {
    const slot = slots.get(neighbour);
    if (slot !== undefined) conflicts[slot] = (conflicts[slot] ?? 0) + length;
  }
  const preferred = hash(id) % colorCount;
  const order = conflicts.map((_, offset) => (preferred + offset) % colorCount);
  return order.reduce((best, slot) =>
    (conflicts[slot] ?? 0) < (conflicts[best] ?? 0) ? slot : best,
  );
}

function sharedBorders(hexes: readonly OwnedHex[]): Map<string, Map<string, number>> {
  const owners = new Map(hexes.map(({ cell, ownerId }) => [cell, ownerId]));
  const borders = new Map<string, Map<string, number>>();
  for (const [cell, owner] of owners) {
    for (const neighbour of gridDisk(cell, 1)) {
      const other = owners.get(neighbour);
      if (other === undefined || other === owner) continue;
      const lengths = borders.get(owner) ?? new Map<string, number>();
      lengths.set(other, (lengths.get(other) ?? 0) + 1);
      borders.set(owner, lengths);
    }
  }
  return borders;
}

function hash(text: string): number {
  let value = 0;
  for (const character of text) {
    value = (value * HASH_MULTIPLIER + (character.codePointAt(0) ?? 0)) >>> 0;
  }
  return value;
}
