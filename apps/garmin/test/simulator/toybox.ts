import {
  asDictionary,
  asFunction,
  asNumber,
  asString,
  Decimal,
  Dictionary,
  MonkeyCError,
  StorageFullException,
  type Value,
} from "./values.ts";
import type { WatchHardware } from "./watchHardware.ts";

const SCREEN_SIZE = 416;
const FONT_HEIGHTS: Record<string, number> = {
  FONT_XTINY: 30,
  FONT_TINY: 36,
  FONT_SMALL: 42,
  FONT_MEDIUM: 48,
  FONT_LARGE: 54,
  FONT_NUMBER_MILD: 62,
  FONT_NUMBER_MEDIUM: 84,
};
const CHARACTER_WIDTH_SHARE = 0.5;
const MAX_VALUE_BYTES = 32 * 1024;

export class PositionInfo {
  readonly accuracy: number;
  readonly position: { toDegrees: () => Value[] };
  readonly altitude: Value;
  readonly speed: Value;
  readonly when: Value;

  constructor(latitude: number, longitude: number, accuracy: number, altitude: number | null, speed: number, when: number) {
    this.accuracy = accuracy;
    this.position = { toDegrees: () => [new Decimal(latitude), new Decimal(longitude)] };
    this.altitude = altitude === null ? null : new Decimal(altitude);
    this.speed = new Decimal(speed);
    this.when = { value: () => when };
  }
}

export class MenuItem {
  private readonly label: Value;
  private readonly id: Value;
  private subLabel: Value;

  constructor(label: Value, subLabel: Value, id: Value) {
    this.label = label;
    this.subLabel = subLabel;
    this.id = id;
  }

  getId(): Value {
    return this.id;
  }

  getLabel(): string {
    return asString(this.label);
  }

  getSubLabel(): Value {
    return this.subLabel;
  }

  setSubLabel(subLabel: Value): void {
    this.subLabel = subLabel;
  }
}

export class Menu2 {
  readonly items: MenuItem[] = [];

  addItem(item: Value): void {
    this.items.push(item as MenuItem);
  }
}

export class Confirmation {
  readonly question: string;

  constructor(question: Value) {
    this.question = asString(question);
  }
}

export class DrawContext {
  readonly texts: string[] = [];
  readonly overflowingTexts: string[] = [];

  getWidth = () => SCREEN_SIZE;
  getHeight = () => SCREEN_SIZE;
  getFontHeight = (font: Value) => FONT_HEIGHTS[asString(font)]!;
  getTextWidthInPixels = (text: Value, font: Value) =>
    Math.ceil(asString(text).length * this.getFontHeight(font) * CHARACTER_WIDTH_SHARE);
  setColor = () => null;
  clear = () => null;

  drawText(_x: Value, y: Value, font: Value, text: Value): void {
    const fromCenter = Math.abs(asNumber(y) - SCREEN_SIZE / 2);
    const width = 2 * Math.sqrt(Math.max(0, (SCREEN_SIZE / 2) ** 2 - fromCenter ** 2));
    this.texts.push(asString(text));
    if (this.getTextWidthInPixels(text, font) > width) this.overflowingTexts.push(asString(text));
  }
}

function copyForStorage(value: Value): Value {
  if (Array.isArray(value)) return value.map(copyForStorage);
  if (value instanceof Uint8Array) return value.slice();
  if (value instanceof Dictionary) {
    return new Dictionary([...value.entries].map(([key, entry]) => [copyForStorage(key), copyForStorage(entry)]));
  }
  if (value === null || value instanceof Decimal || ["string", "number", "boolean"].includes(typeof value)) {
    return value;
  }
  throw new MonkeyCError(`${String(value)} cannot be stored`);
}

function storedSize(value: Value): number {
  if (value instanceof Uint8Array) return value.length;
  if (Array.isArray(value)) return value.reduce<number>((size, entry) => size + storedSize(entry), 0);
  if (value instanceof Dictionary) return storedSize([...value.entries].flat());
  return typeof value === "string" ? value.length : 5;
}

function createStorage(hardware: WatchHardware): object {
  const usedBytes = () => [...hardware.storage.values()].reduce<number>((size, value) => size + storedSize(value), 0);
  return {
    getValue: (key: Value) => copyForStorage(hardware.storage.get(asString(key)) ?? null),
    deleteValue: (key: Value) => void hardware.storage.delete(asString(key)),
    setValue: (key: Value, value: Value) => {
      const replaced = hardware.storage.get(asString(key)) ?? null;
      const size = storedSize(value);
      if (size > MAX_VALUE_BYTES) throw new MonkeyCError("Stored values are limited to 32 KB");
      if (usedBytes() - storedSize(replaced) + size > hardware.storageLimitBytes) throw new StorageFullException();
      hardware.storage.set(asString(key), copyForStorage(value));
    },
  };
}

function createCommunications(hardware: WatchHardware): object {
  return {
    HTTP_REQUEST_METHOD_GET: "GET",
    HTTP_REQUEST_METHOD_POST: "POST",
    HTTP_REQUEST_METHOD_PUT: "PUT",
    REQUEST_CONTENT_TYPE_JSON: "application/json",
    HTTP_RESPONSE_CONTENT_TYPE_JSON: "application/json",
    makeWebRequest: (url: Value, parameters: Value, options: Value, callback: Value) => {
      const headers = asDictionary(asDictionary(options).option("headers"));
      hardware.sendRequest({
        method: asString(asDictionary(options).option("method")),
        url: asString(url),
        headers,
        parameters: asDictionary(parameters),
        callback: asFunction(callback),
      });
    },
  };
}

