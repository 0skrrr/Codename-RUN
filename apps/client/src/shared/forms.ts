import { attempt } from "./connection.ts";
import { el } from "./dom.ts";

interface FieldOptions {
  readonly name: string;
  readonly label: string;
  readonly hint?: string;
  readonly attributes?: Readonly<Record<string, string | boolean | null>>;
}

interface FormOptions {
  readonly fields: readonly HTMLElement[];
  readonly submitText: string;
  readonly isDanger?: boolean;
  readonly onSubmit: (values: Readonly<Record<string, string>>) => Promise<void>;
}

export const NAME_RULES = {
  autocomplete: "username",
  minlength: "3",
  maxlength: "20",
  required: true,
  autocapitalize: "none",
  spellcheck: "false",
} as const;
const MIN_PASSWORD_LENGTH = "10";
const MAX_PASSWORD_LENGTH = "128";

export function field({ name, label, hint, attributes = {} }: FieldOptions): HTMLElement {
  const hintId = hint ? `hint-${name}` : null;
  return el(
    "label",
    { class: "field" },
    el("span", {}, label),
    el("input", { name, "aria-describedby": hintId, ...attributes }),
    hint ? el("small", { id: hintId }, hint) : null,
  );
}

export function passwordField(options: Omit<FieldOptions, "attributes">, isNew: boolean) {
  const attributes = {
    type: "password",
    required: true,
    autocomplete: isNew ? "new-password" : "current-password",
    maxlength: MAX_PASSWORD_LENGTH,
    minlength: isNew ? MIN_PASSWORD_LENGTH : null,
  };
  return field({ ...options, attributes });
}

export function form({ fields, submitText, isDanger, onSubmit }: FormOptions): HTMLFormElement {
  const message = el("p", { class: "problem", role: "alert" });
  const button = el("button", { type: "submit", class: isDanger ? "danger" : "primary" }, submitText);
  const element = el("form", {}, ...fields, message, button);
  element.addEventListener("submit", (event) => {
    event.preventDefault();
    const entries = [...new FormData(element)].map(([name, value]) => [name, String(value)]);
    void attempt(button, message, () => onSubmit(Object.fromEntries(entries)));
  });
  return element;
}
