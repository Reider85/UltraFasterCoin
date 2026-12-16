# analytics/stage0_dod_audit.md — Аудит DoD Stage 0 (P0-99)

**Версия:** 1.0
**Дата:** 2026-12-16
**Источник:** `analytics/prompt-stage0.md` §7 (P0-99), `analytics/ROADMAP.md`
«Этап 0 — Definition of Done», `analytics/ARCHITECT.md` §5/§11.
**Природа отчёта:** аудиторский. BACKLOG не изменялся, никакие статусы
P0-99 не выставлялись (правило commit-linked). Пункты 9 и 11, которые в
первичном аудите имели гэпы, устранены реализацией P0-14, axe-gate,
таблицы контраста и typed-stub'а; ниже — текущие вердикты.

## Метод

- Статический разбор файлов репозитория с указанием `путь:строка`.
- Прогон полного набора CI-команд локально (результаты — в конце).
- Удалённые CI-runs напрямую не верифицируются: вместо них — конфигурация
  workflow и зафиксированный dry-run reproducible builds.

## Таблица проверок

| # | Пункт P0-99 | Статус | Доказательство |
|---|-------------|--------|----------------|
| 1 | `cargo test` + `clippy -D warnings` зелёные в CI на 3 платформах | OK* | `.github/workflows/ci.yml:19` (matrix `ubuntu/macos/windows`), `:33` fmt, `:36` clippy, `:42` test, `:10+45` doc; локально все 4 команды зелёные. *Фактический удалённый run из репозитория не подтверждается — только конфигурация. |
| 2 | Golden-векторы сериализации защищают кодировку | OK | `crates/ufc-core/tests/golden/serialization.json`, `golden_vectors.rs:53-64` (decode→encode byte-identical), `serialize_proptest.rs:63` (10k cases), rejection `:95-137`. |
| 3 | Wallet round-trip (sign/verify/replay-reject) | OK | `crates/ufc-wallet/tests/wallet_crypto.rs:13-36`, `wallet_keystore.rs:24-46`, `keystore.rs:16-17` (PBKDF2 210k), `crates/ufc-core/src/consensus_rules.rs:56-67` + тесты `:86-118`. |
| 4 | Genesis hash детерминирован и сверяется при старте | OK | `ufc-core/src/lib.rs:18-21` (`EXPECTED_GENESIS_HASH`), `ufc-node/src/genesis.rs:58-76`, `ufc-node/src/main.rs:9-12`, `ufc-node/tests/genesis.rs:14-32`. |
| 5 | Threat model + TLA+ skeleton написаны; статус ревью честный | OK / N-A | `docs/security/THREAT_MODEL.md`, `docs/spec/dag_consensus.tla`; `BACKLOG.md:44-46,78-79` — `IN PROGRESS (P0-07)`, ревью человеком не завершено (пункт DoD «ревьюнуты» остаётся открытым, статус не завышен). |
| 6 | Reproducible builds: cosign + SLSA в CI | OK | `.github/workflows/release.yml:37` (`--locked --release`), `:45` sha256, `:100/115` keyless cosign через OIDC, `:129` SLSA generator; `docs/ops/REPRODUCIBLE.md:106-122` — dry-run evidence (run `49091415024`). |
| 7 | ADR-0006/0009/0012 на месте, не дублируются | OK | `docs/ADR/0006-crypto-secp256k1-bls12-381.md`, `0009-p2p-tcp-noise-xx.md`, `0012-governance-ufip-activation-epoch.md`; индекс `docs/ADR/README.md:15,18,21` — по одной записи каждый. |
| 8 | Changelog `0.1.0 — foundation` | OK | `CHANGELOG.md` — секция `0.1.0 — foundation`, секция `[Unreleased]` с P0-11..P0-14; статус 0.1.0 честно уточнён прошедшим временем. |
| 9 | UI-фундамент: tokens codegen + паритет, i18n parity, контраст WCAG AA, egui-скелет, web-скелет, axe 0 критических | OK | `crates/ufc-ui/tests/{tokens_parity,i18n_parity,wcag_contrast}.rs`; значения контраста — `crates/ufc-ui/docs/wcag-contrast.md` (23 пары × 2 темы, все PASS); `crates/ufc-ui/tests/launcher_ui.rs`, `docs/ui/screenshots/`; `tools/explorer/src/{App,i18n,styles}.tsx/css`, `src/routes/*`, `src/data/DataSource.ts:1-28`, `tests/*.test.*` (20 тестов); `scripts/axe.mjs` — 10 аудитов (5 роутов × 2 темы), **0 нарушений, 0 критических**; CI `ci.yml:65-97`. |
| 10 | BACKLOG: статусы UFC-004..018 + UFC-174..177 корректны, no orphan | OK | `BACKLOG.md:30,41-42` (счётчики 18/20 и 4/4 UI, всего 22), `:67-81` (UFC-015/016 честно `IN PROGRESS`), `:387-390` (UFC-174..177 `DONE (P0-11..14)`), `:247-249` (UFC-095..098 остаются `TODO`). |
| 11 | Инварианты Stage 0 §5: #2, #8, #10, #11, #15, #24, #28, #29 | OK | #2 `consensus_rules.rs:56-67`; #8 `ufc-net/src/framing.rs:46-51,130-138` + `limits.rs`, проверка до аллокации; #10 `node/src/genesis.rs:58-76`; #11 `ufc-core/src/serialize.rs:132-158,335-343`, `serde_json` только в config/тестах; #15 `config/genesis.json` — только несекретное, ключи в `wallet/src/keystore.rs:96-156`; #24 `keystore.rs:25-31` + compile-fail doctest `:66-70`; #28 `wcag_contrast.rs` + CI `ci.yml:38-39,65-97`; #29 `NotImplemented` теперь **инстанцируется** — `tools/explorer/src/data/DataSource.ts:19-28`, тест `tests/datasource.test.ts`, UI-маркер `common.unavailable`. |
| 12 | Anti-goals §11: нет `println!`, `serde_json` в consensus, hand-written crypto | OK | Единственный `println!` — `ufc-ui/build.rs:45` (протокол Cargo, узкий `#[allow]`); `serde_json` — только config/api/tests/codegen (`serialize.rs:6` прямо запрещает); крипто — только audited crates (`Cargo.toml:20-36`); `unwrap/expect` вне тестов отсутствуют. |
| 13 | README позиционирует проект и не обещает несуществующего | OK | `README.md:3` (DAG+BFT+sharding+rollup+agent-native), `:8/43` Apache-2.0, `:23` UI только закладывается, `:28` «нет запущенной сети», `:43` «Stage 0 — foundation in progress», honest-by-construction. |

