import cs from '../../../../locales/cs.json';
import en from '../../../../locales/en.json';
import { pickLanguage, translate } from './translate.ts';
import type { Messages, MessageValues } from './translate.ts';

const messagesByLanguage: Record<'cs' | 'en', Messages> = { cs, en };

export const locale = Intl.DateTimeFormat().resolvedOptions().locale;

const messages = messagesByLanguage[pickLanguage(locale)];

export function t(key: string, values?: MessageValues): string {
  return translate(messages, key, values);
}
