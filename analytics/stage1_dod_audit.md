# analytics/stage1_dod_audit.md — Аудит DoD Stage 1 (P1-99)

**Версия:** 1.0
**Дата:** 2026-12-24
**Источник:** `analytics/prompt-stage1.md` §7 (P1-99), `analytics/ROADMAP.md`
«Этап 1 — Definition of Done» и «Definition of Done — общие критерии»,
`analytics/ARCHITECT.md` §5/§9.1/§11/§13, `docs/ADR/`.
**Природа отчёта:** аудиторский. Код и статусы BACKLOG не изменялись, P1-99
не помечал задачи `DONE` (правило commit-linked, инвариант #29).

## Метод

- Статический разбор файлов репозитория с указанием `путь:строка`.
- Полный локальный прогон CI-команд (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --all`,
  `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`) и web-гейтов
  (`npm run build`, `npm test`, `npm run axe`, `npm run screenshots`).
- Фактический 60-секундный smoke-прогон всех трёх новых fuzz-таргетов.
- `cargo tree` для проверки границ §9.1.
- Удалённые CI-runs напрямую не верифицируются: доказательство — конфигурация
  workflow и локальные прогоны (та же оговорка, что в
  `analytics/stage0_dod_audit.md:39-40`).

## Таблица проверок

| # | Пункт P1-99 | Статус | Доказательство |
|---|-------------|--------|----------------|
| 1 | `cargo test` + `clippy -D warnings` зелёные в CI на 3 платформах | OK* | `.github/workflows/ci.yml:19` (matrix `ubuntu-latest`, `macos-26-intel`, `windows-latest`), `:33` fmt, `:36` clippy, `:42` test, `:10+45` doc; локально все 4 команды зелёные (160 тестов в 51 сьюте, 0 failed; `wasmtime` только dev-dep). *Удалённый run из репозитория не подтверждается; локально проверка выполнена тулчейном `1.97.1-x86_64-pc-windows-gnu` (та же версия Rust) из-за отсутствия MSVC `link.exe` в этом окружении. |
| 2 | Single-node regtest: полный цикл tx → block → state → receipt | OK | `crates/ufc-node/tests/stage1_regtest.rs:138-273` (`stage1_regtest_full_cycle_and_stateless_verify`): `verify_genesis` + `EXPECTED_GENESIS_HASH` `:140-146`, funded account `:54-65`, transfer `:155-169`, create `:171-180`, call + receipt (status/gas_used/logs/storage) `:182-206`, 3 блока → `build_witness` → `verify_block_stateless` → `apply_block` → root == `executor.root()` `:207-237`, typed `MissingCodePreimage` `:241-246`, `unapply`/`apply` roundtrip `:248-267`; executor `crates/ufc-node/src/executor.rs:404-658`, state `crates/ufc-core/src/state.rs:493-523`, proptest roundtrip `crates/ufc-core/tests/state_proptest.rs:90-108`. Контур: синтетический `fixture_genesis` `:67-78`, `ROUND_PLACEHOLDER`, in-memory (без сети/DAG/RocksDB), gas с баланса не списывается (`executor.rs:626-641`, `analytics/ECONOMICS.md:90-91`). |
| 3 | Контракты deploy/call работают; gas корректно расходуется и детерминирован | OK | `crates/ufc-vm-wasm/src/executor.rs:101-194`, `gas.rs:19-55` (charge до операции, `OutOfGas` trap), `gas_weights.rs:13-104`, `host.rs:56-117,119-511`, `abi.rs:51-88` (revert буфера); `crates/ufc-vm-wasm/tests/gas_metering.rs:192-346` (golden `tests/golden/gas.json`, `gas_used_is_deterministic` proptest 256 cases `:330-346`, OOG из инструкции/хоста/вложенного call/рекурсии `:251-328`); `crates/ufc-node/tests/tx_execution.rs:174-252` (call с gas/log/storage, OOG → `RECEIPT_STATUS_FAILURE` без логов); `BLOCK_GAS_LIMIT = 30_000_000` `crates/ufc-core/src/economics.rs:17` подключён в `executor.rs:499,512`. Оговорки: веса provisional (`TODO(ADR-0014 amendment)`), `gas_used` не списывается с баланса, `vm_failure_receipt` (`executor.rs:240-249`) ставит `gas_used = 0` при не-`OutOfGas` revert. |
| 4 | Witness v2: `verify_block_stateless` проходит (light-client тест, P1-02) | OK | `crates/ufc-core/src/witness.rs:32-98` (типизированные `WitnessError`), `:144-222` (версионированный `Witness`, канонический `encode/decode`), `:415-527` (multi-proof + `verify_code_preimages`), `:533-593` (`verify_block_stateless`); тесты `crates/ufc-core/tests/witness_v2.rs:163-195` (transfer + call), `:197-289` (типизированные reject:_missing nodes, чужой/отсутствующий код, неверный pre-root, битые байты), `:395-488` (proptest 100 cases против полного state), `:516-544` + `tests/golden/witness_v2.json`; e2e `stage1_regtest.rs:223-246`. Честный контур: VM/gas при stateless verify не пересчитываются (`witness.rs:595-609` typed `NotImplemented`), `StatelessResult.receipts` = клон `block.receipts` (`:589-592`). |
| 5 | Fuzzing: состояние честно отражено — smoke green, CI-джоба есть; «0 crashes за 7 дней» без факта не помечать DONE | OK | `fuzz/Cargo.toml:26-54` — 5 targets (`serialize_roundtrip`, `framing_decode`, `vm_host_functions`, `gas_metering`, `abi_codec`), общий харнесс `fuzz/harness/src/lib.rs:14-262` (22 WAT-фикстуры, `include_str!`); smoke `fuzz/harness/src/lib.rs:264-301` — **фактически выполнено: 3 passed, 0 failed, 60.00 s**; CI `ci.yml:47-63` — build-only `cargo +nightly fuzz build` с `continue-on-error: true`; «0 crashes за 7 дней» честно перенесено в `analytics/BACKLOG.md:306-311`, чекбоксы `analytics/ROADMAP.md:192,616` не отмечены, `UFC-154`/`UFC-161` — `TODO` (`BACKLOG.md:533,550`). **Дата старта continuous-прогона: не зафиксирована (continuous fuzzing не запущен).** Доп. гэп: авто-smoke для `serialize_roundtrip`/`framing_decode` отсутствует, только ручная команда в `AGENTS.md:27`. |
| 6 | ADR-0007/0008/0014/0015 на месте, не дублируются, не противоречат коду (хэш-трейт SMT, веса gas, адреса прекомпайлов) | **FAIL** (ADR-0014) | На месте и проиндексированы `docs/ADR/README.md:16,17,23,24` (по одному файлу `0007-vm-wasm-wasmi.md`, `0008-state-smt-witness-v2.md`, `0014-gas-metering.md`, `0015-precompiles.md`); `UFC-021..024 DONE` (`BACKLOG.md:130-133`). Соответствие: SMT `StateHasher`/`Blake3Hasher` (`state.rs:27-40,274,441`, `witness.rs` generic over `H`), прекомпайлы `0x01..0x06` (`precompiles.rs:27-47`), wasmi (`Cargo.toml:44`, `executor.rs:42-53`), provisional-константы `TODO(ADR-xxxx amendment)`. **Расхождение:** `docs/ADR/0014-gas-metering.md:40-42` отклоняет «Wasmtime fuel / ready-made metering» с обоснованием «привязывает модель gas к стороннему runtime, чьи версии меняют семантику; … метринг полностью своим», а `crates/ufc-vm-wasm/src/gas.rs:1-11,19-21` и `executor.rs:49` используют встроенный fuel-счётчик wasmi (`consume_fuel(true)`, `1 fuel = 1 gas`), то есть инструкционные веса заданы сторонним runtime. Требуется amendment ADR-0014 (правило 10 P1-00). Также устарели упоминания `BLOCK_GAS_LIMIT_PLACEHOLDER = 0` в `analytics/ECONOMICS.md:89,281,816` и `ECONOMICS_RUS.md:94,289,850` против `BLOCK_GAS_LIMIT = 30_000_000` (`economics.rs:17`). |
| 7 | Инварианты §5, применимые к Stage 1: #1, #2, #11, #12, #13, #22, #29 | OK (контур) | #1 `state.rs:27-40,441-523` + `state_proptest.rs:86-167`, детерминированный VM `executor.rs:42-53`, финализация — Stage 2/3 (`vm_traits.rs:14-16`); #2 `ufc-wallet/src/crypto.rs:19-54`, `executor.rs:404-410`, `consensus_rules.rs:139-149`, тесты `tx_execution.rs:98-140`; #11 `serialize.rs:1-6,141-385`, `tx_types.rs:84-153`, `abi_codec.rs`, golden `tests/golden/{serialization,tx_types,abi,witness_v2}.json`; #12 `economics.rs:14-17,61-71` + `executor.rs:499,512`, тест `tests/economics.rs:122-135`; #13 `serialize.rs:528-542,582-627` (`receipt_hash`), `tests/tx_types.rs:250-281`, `tests/tx_execution.rs:359-376`; #22 `governance.rs:48-125`, `tests/governance.rs:22-119`; #29 `error.rs` везде + `NotImplemented` в `economics.rs:128-135`, `governance.rs:113-125`, `witness.rs:595-609`, UI `unavailable` (`state_view.rs:37`, `i18n.rs:55-56`), web `DataSource.ts:19-28`, `txCodec.ts:80-91`. |
| 8 | Anti-goals §11: нет `serde_json` в consensus, hand-written crypto, `println!`, checked arithmetic, Block-STM | OK | `serde_json` — только config/codegen/tests (`ufc-node/src/genesis.rs:3,32`, `ufc-ui/build.rs:75`, `ufc-vm-wasm/Cargo.toml:25` dev-only); `serialize.rs:1-6` прямо запрещает его в consensus. Крипто — только audited crates (`Cargo.toml:20-47`, `ufc-vm-wasm/src/precompiles.rs:17-20`, `ufc-wallet/src/crypto.rs:7-10`); `#![forbid(unsafe_code)]` в прод-крейтах. Единственный `println!` — `ufc-ui/build.rs:45` (протокол Cargo, узкий `#[allow]` `:43`), логирование через `tracing` (`ufc-node/src/lib.rs:16-31`). Checked arithmetic: `gas.rs:25,42-54`, `limits.rs:29-48`, `executor.rs:419-444,556-606`, `economics.rs:81-97`, `abi_codec.rs`; тесты `vm_limits.rs:277-315`, `economics.rs:101-120`. Block-STM отсутствует (`executor.rs:1-5` последовательный). Пограничная константа `SECP256K1_HALF_ORDER` (`precompiles.rs:72-76`) — только проверка low-s EIP-2, не самописная криптопримитива. |
| 9 | §9.1: `ufc-vm-wasm` зависит только от core; `ufc-core` 0 I/O; нет циклов | OK | `cargo tree` + `Cargo.toml`: `ufc-core` — только `blake3` + `thiserror` (`crates/ufc-core/Cargo.toml:9-11`), 0 I/O; `ufc-vm-wasm` — единственная внутренняя зависимость `ufc-core` (`crates/ufc-vm-wasm/Cargo.toml:18`), `wasmtime` только в `[dev-dependencies]` `:26`; `ufc-node` зависит от `core/vm-wasm/net/storage/wallet` и **не** от `ufc-api` (`crates/ufc-api/Cargo.toml:10` — единственный edge api→node);顶层 `ufc-ui` → `core/node/wallet` (`Cargo.toml:21-23`), sanctioned SDK-ролью `analytics/prompt-stage1.md:82-85`. Циклов нет. |
| 10 | BACKLOG: UFC-025..037 статусы корректны, no orphan, сводка Stage 1, UFC-015/016 отдельно | **FAIL** (счётчики) | Статусы `UFC-025..037` = `DONE (P1-01..P1-10)` (`BACKLOG.md:134-146`) подтверждены коммитами `1a7ab4a..e95c735`, `UFC-178..182` = `DONE (P1-11..P1-15)` (`:603-607`, коммиты `79b2612..6ccdcba`), 182 табличные строки, 450 ссылок `UFC-NNN` все в диапазоне `001..182`, no orphan; `UFC-015/016` отдельно `IN PROGRESS (P0-07)` (`:45-47`), `UFC-095..098 TODO` (`:55,418-421`), сводка Stage 1 `17 | 17` (`:31`), честный перенос fuzz (`:306-314`). **Ошибки сверки:** сумма по строкам сводки и число строк `DONE` = **62**, а итог `:43` и проза `:60` указывают **61**; `:699` утверждает `npm test (34 теста)`, фактически 39 тестов в 8 файлах. |
| 11 | Changelog: `0.2.0 — core + VM + state` соответствует фактам | OK | `CHANGELOG.md:47` (`## [0.2.0] — core + VM + state — 2026-12-23`), `:51-105` — перечень по фактам P1-01..P1-10 (state, witness v2, VM, precompiles, gas, limits, ABI, tx-типы, receipts, economics/governance, differential, fuzz, regtest), `:107-129` — блок «UI-клиент (UFC-178..182)». Оговорка: `:128` «скриншот-гейт `/tx/inspect` в CI» не уточняет, что hash-gate работает только на win32 (`tools/explorer/tests/golden/screenshots.json:3-9`; в CI `ubuntu-latest` — структурная проверка PNG). |
| 12 | UI-клиент (UFC-178..182): реальные данные, unavailable, golden-паритет, WCAG AA, i18n, скриншоты | OK (с оговорками) | `wallet.rs:266-339,530-547` (реальный keystore/HD/bech32, баланс/история `Unavailable`), `tx_builder.rs:479-706` (replay-предупреждение, pre-sign валидация, sign→`check_tx_shape`→verify→export/import), `node_dashboard.rs:132-154,189-248,399-460` (реальные receipt/балансы/история из regtest; rounds/certs/committee + потеря состояния — `Unavailable`), `tools/explorer/src/data/txCodec.ts:120-416` + `tests/tx_codec.test.ts:40-140` (Rust↔TS golden-паритет 6 tx-типов), `tools/explorer/src/data/txCodec.ts:80-91` (typed `NotImplemented` web verify). Гейты: `wcag_contrast.rs` (30 пар × 2 темы, min 4.62:1), `tests/i18n_parity.rs` (195 ключей × 3 языка), `npm run axe` (12 аудитов, 0 нарушений), `npm test` (39 passed), `npm run build` OK, скриншоты 12 egui + 4 web PNG закоммичены. Оговорки: утверждение «видимый focus ring на всех интерактивах» (`BACKLOG.md:712`, `ufc-ui/README.md:186`) шире кода (`tx_builder.rs:918-923` Verify и `state_view.rs:78-86` retry не имеют `paint_focus`); `node_dashboard.rs:84` `address_query` не имеет поля ввода; web screenshot hash-gate только win32. |
| 13 | Чек-лист ARCHITECT §13 применён к PR-ам стадии выборочно | OK | Сверки P1-01..P1-15 в `analytics/BACKLOG.md:152-314,612-728`; применимые пункты закрыты: 0 I/O `:695`, инварианты `:696`, EventBus без stdout-парсинга `:704` (`ufc-node/src/regtest.rs:9-11,170`), versioned codecs + golden + fuzz `:705`, Operator/Agent split `:707` (`ufc-ui/tests/key_isolation.rs:9-46`), WCAG AA + i18n `:709`, anti-goals `:710`, unit/proptest/integration `:711`, CI 3 платформы `:713`, ADR до кода `:714`. Пункты Stage 2+ — N/A (`UFC-038..` TODO). Процессный долг: `UFC-163`/`UFC-173` остаются `TODO` (`BACKLOG.md:552,562`), `CONTRIBUTING.md:186-205` содержит производный чек-лист Stage-0-эпохи. |

## Оговорки и N-A (не FAIL)

- П.1 — удалённые CI-runs недоступны для чтения из репозитория; доказательство —
  конфигурация workflow и локальный полный прогон.
- П.2/3/4/7 — контур Stage 1 (single-validator, `ROUND_PLACEHOLDER`, in-memory,
  без fee-списания и без пересчёта VM/gas в stateless verify) зафиксирован в
  BACKLOG и коде честно; финализация, continuous fuzzing и полная экономика —
  Stage 2–6/9.
- П.5 — дата старта continuous-прогона отсутствует: 7-дневный прогон не начат,
  выполнены 60-секундные smoke-тесты трёх новых таргетов и build-only CI-джоба.
- `analytics/ROADMAP.md:166-195` — чекбоксы Этапа 1 остаются `[ ]`: источник
  статусов — `analytics/BACKLOG.md` (правило commit-linked), но для читателей
  ROADMAP это расхождение в представлении статуса.

## FAIL-пункты и предложение закрытия

1. **П.6 — расхождение кода с ADR-0014 (веса gas).** ADR-0014:40-42 отклоняет
   «ready-made metering» стороннего runtime, а `ufc-vm-wasm/src/gas.rs:1-11`
   использует встроенный fuel wasmi. Предложение: **новый промпт / UFC ID на
   amendment ADR-0014** (раздельная секция в `docs/ADR/0014-gas-metering.md` +
   запись в `CHANGELOG.md`, по `docs/ADR/README.md:49-50`), зафиксировав
   `wasmi fuel` как одобренный источник инструкционных весов с оговоркой о
   версии wasmi и consensus-стабильности; либо замена счётчика на собственный
   до вступления весов в консенсус. Не переписывать принятый ADR задним числом.
   Заодно обновить устаревшие ссылки на `BLOCK_GAS_LIMIT_PLACEHOLDER` в
   `analytics/ECONOMICS.md` / `ECONOMICS_RUS.md`.
2. **П.10 — арифметика сводки и устаревшее число web-тестов в BACKLOG.**
   `analytics/BACKLOG.md:43,60` — `61` против 62 фактических `DONE` (сумма по
   стадиям 18+17+1+1+2+3+3+3+2+2+1+4+5 = 62); `:699` — `34 теста` против 39.
   Предложение: **doc-only правка в том же коммите, что двигает следующую задачу**
   (правило commit-linked BACKLOG §Правила ведения), без пересмотра статусов
   UFC-025..037 / UFC-178..182; при желании завести отдельный UFC ID на сверку
   счётчиков и тестовых метрик.

Неблокирующие замечания (в таблицах выше): отсутствие авто-smoke для
`serialize_roundtrip`/`framing_decode`, завышенная формулировка focus ring в
`BACKLOG.md:712`, `address_query` без поля ввода, win32-only hash-gate веб-скриншотов.

## Результаты проверок (2026-12-24, локально)

| Команда | Результат |
|---|---|
| `cargo fmt --check` | OK |
| `cargo clippy --all-targets -- -D warnings` | OK |
| `cargo test --all` | OK — 160 тестов в 51 сьюте, 0 failed (включая compile-fail doctest, 10k proptest, differential, stage1 regtest) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | OK |
| `cargo test -p ufc-fuzz-harness --release` (из `fuzz/harness`) | OK — 3 smoke × 60 с, 0 failed |
| `npm run build` (tools/explorer) | OK — `tsc --noEmit` + Vite build |
| `npm test` (tools/explorer) | OK — 39 тестов в 8 файлах |
| `npm run axe` (tools/explorer) | OK — 12 аудитов, 0 нарушений, 0 критических |
| `npm run screenshots` (tools/explorer) | OK — 4 golden frames на win32 |

## Обновлённые ID BACKLOG

Нет. Отчёт аудиторский: STATUS ни одной задачи не изменялся, `UFC-015/016`
остаются `IN PROGRESS (P0-07)`, `UFC-095..098` — `TODO` (Stage 5),
`UFC-025..037` и `UFC-178..182` — `DONE` по факту исполнения P1-01..P1-15.
