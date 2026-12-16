import { For, type JSX } from 'solid-js';
import { LOCALES, t, type Locale } from '../i18n';
import { locale, persistLocale, persistTheme, theme, THEMES, type Theme } from '../state';

export function Controls(): JSX.Element {
  return (
    <div class="controls">
      <label class="control">
        <span>{t(locale(), 'settings.language')}</span>
        <select
          aria-label={t(locale(), 'settings.language')}
          value={locale()}
          onChange={(event) => persistLocale(event.currentTarget.value as Locale)}
        >
          <For each={LOCALES}>
            {(item) => <option value={item}>{item}</option>}
          </For>
        </select>
      </label>
      <label class="control">
        <span>{t(locale(), 'settings.theme')}</span>
        <select
          aria-label={t(locale(), 'settings.theme')}
          value={theme()}
          onChange={(event) => persistTheme(event.currentTarget.value as Theme)}
        >
          <For each={THEMES}>
            {(item) => (
              <option value={item}>
                {t(locale(), item === 'dark' ? 'settings.theme-dark' : 'settings.theme-light')}
              </option>
            )}
          </For>
        </select>
      </label>
    </div>
  );
}
