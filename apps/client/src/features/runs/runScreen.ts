import { actionButton, el, setText } from "../../shared/dom.ts";
import { type Fact, factList } from "../../shared/facts.ts";
import { language, t } from "../../shared/i18n.ts";
import type { Signal } from "../../shared/signal.ts";
import type { AppConfig } from "../appConfig/types.ts";
import {
  finishRun,
  liveTrack,
  openBatterySettings,
  pauseRun,
  recordRun,
  runStatus,
} from "./commands.ts";
import { formatDistance, formatDuration, formatPace } from "./format.ts";
import { planPicker } from "./planPicker.ts";
import { runErrorKey, runView } from "./runView.ts";
import type { RunStats, RunStatus, Track } from "./types.ts";

export interface RunScreenOptions {
  readonly container: HTMLElement;
  readonly config: Signal<AppConfig>;
  readonly status: RunStatus;
  readonly onActiveChange: (isActive: boolean) => void;
  readonly onTrack: (track: Track) => void;
  readonly onFinished: () => void;
}

const REFRESH_INTERVAL_MS = 1000;
const TRACK_EVERY_REFRESHES = 3;

export class RunScreen {
  readonly #options: RunScreenOptions;
  readonly #phase = el("p", { id: "run-phase", role: "status" });
  readonly #message = el("p", { id: "run-message", class: "problem", role: "alert" });
  readonly #stats = el("div", { id: "run-stats" });
  readonly #plan: ReturnType<typeof planPicker>;
  readonly #record = this.#button("run-record", "runs.action.start", () => this.#start());
  readonly #pause = this.#button("run-pause", "runs.action.pause", () => this.#act(pauseRun));
  readonly #finish = this.#button("run-finish", "runs.action.finish", () => this.#end());
  readonly #battery = this.#batteryHelp();
  #isActing = false;
  #isRefreshing = false;
  #refreshes = 0;
  #isActive: boolean | undefined;
  #status: RunStatus;

  constructor(options: RunScreenOptions) {
    this.#options = options;
    this.#status = options.status;
    this.#plan = planPicker(options.config);
    const actions = el("div", { class: "run-actions" }, this.#finish, this.#record, this.#pause);
    options.container.append(
      this.#phase,
      this.#stats,
      this.#message,
      this.#battery,
      this.#plan.element,
      actions,
    );
    options.container.hidden = false;
    options.config.subscribe(() => this.#show(this.#status));
    document.addEventListener("visibilitychange", () => void this.#refresh());
    setInterval(() => void this.#refresh(), REFRESH_INTERVAL_MS);
  }

  get isActive(): boolean {
    return this.#isActive ?? false;
  }

  #button(id: string, key: string, onClick: () => void): HTMLButtonElement {
    return actionButton(t(key), onClick, { id });
  }

  #batteryHelp(): HTMLElement {
    const open = actionButton(
      t("runs.battery.open"),
      () => void openBatterySettings().catch((error) => this.#showError(error)),
    );
    return el("div", { class: "stack" }, el("p", {}, t("runs.battery.text")), open);
  }

  #start(): void {
    void this.#act(() => recordRun(this.#status.plan ?? this.#plan.value, notificationTexts()));
  }

  async #end(): Promise<void> {
    if (await this.#act(finishRun)) this.#options.onFinished();
  }

  async #act(action: () => Promise<RunStatus>): Promise<boolean> {
    if (this.#isActing) return false;
    this.#isActing = true;
    this.#message.textContent = "";
    this.#setDisabled(true);
    try {
      this.#show(await action());
      return true;
    } catch (error) {
      this.#showError(error);
      return false;
    } finally {
      this.#setDisabled(false);
      this.#isActing = false;
    }
  }

  async #refresh(): Promise<void> {
    if (this.#isActing || this.#isRefreshing || document.hidden) return;
    this.#isRefreshing = true;
    try {
      const status = await runStatus();
      if (!this.#isActing) this.#show(status);
      const isTrackDue = this.#refreshes++ % TRACK_EVERY_REFRESHES === 0;
      if (this.isActive && isTrackDue) this.#options.onTrack(await liveTrack());
    } catch (error) {
      this.#showError(error);
    } finally {
      this.#isRefreshing = false;
    }
  }

  #show(status: RunStatus): void {
    this.#status = status;
    const view = runView(status);
    const isActive = status.phase !== "idle";
    const { container, config, onActiveChange } = this.#options;
    const isAllowed = isActive || config.value.app.switches.recordingEnabled;
    setText(this.#phase, t(isAllowed ? view.phaseKey : "runs.phase.turnedOff"));
    setText(this.#record, t(view.recordKey));
    container.dataset.phase = status.phase;
    this.#record.hidden = !view.canRecord || !isAllowed;
    this.#pause.hidden = !view.canPause;
    this.#finish.hidden = !view.canFinish;
    this.#battery.hidden = !view.showsBatteryHelp;
    this.#plan.element.hidden = isActive || !isAllowed;
    this.#stats.replaceChildren(
      ...(status.stats ? [factList(statFacts(status.stats), "numbers")] : []),
    );
    if (isActive === this.#isActive) return;
    this.#isActive = isActive;
    onActiveChange(isActive);
  }

  #showError(error: unknown): void {
    setText(this.#message, t(runErrorKey(error)));
  }

  #setDisabled(isDisabled: boolean): void {
    for (const button of [this.#record, this.#pause, this.#finish]) button.disabled = isDisabled;
  }
}

function statFacts(stats: RunStats): Fact[] {
  return [
    [t("runs.stat.distance"), formatDistance(stats.distanceMeters, language)],
    [t("runs.stat.time"), formatDuration(stats.durationMs)],
    [t("runs.stat.currentPace"), formatPace(stats.currentPaceSecondsPerKm)],
    [t("runs.stat.averagePace"), formatPace(stats.averagePaceSecondsPerKm)],
  ];
}

function notificationTexts() {
  return {
    channelName: t("runs.notification.channel"),
    recording: t("runs.notification.recording"),
    paused: t("runs.notification.paused"),
    pauseAction: t("runs.action.pause"),
    resumeAction: t("runs.action.resume"),
  };
}
