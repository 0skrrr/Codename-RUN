import { type Dictionary, MonkeyCError, type NativeFunction, type Value } from "./values.ts";

const STARTED_AT_MS = 1_798_700_000_000;
const DEFAULT_STORAGE_LIMIT_BYTES = 128 * 1024;

export interface WebRequest {
  method: string;
  url: string;
  headers: Dictionary;
  parameters: Dictionary;
  callback: NativeFunction;
}

interface RunningTimer {
  callback: NativeFunction;
  dueAt: number;
  interval: number;
  isRepeating: boolean;
}

export interface Screen {
  view: Value;
  delegate: Value;
}

export interface ScreenEvents {
  onShow: (view: Value) => void;
  onHide: (view: Value) => void;
}

export class WatchHardware {
  readonly storage = new Map<string, Value>();
  readonly requests: WebRequest[] = [];
  readonly sessionEvents: string[] = [];
  readonly screens: Screen[] = [];
  storageLimitBytes = DEFAULT_STORAGE_LIMIT_BYTES;
  milliseconds = 2 ** 31 - 5000;
  randomByte = 1;
  positionListener: NativeFunction | null = null;
  activityInfo: Record<string, Value> | null = null;
  isBackgroundEventRegistered = false;
  hasBackgroundExited = false;
  methodOf: (target: Value, name: string) => NativeFunction = () => {
    throw new MonkeyCError("The app is not loaded");
  };
  screenEvents: ScreenEvents = { onShow: () => {}, onHide: () => {} };
  private readonly timers = new Map<object, RunningTimer>();
  private readonly bootedAt = this.milliseconds;

  epochMilliseconds(): number {
    return STARTED_AT_MS + this.milliseconds - this.bootedAt;
  }

  sendRequest(request: WebRequest): void {
    this.requests.push(request);
  }

  startTimer(timer: object, callback: NativeFunction, interval: number, isRepeating: boolean): void {
    this.timers.set(timer, { callback, dueAt: this.milliseconds + interval, interval, isRepeating });
  }

  stopTimer(timer: object): void {
    this.timers.delete(timer);
  }

  passTime(milliseconds: number): void {
    this.milliseconds += milliseconds;
    for (const [timer, running] of [...this.timers]) {
      if (running.dueAt > this.milliseconds || !this.timers.has(timer)) continue;
      if (running.isRepeating) running.dueAt = this.milliseconds + running.interval;
      else this.timers.delete(timer);
      running.callback();
    }
  }

  restart(): void {
    this.timers.clear();
    this.requests.length = 0;
    this.screens.length = 0;
    this.positionListener = null;
  }

  pushView(view: Value, delegate: Value): void {
    this.hideTop();
    this.screens.push({ view, delegate });
    this.showTop();
  }

  popView(): void {
    this.hideTop();
    this.screens.pop();
    this.showTop();
  }

  switchToView(view: Value, delegate: Value): void {
    this.hideTop();
    this.screens.pop();
    this.screens.push({ view, delegate });
    this.showTop();
  }

  private hideTop(): void {
    const top = this.screens.at(-1);
    if (top) this.screenEvents.onHide(top.view);
  }

  private showTop(): void {
    const top = this.screens.at(-1);
    if (top) this.screenEvents.onShow(top.view);
  }
}
