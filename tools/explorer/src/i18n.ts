import en from '../../../crates/ufc-ui/web/i18n/en.json';
import ru from '../../../crates/ufc-ui/web/i18n/ru.json';
import zh from '../../../crates/ufc-ui/web/i18n/zh.json';

export type Locale = 'en' | 'ru' | 'zh';

export const LOCALES: readonly Locale[] = ['en', 'ru', 'zh'];

export type Key = keyof typeof en;

type Dictionary = Record<Key, string>;

const dictionaries: Record<Locale, Dictionary> = { en, ru, zh };

export function t(locale: Locale, key: Key): string {
  return dictionaries[locale][key] ?? dictionaries.en[key];
}

export function keysOf(locale: Locale): string[] {
  return Object.keys(dictionaries[locale]).sort();
}
