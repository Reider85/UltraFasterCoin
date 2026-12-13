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

Контраст пар текст/фон проверяется отдельным WCAG AA gate (P0-12).
