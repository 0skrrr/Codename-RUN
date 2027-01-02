import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import monkeyC, { type mctree } from "@markw65/prettier-plugin-monkeyc";
import { Interpreter } from "./interpreter.ts";
import { Confirmation, createToybox, DrawContext, Menu2, PositionInfo } from "./toybox.ts";
import { asFunction, Decimal, fromJson, toJson, type Value } from "./values.ts";
import { WatchHardware, type WebRequest } from "./watchHardware.ts";

const APP_FOLDER = join(import.meta.dirname, "../..");
const STRING_RESOURCE = /<string id="(\w+)">([^<]*)<\/string>/g;
const MILLISECONDS_PER_SECOND = 1000;
const GOOD_QUALITY = 4;

export interface ServerRequest {
  method: string;
  path: string;
  token: string | undefined;
  client: string | undefined;
  content: Record<string, unknown>;
}

export interface ServerAnswer {
  status: number;
  content?: unknown;
}

export interface GpsPoint {
  latitude: number;
  longitude: number;
  quality?: number;
  altitude?: number | null;
  speed?: number;
  cadence?: number | null;
}

export const sourceFiles = globSync("source/**/*.mc", { cwd: APP_FOLDER }).sort();
export const readAppFile = (path: string) => readFileSync(join(APP_FOLDER, path), "utf8");
const programs = sourceFiles.map(
  (path) => monkeyC.parsers["monkeyc"]!.parse(readAppFile(path), {} as never) as mctree.Program,
);

export const TEST_APP_VERSION = "0.0.1";

export function readStrings(folder: string): Record<string, string> {
  const xml = readAppFile(`${folder}/strings/strings.xml`);
  return Object.fromEntries(
    [...xml.matchAll(STRING_RESOURCE)].map(([, id, text]) => [id!, text!.replaceAll("\\n", "\n")]),
  );
}

export class Watch {
  readonly hardware = new WatchHardware();
  readonly strings = { ...readStrings("resources"), AppVersion: TEST_APP_VERSION };
  private interpreter!: Interpreter;
  private app: Value = null;

  open(): void {
    this.load();
    this.app = this.interpreter.create("CodenameRunApp");
    const [view, delegate] = this.interpreter.call(this.app, "getInitialView") as Value[];
    this.hardware.pushView(view!, delegate!);
  }

  close(): void {
    this.interpreter.call(this.app, "onStop", null);
    this.hardware.restart();
  }

  crash(): void {
    this.hardware.restart();
  }

  runInBackground(answer: (request: ServerRequest) => ServerAnswer): void {
    this.load();
    this.interpreter.isInBackground = true;
    this.hardware.hasBackgroundExited = false;
    const app = this.interpreter.create("CodenameRunApp");
    const [service] = this.interpreter.call(app, "getServiceDelegate") as Value[];
    this.interpreter.call(service!, "onTemporalEvent");
    this.answerAll(answer);
  }

  move(point: GpsPoint, seconds = 1): void {
    this.hardware.passTime(seconds * MILLISECONDS_PER_SECOND);
    const { latitude, longitude, quality = GOOD_QUALITY, altitude = 230, speed = 3, cadence = 172 } = point;
    this.hardware.activityInfo = {
      currentCadence: cadence,
      currentSpeed: new Decimal(speed),
      elapsedDistance: new Decimal(1234.5),
      timerTime: 754_000,
    };
    const gpsSeconds = Math.floor(this.hardware.epochMilliseconds() / MILLISECONDS_PER_SECOND);
    this.hardware.positionListener?.(
      new PositionInfo(latitude, longitude, quality, altitude, speed, gpsSeconds),
    );
  }

  pressStart(): void {
    const { delegate } = this.topScreen();
    const handler = this.interpreter.responds(delegate, "onKey") ? "onKey" : "onSelect";
    const values: Value[] = handler === "onKey" ? [{ getKey: () => "enter" }] : [];
    this.interpreter.call(delegate, handler, ...values);
  }

  openMenu(): void {
    this.interpreter.call(this.topScreen().delegate, "onMenu");
  }

  choose(label: string): void {
    const { view, delegate } = this.topScreen();
    if (!(view instanceof Menu2)) throw new Error("No menu is open");
    const item = view.items.find((entry) => entry.getLabel() === label);
    if (!item) throw new Error(`No menu item ${label}, only ${view.items.map((entry) => entry.getLabel()).join(", ")}`);
    this.interpreter.call(delegate, "onSelect", item);
  }

  confirm(): void {
    const { view, delegate } = this.topScreen();
    if (!(view instanceof Confirmation)) throw new Error("No question is open");
    this.interpreter.call(delegate, "onResponse", "yes");
    this.hardware.popView();
  }

  goBack(): void {
    const { view, delegate } = this.topScreen();
    const isHandled =
      !(view instanceof Menu2) &&
      this.interpreter.responds(delegate, "onBack") &&
      this.interpreter.call(delegate, "onBack") === true;
    if (!isHandled) this.hardware.popView();
  }

  texts(): string[] {
    const { view } = this.topScreen();
    if (view instanceof Menu2) return view.items.map((item) => item.getLabel());
    if (view instanceof Confirmation) return [view.question];
    return this.draw().texts;
  }

  draw(): DrawContext {
    const drawContext = new DrawContext();
    this.interpreter.call(this.topScreen().view, "onUpdate", drawContext);
    return drawContext;
  }

  answerNext(answer: (request: ServerRequest) => ServerAnswer): ServerRequest {
    const webRequest = this.hardware.requests.shift();
    if (!webRequest) throw new Error("The watch sent nothing");
    const request = readRequest(webRequest);
    const { status, content } = answer(request);
    webRequest.callback(status, content === undefined ? null : fromJson(content));
    return request;
  }

  answerAll(answer: (request: ServerRequest) => ServerAnswer): ServerRequest[] {
    const requests: ServerRequest[] = [];
    while (this.hardware.requests.length > 0) requests.push(this.answerNext(answer));
    return requests;
  }

  private load(): void {
    const interpreter = new Interpreter(programs, createToybox(this.hardware, this.strings));
    const callIfDefined = (view: Value, name: string) => {
      if (interpreter.responds(view, name)) interpreter.call(view, name);
    };
    this.interpreter = interpreter;
    this.hardware.methodOf = (target, name) => asFunction((...values) => interpreter.call(target, name, ...values));
    this.hardware.screenEvents = {
      onShow: (view) => callIfDefined(view, "onShow"),
      onHide: (view) => callIfDefined(view, "onHide"),
    };
  }

  private topScreen() {
    const top = this.hardware.screens.at(-1);
    if (!top) throw new Error("The app is closed");
    return top;
  }
}

function readRequest({ method, url, headers, parameters }: WebRequest): ServerRequest {
  const sentHeaders = toJson(headers) as Record<string, string>;
  return {
    method,
    path: url.replace("https://server.test/codename-run", ""),
    token: sentHeaders["Authorization"]?.replace("Bearer ", ""),
    client: sentHeaders["x-codename-run-client"],
    content: toJson(parameters) as Record<string, unknown>,
  };
}