function createWatchUi(hardware: WatchHardware): object {
  return {
    KEY_ENTER: "enter",
    CONFIRM_YES: "yes",
    SLIDE_LEFT: 0,
    SLIDE_RIGHT: 1,
    SLIDE_UP: 2,
    SLIDE_DOWN: 3,
    View: class {},
    BehaviorDelegate: class {},
    Menu2InputDelegate: class {},
    ConfirmationDelegate: class {},
    Menu2,
    MenuItem,
    Confirmation,
    loadResource: (resource: Value) => resource,
    requestUpdate: () => null,
    pushView: (view: Value, delegate: Value) => hardware.pushView(view, delegate),
    popView: () => hardware.popView(),
    switchToView: (view: Value, delegate: Value) => hardware.switchToView(view, delegate),
  };
}

function createTimer(hardware: WatchHardware): new () => object {
  return class {
    start(callback: Value, milliseconds: Value, isRepeating: Value): void {
      hardware.startTimer(this, asFunction(callback), asNumber(milliseconds), isRepeating === true);
    }

    stop(): void {
      hardware.stopTimer(this);
    }
  };
}

function createSession(hardware: WatchHardware): object {
  const record = (event: string) => () => {
    hardware.sessionEvents.push(event);
    return true;
  };
  return { start: record("start"), stop: record("stop"), save: record("save"), discard: record("discard") };
}

export function createToybox(hardware: WatchHardware, strings: Record<string, string>): Record<string, Value> {
  return {
    Activity: {
      SPORT_RUNNING: "running",
      SPORT_CYCLING: "cycling",
      getActivityInfo: () => hardware.activityInfo,
    },
    ActivityRecording: { createSession: () => createSession(hardware) },
    Application: {
      AppBase: class {},
      Properties: { getValue: () => "https://server.test/codename-run" },
      Storage: createStorage(hardware),
    },
    Attention: { TONE_START: 0, TONE_STOP: 1, playTone: () => null, vibrate: () => null, VibeProfile: class {} },
    Background: {
      registerForTemporalEvent: () => void (hardware.isBackgroundEventRegistered = true),
      deleteTemporalEvent: () => void (hardware.isBackgroundEventRegistered = false),
      exit: () => void (hardware.hasBackgroundExited = true),
    },
    Communications: createCommunications(hardware),
    Cryptography: { randomBytes: (size: Value) => new Uint8Array(asNumber(size)).fill(hardware.randomByte) },
    Graphics: {
      COLOR_TRANSPARENT: -1,
      TEXT_JUSTIFY_CENTER: 1,
      TEXT_JUSTIFY_VCENTER: 4,
      ...Object.fromEntries(Object.keys(FONT_HEIGHTS).map((font) => [font, font])),
    },
    Lang: {
      StorageFullException,
      ENDIAN_BIG: "big",
      NUMBER_FORMAT_SINT16: "sint16",
      NUMBER_FORMAT_SINT32: "sint32",
      Method: class {
        constructor(target: Value, symbol: Value) {
          return hardware.methodOf(target, Symbol.keyFor(symbol as symbol)!);
        }
      },
      format: (template: Value, values: Value) =>
        asString(template).replace(/\$(\d+)\$/g, (_, index) => String((values as Value[])[Number(index) - 1])),
    },
    Math: {
      round: (value: Value) => new Decimal(Math.round(asNumber(value))),
      sqrt: (value: Value) => new Decimal(Math.sqrt(asNumber(value))),
      pow: (base: Value, exponent: Value) => new Decimal(asNumber(base) ** asNumber(exponent)),
    },
    Position: {
      LOCATION_CONTINUOUS: "continuous",
      LOCATION_DISABLE: "disable",
      QUALITY_NOT_AVAILABLE: 0,
      QUALITY_LAST_KNOWN: 1,
      QUALITY_POOR: 2,
      QUALITY_USABLE: 3,
      QUALITY_GOOD: 4,
      enableLocationEvents: (type: Value, listener: Value) => {
        hardware.positionListener = type === "continuous" ? asFunction(listener) : null;
      },
    },
    Rez: { Strings: strings },
    StringUtil: {
      REPRESENTATION_BYTE_ARRAY: "bytes",
      REPRESENTATION_STRING_BASE64: "base64",
      REPRESENTATION_STRING_HEX: "hex",
      convertEncodedString: (bytes: Value, options: Value) =>
        Buffer.from(bytes as Uint8Array).toString(
          asString(asDictionary(options).option("toRepresentation")) as BufferEncoding,
        ),
    },
    System: {
      LANGUAGE_CES: "ces",
      UNIT_STATUTE: "statute",
      ServiceDelegate: class {},
      getTimer: () => hardware.milliseconds | 0,
      getDeviceSettings: () => ({ systemLanguage: "eng", distanceUnits: "metric" }),
    },
    Time: {
      Duration: class {},
      now: () => ({ value: () => Math.floor(hardware.epochMilliseconds() / 1000) }),
    },
    Timer: { Timer: createTimer(hardware) },
    WatchUi: createWatchUi(hardware),
  };
}
