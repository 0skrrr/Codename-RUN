export type Random = () => number;

const INCREMENT = 0x6d2b79f5;
const RANGE = 2 ** 32;

export function seededRandom(seed: number): Random {
  let state = seed;
  return () => {
    state = (state + INCREMENT) | 0;
    let value = Math.imul(state ^ (state >>> 15), 1 | state);
    value = (value + Math.imul(value ^ (value >>> 7), 61 | value)) ^ value;
    return ((value ^ (value >>> 14)) >>> 0) / RANGE;
  };
}
