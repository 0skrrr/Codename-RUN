import { gridDisk } from "h3-js";
import type { Territory } from "../../../shared/api/types.ts";

export type ColorSlots = ReadonlyMap<number, number>;

export function assignColorSlots(
  territory: Territory,
  colorCount: number,
  previous: ColorSlots = new Map(),
): ColorSlots {
  const rivals = territory.owners.filter(({ owner }) => !owner.isMe).map(({ owner }) => owner.number);
  const slots = new Map<number, number>();
  for (const number of rivals) {
    const slot = previous.get(number);
    if (slot !== undefined && slot < colorCount) slots.set(number, slot);
  }
  if (slots.size === rivals.length) return slots;
  const borders = sharedBorders(territory);
  for (const number of rivals.sort((first, second) => first - second)) {
    if (!slots.has(number)) {
      slots.set(number, leastUsedNearby(number, borders.get(number), slots, colorCount));
    }
  }
  return slots;
}

function leastUsedNearby(
  number: number,
  neighbours: ReadonlyMap<number, number> | undefined,
  slots: ColorSlots,
  colorCount: number,
): number {
  const conflicts = new Array<number>(colorCount).fill(0);
  for (const [neighbour, length] of neighbours ?? []) {
    const slot = slots.get(neighbour);
    if (slot !== undefined) conflicts[slot] = (conflicts[slot] ?? 0) + length;
  }
  const order = conflicts.map((_, offset) => (number + offset) % colorCount);
  return order.reduce((best, slot) =>
    (conflicts[slot] ?? 0) < (conflicts[best] ?? 0) ? slot : best,
  );
}

function sharedBorders(territory: Territory): Map<number, Map<number, number>> {
  const owners = new Map(
    territory.owners.flatMap(({ owner, hexes }) =>
      hexes.map(([cell]): [string, number] => [cell, owner.number]),
    ),
  );
  const borders = new Map<number, Map<number, number>>();
  for (const [cell, owner] of owners) {
    for (const neighbour of gridDisk(cell, 1)) {
      const other = owners.get(neighbour);
      if (other === undefined || other === owner) continue;
      const lengths = borders.get(owner) ?? new Map<number, number>();
      lengths.set(other, (lengths.get(other) ?? 0) + 1);
      borders.set(owner, lengths);
    }
  }
  return borders;
}
