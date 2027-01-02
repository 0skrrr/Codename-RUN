import { asNumber, asString, Decimal, Dictionary, MonkeyCError, type NativeFunction, type Value } from "./values.ts";

type Methods<T> = Record<string, (self: T, ...values: Value[]) => Value>;

const NUMBER_WRITERS: Record<string, (view: DataView, offset: number, value: number) => void> = {
  sint16: (view, offset, value) => view.setInt16(offset, checked(value, 16)),
  sint32: (view, offset, value) => view.setInt32(offset, checked(value, 32)),
};

function checked(value: number, bits: number): number {
  const limit = 2 ** (bits - 1);
  if (!Number.isInteger(value) || value < -limit || value >= limit) {
    throw new MonkeyCError(`${value} does not fit in ${bits} bits`);
  }
  return value;
}

function rounded(value: number): number {
  return Math.trunc(value) | 0;
}

function sameValue(first: Value, second: Value): boolean {
  return first === second;
}

const numberMethods: Methods<number> = {
  abs: (self) => Math.abs(self),
  equals: sameValue,
  format: (self, pattern) => formatNumber(self, asString(pattern!)),
  toNumber: (self: number) => self,
  toString: (self: number) => String(self),
};

const decimalMethods: Methods<Decimal> = {
  abs: (self) => new Decimal(Math.abs(self.value)),
  format: (self, pattern) => formatNumber(self.value, asString(pattern!)),
  toNumber: (self) => rounded(self.value),
};

const stringMethods: Methods<string> = {
  equals: sameValue,
  find: (self, part) => (self.includes(asString(part!)) ? self.indexOf(asString(part!)) : null),
  length: (self) => self.length,
  substring: (self, start, end) => self.slice(asNumber(start!), asNumber(end!)),
  toNumberWithBase: (self, base) => {
    const parsed = Number.parseInt(self, asNumber(base!));
    return Number.isNaN(parsed) ? null : parsed;
  },
  toString: (self: string) => self,
};

const arrayMethods: Methods<Value[]> = {
  add: (self, value) => {
    self.push(value!);
    return self;
  },
  size: (self) => self.length,
};

const byteArrayMethods: Methods<Uint8Array> = {
  size: (self) => self.length,
  slice: (self, start, end) => self.slice(asNumber(start!), asNumber(end!)),
  encodeNumber: (self, value, format, options) => {
    const write = NUMBER_WRITERS[asString(format!)];
    const offset = asNumber((options as Dictionary).option("offset"));
    write!(new DataView(self.buffer, self.byteOffset, self.length), offset, asNumber(value!));
    return self;
  },
};

const dictionaryMethods: Methods<Dictionary> = {
  hasKey: (self, key) => self.entries.has(key!),
  put: (self, key, value) => {
    self.entries.set(key!, value!);
    return null;
  },
};

const functionMethods: Methods<NativeFunction> = {
  invoke: (self, ...values) => self(...values),
};

function methodsOf(value: Value): Methods<never> | undefined {
  if (typeof value === "number") return numberMethods;
  if (typeof value === "string") return stringMethods;
  if (typeof value === "function") return functionMethods;
  if (value instanceof Decimal) return decimalMethods;
  if (value instanceof Uint8Array) return byteArrayMethods;
  if (value instanceof Dictionary) return dictionaryMethods;
  if (Array.isArray(value)) return arrayMethods;
  return undefined;
}

export function builtInMethod(self: Value, name: string): NativeFunction | undefined {
  const method = methodsOf(self)?.[name];
  return method && ((...values) => method(self as never, ...values));
}

function formatNumber(value: number, pattern: string): string {
  const [, zeroPaddedWidth, decimals] = /^%(?:0(\d+))?(?:\.(\d+))?[df]$/.exec(pattern) ?? [];
  const digits = decimals === undefined ? String(value) : value.toFixed(Number(decimals));
  return digits.padStart(Number(zeroPaddedWidth ?? 0), "0");
}
