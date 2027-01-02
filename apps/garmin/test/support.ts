import { type GpsPoint, type ServerAnswer, type ServerRequest, Watch } from "./simulator/watch.ts";

export const TOKEN = "watch-token";
export const PLAYER = "Oskar";
const START: GpsPoint = { latitude: 49.226412, longitude: 17.667101 };
const STEP_DEGREES = 0.00003;

const COUNTED_RESULT = {
  status: "counted",
  reason: null,
  distanceMeters: 1234.5,
  countedDistanceMeters: 1234.5,
  claimedHexes: 10,
  loopHexes: 5,
  takenHexes: 2,
  strengthenedHexes: 3,
  weakenedHexes: 4,
  tradeRouteId: null,
};

export class TestServer {
  readonly requests: ServerRequest[] = [];
  result: Record<string, unknown> = COUNTED_RESULT;
  settings: Record<string, unknown> | null = null;
  failures: ServerAnswer[] = [];

  readonly answer = (request: ServerRequest): ServerAnswer => {
    this.requests.push(request);
    if (request.path === "/v1/app-config/watch") return this.settings ? ok(this.settings) : { status: 404 };
    if (request.path === "/v1/watch-links") {
      return { status: 201, content: { code: "K7PM2QX", linkSecret: "secret", expiresInSeconds: 600 } };
    }
    const failure = this.failures.shift();
    if (failure) return failure;
    if (request.path === "/v1/watch-links/claim") return ok({ token: TOKEN, playerName: PLAYER });
    if (request.path.endsWith("/result")) return ok(this.result);
    return ok({});
  };

  paths(): string[] {
    return this.requests.map(({ method, path }) => `${method} ${path.replace(/[0-9a-f-]{36}/, "{id}")}`);
  }

  uploads(): ServerRequest[] {
    return this.requests.filter(({ path }) => path.startsWith("/v1/watch/runs/"));
  }
}

function ok(content: unknown): ServerAnswer {
  return { status: 200, content };
}

export function openWatch(server = new TestServer()): { watch: Watch; server: TestServer } {
  const watch = new Watch();
  watch.open();
  watch.answerAll(server.answer);
  return { watch, server };
}

export function link(watch: Watch, server: TestServer): void {
  watch.openMenu();
  watch.choose("Link watch");
  watch.answerAll(server.answer);
  watch.hardware.passTime(4000);
  watch.answerAll(server.answer);
  watch.pressStart();
  watch.answerAll(server.answer);
}

export function openLinkedWatch(): { watch: Watch; server: TestServer } {
  const opened = openWatch();
  link(opened.watch, opened.server);
  opened.server.requests.length = 0;
  return opened;
}

export function pointAfter(steps: number, changes: Partial<GpsPoint> = {}): GpsPoint {
  return { ...START, longitude: START.longitude + steps * STEP_DEGREES, ...changes };
}

export function move(watch: Watch, points: number, secondsBetween = 1): void {
  for (let step = 0; step < points; step++) watch.move(pointAfter(step), secondsBetween);
}

export function recordRun(watch: Watch, points: number): void {
  watch.pressStart();
  move(watch, points);
  watch.pressStart();
  watch.choose("Finish");
}