## Оговорки и N-A (не FAIL)

- П.1 — удалённый CI-run не может быть прочитан из репозитория; доказательство —
  конфигурация workflow и локальный прогон.
- П.5 — ревью `THREAT_MODEL.md` / `dag_consensus.tla` человеком не завершено:
  статус `IN PROGRESS (P0-07)` сохранён, это честное состояние, не фиктивное DONE.
- Технический долг вне DoD Stage 0: self-referential зависимости в
  `BACKLOG.md:234,346,350`; `TODO(ADR-0025)` для канонической среды сборки в
  `docs/ops/REPRODUCIBLE.md:33-34`; кросс-платформенная байт-идентичность и
  SLSA L3 — цель Stage 9 (UFC-159).

## FAIL-пункты

Нет. Гэпы первичного аудита по п.9 и п.11 закрыты коммитом P0-14
(UFC-177/UFC-175): web-SPA с честными заглушками, axe-core гейт в CI,
таблица значений контраста и реально возвращаемый `NotImplemented`.

## Результаты проверок (2026-12-16, локально)

| Команда | Результат |
|---|---|
| `cargo fmt --check` | OK |
| `cargo clippy --all-targets -- -D warnings` | OK |
| `cargo test --all` | OK — 49 тестов, 0 failed (включая compile-fail doctest и 10k proptest) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | OK |
| `npm run build` (tools/explorer) | OK — `tsc --noEmit` + Vite build |
| `npm test` (tools/explorer) | OK — 20 тестов в 4 файлах |
| `npm run axe` (tools/explorer) | OK — 10 аудитов, 0 нарушений, 0 критических |

## Обновлённые ID BACKLOG

- `UFC-177: TODO → DONE (P0-14)`; `UFC-175` — уточнено описание
(axe подключён P0-14); счётчики UI 3→4 и всего 21→22. `UFC-015/016`
остаются `IN PROGRESS`; `UFC-095..098` — `TODO` (Stage 5).
