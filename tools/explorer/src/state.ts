import { createSignal } from 'solid-js';
import type { Locale } from './i18n';

export type Theme = 'dark' | 'light';

export const LOCALES: readonly Locale[] = ['en', 'ru', 'zh'];
export const THEMES: readonly Theme[] = ['dark', 'light'];

const LOCALE_STORAGE = 'ufc-explorer-locale';
const THEME_STORAGE = 'ufc-explorer-theme';

function read<T extends string>(key: string, allowed: readonly T[], fallback: T): T {
  try {
    const value = globalThis.localStorage?.getItem(key);
    return allowed.find((item) => item === value) ?? fallback;
  } catch {
    return fallback;
  }
}

function store(key: string, value: string): void {
  try {
    globalThis.localStorage?.setItem(key, value);
  } catch {
    return;
  }
}

export const [locale, setLocale] = createSignal<Locale>(
  read(LOCALE_STORAGE, LOCALES, 'en'),
);

export const [theme, setTheme] = createSignal<Theme>(
  read(THEME_STORAGE, THEMES, 'dark'),
);

export function persistLocale(next: Locale): void {
  setLocale(next);
  store(LOCALE_STORAGE, next);
}

export function persistTheme(next: Theme): void {
  setTheme(next);
  store(THEME_STORAGE, next);
}
