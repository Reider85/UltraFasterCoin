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
npm run screenshots # golden-скриншоты /tx/inspect в двух темах (нужен npm run build)
```

Для `npm run axe` требуется Chromium: `npx playwright install chromium`
(в CI — `npx playwright install --with-deps chromium`). Скрипт
`scripts/axe.mjs` открывает все 6 роутов в двух темах (12 аудитов) и падает при
наличии критических нарушений. `scripts/screenshots.mjs` снимает `/tx/inspect`
(пустая форма и декодированный golden-tx) в двух темах, проверяет PNG 1280×900 и
сверяет SHA-256 с `tests/golden/screenshots.json`. Каноническая платформа —
`linux` на закреплённом раннере `ubuntu-26.04` (как и egui-goldens в
`crates/ufc-ui/tests/golden/screenshots.json`), чтобы смена `-latest` образа
не меняла растеризацию; в CI-джобе `web` шаг `npm run screenshots` выполняется с
`UFC_WEB_GOLDEN=1` и при отсутствии блока `platforms.linux` или расхождении хотя
бы одного хэша падает (без деградации до структурной проверки). Обновление
канонических goldens — только на `ubuntu-26.04`:
`UFC_WEB_GOLDEN=1 UPDATE_WEB_SCREENSHOTS=1 npm run screenshots` (скриншоты в
`docs/ui/screenshots/web/`). На остальных ОС `win32` остаётся вторичным блоком:
сравнение по своему хэшу при наличии, иначе только структурная проверка
(шрифты системные, поэтому пиксели платформозависимы); снимки канонического
раннера загружаются артефактом из CI-джоба `web`. Оба шага (axe + screenshots)
входят в CI-джоб `web`.

## Единый источник стилей и строк

- `src/styles.css` импортирует сгенерированный
  `../../crates/ufc-ui/web/tokens.css` — только `var(--ufc-*)`, темы через
  `[data-theme]`. Ручные правки сгенерированного CSS запрещены.
- `src/i18n.ts` импортирует сгенерированные
  `../../crates/ufc-ui/web/i18n/{en,ru,zh}.json`; переключатель локали в
  шапке. Паритет ключей и nonzero-переводы проверяются тестом `i18n`.
- `src/components/StateView.tsx` — единый компонент состояний `loading`,
  `error` (с retry), `empty`, `unavailable` (P1-15/UFC-182).
- `src/format.ts` — locale-aware числа/даты через `Intl.NumberFormat` /
  `Intl.DateTimeFormat` (UTC); паритет с desktop-форматтером `ufc-ui/format.rs`.

## Роуты

`/` (обзор раундов), `/round/:id`, `/certs`, `/batches`, `/tx/:id`,
`/tx/inspect` (offline-инспектор канонических байт транзакции, P1-14/UFC-181).

## Инспектор транзакций (`/tx/inspect`)

Ввод hex (или загрузка файла) → декодирование в структуру (`format_version`,
`chain_id`, `tx_type`, `nonce`, `sender_pubkey`, payload по типу, `signature`)
и `txid = blake3(canonical)`. TS-кодек `src/data/txCodec.ts` повторяет
`ufc-core/serialize.rs` и `ufc-core/tx_types.rs`; `blake3` — из audited
`@noble/hashes` (без hand-written crypto). vitest-тест `tests/tx_codec.test.ts`
переиспользует golden-векторы `crates/ufc-core/tests/golden/{serialization,
tx_types}.json` и `crates/ufc-ui/tests/golden/tx_builder.json`: одинаковые байты
→ одинаковая структура и `txid`, расхождение ломает CI-джоб `web`.

Проверка secp256k1 в браузере на Stage 1 не реализована:
`verifySignatureInWeb()` возвращает типизированную `NotImplemented { feature:
'verify in web', issue: 'UFC-181' }`, а UI показывает `common.unavailable`
(инвариант #29). Битые байты/версия/переполнение длины дают типизированную
ошибку из i18n без частичного рендера полей.

## DataSource

`src/data/DataSource.ts` — типизированный слой с честной заглушкой: каждый
метод возвращает `Err(NotImplemented { feature, issue: 'UFC-177' })`.
Компоненты не содержат данных и не исправляются при подключении `ufc-api` —
заменяется только реализация `DataSource`.
