# UFC Explorer (web-SPA)

Скелет explorer'а UltraFasterCoin on Vite + SolidJS + TypeScript (P0-14,
ADR-0013). Данных пока нет: каждый экран показывает явное `unavailable` из
`common.unavailable`, никаких фиктивных значений (инвариант #29).

## Запуск

```text
npm ci
npm run dev        # dev-сервер
npm run build      # tsc --noEmit + vite build
npm test           # vitest: роуты, i18n, typed stubs, границы стилей
npm run axe        # axe-core в headless Chromium (нужен npm run build)
```

Для `npm run axe` требуется Chromium: `npx playwright install chromium`
(в CI — `npx playwright install --with-deps chromium`). Скрипт
`scripts/axe.mjs` открывает все 5 роутов в двух темах и падает при наличии
критических нарушений.

## Единый источник стилей и строк

- `src/styles.css` импортирует сгенерированный
  `../../crates/ufc-ui/web/tokens.css` — только `var(--ufc-*)`, темы через
  `[data-theme]`. Ручные правки сгенерированного CSS запрещены.
- `src/i18n.ts` импортирует сгенерированные
  `../../crates/ufc-ui/web/i18n/{en,ru,zh}.json`; переключатель локали в
  шапке. Паритет ключей и nonzero-переводы проверяются тестом `i18n`.

## Роуты

`/` (обзор раундов), `/round/:id`, `/certs`, `/batches`, `/tx/:id`.

## DataSource

`src/data/DataSource.ts` — типизированный слой с честной заглушкой: каждый
метод возвращает `Err(NotImplemented { feature, issue: 'UFC-177' })`.
Компоненты не содержат данных и не исправляются при подключении `ufc-api` —
заменяется только реализация `DataSource`.
