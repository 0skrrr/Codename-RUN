export class Decimal {
  readonly value: number;

  constructor(value: number) {
    this.value = value;
  }

  toString(): string {
    return String(this.value);
  }
}

export class Dictionary {
  readonly entries: Map<Value, Value>;

  constructor(entries: Iterable<readonly [Value, Value]> = []) {
    this.entries = new Map(entries);
  }

  get(key: Value): Value {
    return this.entries.get(key) ?? null;
  }

  option(name: string): Value {
    return this.get(Symbol.for(name));
  }
}

export type NativeFunction = (...values: Value[]) => Value;
export type Value =
  | null
  | boolean
  | number
  | string
  | symbol
  | Decimal
  | Dictionary
  | Uint8Array
  | Value[]
  | NativeFunction
  | object;

export class MonkeyCError extends Error {}

export class StorageFullException extends MonkeyCError {}

export function asNumber(value: Value): number {
  if (typeof value === "number") return value;
  if (value instanceof Decimal) return value.value;
  throw new MonkeyCError(`Expected a number, got ${String(value)}`);
}

export function asString(value: Value): string {
  if (typeof value !== "string") throw new MonkeyCError(`Expected a string, got ${String(value)}`);
  return value;
}

export function asFunction(value: Value): NativeFunction {
  if (typeof value !== "function") throw new MonkeyCError("Expected a method");
  return value as NativeFunction;
}

export function asDictionary(value: Value): Dictionary {
  if (!(value instanceof Dictionary)) throw new MonkeyCError("Expected a dictionary");
  return value;
}

export function toJson(value: Value): unknown {
  if (value instanceof Decimal) return value.value;
  if (Array.isArray(value)) return value.map(toJson);
  if (value instanceof Dictionary) {
    return Object.fromEntries([...value.entries].map(([key, entry]) => [asString(key), toJson(entry)]));
  }
  if (value === null || ["string", "number", "boolean"].includes(typeof value)) return value;
  throw new MonkeyCError(`${String(value)} cannot be sent as JSON`);
}

export function fromJson(json: unknown): Value {
  if (typeof json === "number") return Number.isInteger(json) ? json : new Decimal(json);
  if (Array.isArray(json)) return json.map(fromJson);
  if (typeof json === "object" && json !== null) {
    return new Dictionary(Object.entries(json).map(([key, entry]) => [key, fromJson(entry)] as const));
  }
  return json as Value;
}
