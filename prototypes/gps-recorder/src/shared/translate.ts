export type Messages = Record<string, string>;
export type MessageValues = Record<string, string | number>;

const PLACEHOLDER = /\{(\w+)\}/g;

export function translate(messages: Messages, key: string, values: MessageValues = {}): string {
  const template = messages[key] ?? key;
  return template.replace(PLACEHOLDER, (placeholder, name: string) => String(values[name] ?? placeholder));
}

export function pickLanguage(locale: string): 'cs' | 'en' {
  return locale.toLowerCase().startsWith('cs') ? 'cs' : 'en';
}
