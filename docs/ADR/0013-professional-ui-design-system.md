# ADR-0013: Профессиональный UI — design system + egui launcher + web-SPA

- **Статус:** Accepted (design) — Stage 5, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 5 (`crates/ufc-ui/`, `tools/explorer/`,
  `tools/agent-console/`, `tools/faucet/`)
- **Связи:** ARCHITECT.md §3.14, §15; наследование Strangecoin ADR-0031/0036;
  инвариант 28; ROADMAP Этап 5

## Контекст

UFC наследует требование Strangecoin к профессиональному UI: единый design
system, i18n, WCAG AA как CI-gate, честность отображения (недоступные данные —
explicit «unavailable»). Нужен стек: desktop launcher для операторов узлов +
web-приложения (explorer, agent console, faucet, docs). Кандидаты: egui,
Tauri+Web, чисто web-подход.

## Решение

**Перенос наследования ADR-0031/0036 Strangecoin.**

- `crates/ufc-ui/`: design system — `tokens.toml` → egui `tokens.rs` + web
  `tokens.css` (единый источник визуальных токенов); компоненты; i18n en/ru/zh
  из одного источника; WCAG AA gate (axe + контраст) в CI (инвариант 28);
- **egui launcher** (desktop): wallet, node dashboard (DAG rounds,
  certificates, committee), agent activity, tx/round detail, settings — тонкий
  клиент над api;
- **web-SPA** (SolidJS+Vite+TS): explorer (rounds/certificates/shards/
  channels/rollup), agent console (ACP inspector, escrow/channel lifecycle,
  MCP playground), faucet, docs site (mdBook с ADR/UFIP индексами);
- **honesty UI:** недоступные данные — explicit «unavailable», не фиктивные;
- roadmap fallback: если egui a11y-ограничения блокируют WCAG AA — переход на
  Tauri+Web через ADR-0013 amendment (как в Strangecoin).

## Альтернативы

**Только web (отказ от desktop) — отклонено.** Оператор валидатора нуждается
в локальном клиенте без браузера/сети (air-gapped операционные сценарии);
egui-стек уже проверен в Strangecoin.

**Electron/Chromium desktop — отклонено.** Тяжёлый рантайм и attack surface
без выгоды: egui даёт нативный бинарник; при переходе на Tauri (fallback)
вес всё равно на порядок меньше.

**Кастомный UI-фреймворк поверх egui/web — отклонено.** Дублирование работы;
tokens-конвейер (`tokens.toml` → rs+css) уже решает единство без собственного
фреймворка.

## Последствия

Позитивные:
- один design system на desktop и web — визуальная целостность;
- WCAG AA как CI-gate делает a11y регрессией, а не аудит-задачей;
- честность UI наследует инвариант 29 (honesty) на уровень отображения.

Негативные / риски:
- egui a11y ограничения (mitigation: зафиксированный roadmap fallback на
  Tauri+Web);
- два рендер-бека (egui + web) требуют i18n-паритета (mitigation: один
  источник строк, CI-проверка);
- web-SPA зависит от indexer (UFC-099) для полноты данных explorer.

Нейтральные: UI не содержит бизнес-логики — только потребление api/indexer;
агрегация данных — в `ufc-indexer`/`ufc-api`.
