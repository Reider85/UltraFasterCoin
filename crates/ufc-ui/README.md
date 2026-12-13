# ufc-ui

Дизайн-система UltraFasterCoin: единый источник визуальных токенов и UI-слой.
`design/tokens.toml` — канонический источник; из него автоматически
генерируются `src/tokens.rs` (Rust, для egui) и `web/tokens.css` (CSS custom
properties, две темы через `[data-theme]`). См. `analytics/ARCHITECT.md` §3.14,
§15 и ADR-0013.

## Codegen

`build.rs` при каждой сборке читает `design/tokens.toml` и **перегенерирует**
оба артефакта. Файлы `src/tokens.rs` и `web/tokens.css` закоммичены и начинаются
со шапки `@generated` — править их вручную нельзя: изменения затрутся следующей
сборкой.

- Rust-артефакт: структуры/константы токенов (цвета — hex-строки, готовые к
  `egui::Color32::from_hex`), сгруппированные по секциям.
- CSS-артефакт: переменные `--ufc-<section>-<token>`; тёмная тема — по
  умолчанию (`:root, [data-theme="dark"]`), светлая — `[data-theme="light"]`.

## Как добавить токен

1. Добавьте ключ в соответствующую секцию `design/tokens.toml` (для цветов —
   сразу в обе темы `color.dark` и `color.light`, паритет проверяется тестом).
2. Запустите `cargo build -p ufc-ui` — оба артефакта обновятся.
3. Обновите golden-список `tests/golden/token_names.json` (добавьте новое имя).
4. `cargo test -p ufc-ui` — тесты паритета и golden должны быть зелёными.

## i18n

Источник строк — `i18n/en.toml`, `i18n/ru.toml`, `i18n/zh.toml` (плоские ключи
вида `screen.section.element`). `build.rs` генерирует:

- `src/i18n.rs` — `Locale`, типизированный enum `Key` и `lookup(locale, key)`;
- `web/i18n/{en,ru,zh}.json` — строки для web-SPA.

Язык по умолчанию — `en`. Паритет ключей и непустые переводы проверяются
`tests/i18n_parity.rs`; пропущенный или лишний ключ ломает CI. Ключ
`common.unavailable` обязателен: UI показывает его вместо фиктивных данных
(инвариант #29).

Как добавить строку: добавьте ключ во все три `i18n/*.toml`, запустите
`cargo build -p ufc-ui` и `cargo test -p ufc-ui`. Эталон набора ключей —
`en.toml`.

## WCAG AA gate

`tests/wcag_contrast.rs` читает `design/tokens.toml` и проверяет контраст
семантических пар для тёмной и светлой тем: обычный текст ≥ 4.5:1, крупный
текст/UI-компоненты ≥ 3:1. Запуск:

```text
cargo test -p ufc-ui --test wcag_contrast
```

Гейт входит в `cargo test --all` и CI. Пара `border` — декоративная граница:
она не входит в обязательные пары (состояние фокуса передаёт `focus-ring`).
axe-core job в CI пока skeleton — подключение после P0-13/P0-14.
