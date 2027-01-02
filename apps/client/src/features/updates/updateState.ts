import type { AvailableUpdate, Compatibility } from "./statusMessages.ts";

export type ServerState =
  | { readonly step: "checking" }
  | { readonly step: "answered"; readonly compatibility: Compatibility }
  | { readonly step: "failed"; readonly error: unknown };

export type UpdateState =
  | { readonly step: "checking" }
  | { readonly step: "current" }
  | { readonly step: "available"; readonly update: AvailableUpdate }
  | {
      readonly step: "downloading";
      readonly update: AvailableUpdate;
      readonly percent: number | null;
    }
  | { readonly step: "confirming"; readonly update: AvailableUpdate }
  | { readonly step: "installFailed"; readonly update: AvailableUpdate; readonly error: unknown }
  | { readonly step: "failed"; readonly error: unknown };

export interface UpdateStatus {
  readonly server: ServerState;
  readonly update: UpdateState;
}

export interface UpdateCommands {
  readonly checkServer: () => Promise<Compatibility>;
  readonly findUpdate: () => Promise<AvailableUpdate | null>;
  readonly installUpdate: (showPercent: (percent: number) => void) => Promise<void>;
}

type Listener = (status: UpdateStatus) => void;

export class UpdateChecker {
  readonly #commands: UpdateCommands;
  readonly #listeners = new Set<Listener>();
  #status: UpdateStatus = { server: { step: "checking" }, update: { step: "checking" } };
  #runningCheck: Promise<void> | null = null;

  constructor(commands: UpdateCommands) {
    this.#commands = commands;
  }

  get status(): UpdateStatus {
    return this.#status;
  }

  get hasFailed(): boolean {
    return [this.#status.server, this.#status.update].some(
      (state) => state.step === "failed" && state.error !== "notConfigured",
    );
  }

  subscribe(listener: Listener): void {
    this.#listeners.add(listener);
    listener(this.#status);
  }

  check(): Promise<void> {
    this.#runningCheck ??= Promise.all([this.#checkServer(), this.#checkUpdate()]).then(() => {
      this.#runningCheck = null;
    });
    return this.#runningCheck;
  }

  async install(): Promise<void> {
    const { update: state } = this.#status;
    if (!("update" in state) || state.step === "downloading") return;
    const { update } = state;
    this.#set({ update: { step: "downloading", update, percent: null } });
    try {
      await this.#commands.installUpdate((percent) =>
        this.#set({ update: { step: "downloading", update, percent } }),
      );
      this.#set({ update: { step: "confirming", update } });
    } catch (error) {
      this.#set({ update: { step: "installFailed", update, error } });
    }
  }

  async #checkServer(): Promise<void> {
    try {
      const compatibility = await this.#commands.checkServer();
      this.#set({ server: { step: "answered", compatibility } });
    } catch (error) {
      if (this.#status.server.step === "answered" && isUpdateRequired(this.#status)) return;
      this.#set({ server: { step: "failed", error } });
    }
  }

  async #checkUpdate(): Promise<void> {
    if (this.#status.update.step === "downloading") return;
    try {
      const update = await this.#commands.findUpdate();
      this.#setFoundUpdate(update ? { step: "available", update } : { step: "current" });
    } catch (error) {
      if (!("update" in this.#status.update)) this.#setFoundUpdate({ step: "failed", error });
    }
  }

  #setFoundUpdate(update: UpdateState): void {
    if (this.#status.update.step !== "downloading") this.#set({ update });
  }

  #set(change: Partial<UpdateStatus>): void {
    this.#status = { ...this.#status, ...change };
    for (const listener of this.#listeners) listener(this.#status);
  }
}

export function isUpdateRequired({ server }: UpdateStatus): boolean {
  return server.step === "answered" && server.compatibility.status === "updateRequired";
}
