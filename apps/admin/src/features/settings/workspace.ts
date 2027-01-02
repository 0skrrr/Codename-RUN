import { ApiFailure, call, type Problem } from "../../shared/api.ts";
import { Draft } from "./draft.ts";
import type { SettingsOverview, Value } from "./types.ts";

const STORAGE_KEY = "codename-run-admin-draft";
const CHECK_DELAY_MS = 250;

export class Workspace {
  draft: Draft;
  problems: readonly Problem[] = [];
  readonly #listeners = new Set<() => void>();
  #checkTimer: ReturnType<typeof setTimeout> | undefined;
  #checkNumber = 0;

  constructor(overview: SettingsOverview) {
    this.draft = new Draft(overview, storedChanges());
    this.draft.onChange(() => this.#changed());
    if (this.draft.entries().length > 0) this.#changed();
  }

  static async open(): Promise<Workspace> {
    return new Workspace(await call<SettingsOverview>("GET", "admin/settings"));
  }

  onUpdate(listener: () => void): () => void {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  }

  async publish(note: string): Promise<number> {
    const { draft } = this;
    const publication = { basedOn: draft.overview.revision, note, document: draft.document() };
    try {
      const { revision } = await call<{ revision: number }>("POST", "admin/settings/revisions", publication);
      await this.reload([]);
      return revision;
    } catch (error) {
      if (error instanceof ApiFailure && error.code === "settingsChanged") await this.reload();
      if (error instanceof ApiFailure && error.problems.length > 0) this.#setProblems(error.problems);
      throw error;
    }
  }

  async restore(revision: number): Promise<void> {
    const basedOn = this.draft.overview.revision;
    try {
      await call("POST", `admin/settings/revisions/${revision}/restore`, { basedOn });
    } finally {
      await this.reload();
    }
  }

  async reload(changes: readonly (readonly [string, Value])[] = this.draft.entries()): Promise<void> {
    this.draft = new Draft(await call<SettingsOverview>("GET", "admin/settings"), changes);
    this.draft.onChange(() => this.#changed());
    this.problems = [];
    this.#changed();
  }

  #changed(): void {
    sessionStorage.setItem(STORAGE_KEY, JSON.stringify(this.draft.entries()));
    this.#notify();
    clearTimeout(this.#checkTimer);
    this.#checkTimer = setTimeout(() => void this.#check(), CHECK_DELAY_MS);
  }

  async #check(): Promise<void> {
    const number = ++this.#checkNumber;
    const answer = await call<{ problems: Problem[] }>(
      "POST",
      "admin/settings/check",
      this.draft.document(),
    ).catch(() => null);
    if (answer && number === this.#checkNumber) this.#setProblems(answer.problems);
  }

  #setProblems(problems: readonly Problem[]): void {
    this.problems = problems;
    this.#notify();
  }

  #notify(): void {
    for (const listener of this.#listeners) listener();
  }
}

function storedChanges(): [string, Value][] {
  try {
    const stored: unknown = JSON.parse(sessionStorage.getItem(STORAGE_KEY) ?? "[]");
    return Array.isArray(stored) ? (stored as [string, Value][]) : [];
  } catch {
    return [];
  }
}
