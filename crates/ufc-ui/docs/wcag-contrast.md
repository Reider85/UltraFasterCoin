# WCAG AA — отчёт контраста дизайн-токенов UFC

**Источник:** `crates/ufc-ui/design/tokens.toml` (P0-11), пороги и пары —
`crates/ufc-ui/tests/wcag_contrast.rs` (P0-12, инвариант #28).
**Дата:** 2026-12-16 (обновлён P1-15, 2026-12-24: токен `surface-muted` для
единых компонентов состояний).

Значения — WCAG 2.1 contrast ratio `(L_light + 0.05) / (L_dark + 0.05)`,
округлённый до двух знаков. Обычный текст: ≥ 4.5:1; крупный текст и
UI-компоненты (focus ring, вторичные/акцентные поверхности): ≥ 3:1.
Пара `border` декоративная и в obligatory-набор не входит.

| Пара (fg / bg) | Порог | Тёмная тема | Светлая тема | Статус |
|---|---:|---:|---:|---|
| text-primary / bg | 4.5 | 17.74 | 16.82 | PASS |
| text-primary / surface | 4.5 | 15.98 | 17.74 | PASS |
| text-primary / surface-muted | 4.5 | 14.42 | 16.96 | PASS |
| text-secondary / bg | 4.5 | 8.98 | 7.17 | PASS |
| text-secondary / surface | 4.5 | 8.09 | 7.56 | PASS |
| text-secondary / surface-muted | 4.5 | 7.30 | 7.22 | PASS |
| primary / bg | 4.5 | 5.97 | 4.90 | PASS |
| primary / surface | 4.5 | 5.38 | 5.17 | PASS |
| error / bg | 4.5 | 6.93 | 4.58 | PASS |
| error / surface | 4.5 | 6.24 | 4.83 | PASS |
| error / surface-muted | 4.5 | 5.63 | 4.62 | PASS |
| warn / bg | 4.5 | 10.59 | 4.76 | PASS |
| warn / surface | 4.5 | 9.54 | 5.02 | PASS |
| warn / surface-muted | 4.5 | 8.61 | 4.80 | PASS |
| success / bg | 4.5 | 10.00 | 4.76 | PASS |
| success / surface | 4.5 | 9.01 | 5.02 | PASS |
| success / surface-muted | 4.5 | 8.13 | 4.79 | PASS |
| bg / primary | 4.5 | 5.97 | 4.90 | PASS |
| bg / secondary | 4.5 | 4.54 | 5.40 | PASS |
| bg / error | 4.5 | 6.93 | 4.58 | PASS |
| bg / warn | 4.5 | 10.59 | 4.76 | PASS |
| bg / success | 4.5 | 10.00 | 4.76 | PASS |
| focus-ring / bg | 3.0 | 7.72 | 6.35 | PASS |
| focus-ring / surface | 3.0 | 6.96 | 6.70 | PASS |
| focus-ring / surface-muted | 3.0 | 6.28 | 6.41 | PASS |
| secondary / bg | 3.0 | 4.54 | 5.40 | PASS |
| secondary / surface | 3.0 | 4.09 | 5.70 | PASS |
| accent / bg | 3.0 | 10.63 | 3.49 | PASS |
| accent / surface | 3.0 | 9.58 | 3.68 | PASS |

Минимальный запас: `error / bg` в светлой теме — 4.58:1 при пороге 4.5:1;
`error / surface-muted` в светлой теме — 4.62:1 при пороге 4.5:1;
`accent / bg` в светлой теме — 3.49:1 при пороге 3:1.

Гейт: `cargo test -p ufc-ui --test wcag_contrast` (входит в CI, шаг
`UI gates (i18n parity + WCAG AA)`). При изменении цвета в `tokens.toml`
тест пересчитывает пары и падает при нарушении порога — таблицу выше нужно
пересчитать в том же коммите. axe-core гейт web-SPA описан в
`tools/explorer/README.md` (P0-14).
