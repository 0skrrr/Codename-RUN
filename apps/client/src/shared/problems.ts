import { t } from "./i18n.ts";

const UNEXPECTED = "unexpected";

export function problemCode(error: unknown): string {
  return typeof error === "string" ? error : UNEXPECTED;
}

export function problemText(error: unknown): string {
  const key = `problem.${problemCode(error)}`;
  const text = t(key);
  return text === key ? t(`problem.${UNEXPECTED}`) : text;
}
