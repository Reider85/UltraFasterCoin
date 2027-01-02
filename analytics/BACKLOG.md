# analytics/BACKLOG.md — Сквозной бэклог UltraFasterCoin

**Версия:** 1.0
**Дата:** 2026-12-10
**Связь:** `ARCHITECT.md` (целевая архитектура), `ROADMAP.md` (стадии 0–9, DoD).
Назначение: единый реестр работ проекта с ID, статусами, зависимостями и
кросс-ссылками на ADR / спецификации / инварианты. Создан на Stage 0 по
требованию ROADMAP (Этап 0, «analytics/BACKLOG.md создан по образцу
Strangecoin»).

## Правила ведения (наследование практики Strangecoin)

1. Каждая задача имеет уникальный ID `UFC-XXX`, track (подсистему),
   зависимости и ссылку на ADR/спеку/инвариант. **No orphan items.**
2. Статусы: `TODO` → `IN PROGRESS` → `DONE`; `BLOCKED` — с указанием
   блокирующего ID. Статус меняется только коммитом, который двигает задачу
   (commit-linked).
3. ADR закрывается **до кода** (ROADMAP «Критические развилки»); консенсус-
   изменения после genesis freeze — только через UFIP + activation epoch.
4. **Honesty:** нереализованная функциональность — typed-заглушка с явной
   ошибкой; фиктивные данные запрещены (инвариант ARCHITECT #29).
5. DoD каждой стадии — в ROADMAP (раздел «Definition of Done — общие
   критерии») плюс per-stage DoD соответствующего этапа.
6. Каждый PR обновляет этот файл в том же коммите.

## Сводка

| Стадия | Диапазон ID | Задач | DONE |
|--------|-------------|-------|------|
| Stage 0 — Фундамент | UFC-001..020 | 20 | 18 |
| Stage 1 — Ядро + WASM VM + SMT state | UFC-021..037 | 17 | 17 |
| Stage 2 — DAG-mempool (Narwhal) | UFC-038..051 | 14 | 1 |
| Stage 3 — BFT-ordering (Bullshark) + devnet | UFC-052..063 | 12 | 1 |
| Stage 4 — Storage, sync, indexer-база | UFC-064..075 | 12 | 2 |
| Stage 5 — Dev-experience + AI agents | UFC-076..099 | 24 | 3 |
| Stage 6 — Экономика и validator-слой | UFC-100..111 | 12 | 3 |
| Stage 7 — Шардирование | UFC-112..128 | 17 | 3 |
| Stage 8 — Rollup (zkVM) + Channels | UFC-129..147 | 19 | 2 |
| Stage 9 — Security, formal verification, audit | UFC-148..159 | 12 | 2 |
| Сквозные треки | UFC-160..173 | 14 | 1 |
| UI-фундамент (Stage 0, P0-11..P0-14) | UFC-174..177 | 4 | 4 |
| UI-клиент (Stage 1, P1-11..P1-15) | UFC-178..182 | 5 | 5 |
| **Всего** | UFC-001..182 | **182** | **62** |

UFC-015 и UFC-016 — `IN PROGRESS (P0-07)`: черновики `THREAT_MODEL.md` и
`dag_consensus.tla` подготовлены, ожидают ревью человеком; в счётчике DONE не
учтены (статус меняет ревьюер коммитом, правило commit-linked).

UI-фундамент вынесен из Stage 5 в Stage 0 (см. `analytics/prompt-stage0.md` §2):
UFC-174 — `DONE (P0-11)`; UFC-175 — `DONE (P0-12)`; UFC-176 — `DONE (P0-13)`;
UFC-177 — `DONE (P0-14)`. UI-клиент вынесен из Stage 5 в Stage 1
(`analytics/prompt-stage1.md` §2): UFC-178 — `DONE (P1-11)`, UFC-179 —
`DONE (P1-12)`, UFC-180 — `DONE (P1-13)`, UFC-181 — `DONE (P1-14)`,
UFC-182 — `DONE (P1-15)`.
UFC-095..098 остаются `TODO` (Stage 5).

В счётчиках Stage 1–9, сквозных треков и UI-клиента учтены фактически закрытые
задачи (`DONE`) — принятые ADR-документы и закрытые кодовые задачи (Stage 1:
`UFC-025..037`, P1-01..P1-10; UI-клиент: `UFC-178..182`, P1-11..P1-15), даже если
остальные кодовые задачи стадий ещё `TODO`; всего `DONE` — 62/182.

Обозначения треков: `core`, `vm`, `state`, `dag`, `bft`, `net`, `storage`,
`api`, `mcp`, `acp`, `sdk`, `ui`, `economics`, `governance`, `security`,
`ops`, `docs`. «Инв. N» — инвариант N из ARCHITECT §5.

---

## Stage 0 — Фундамент

Preconditions: пустой репозиторий (LICENSE Apache-2.0 в корне).

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-001 | Зафиксировать ADR-0006 (криптография: secp256k1 + BLS12-381 + blake3/keccak) | docs | — | ADR-0006; наследование Strangecoin ADR-0001/0003 | DONE |
| UFC-002 | Зафиксировать ADR-0009 (P2P: TCP + Noise XX, собственный стек) | docs | — | ADR-0009 | DONE |
| UFC-003 | Зафиксировать ADR-0012 (governance: UFIP + activation epoch) | docs | — | ADR-0012 | DONE |
| UFC-004 | Workspace skeleton: crates `ufc-core`, `ufc-net`, `ufc-storage`, `ufc-wallet`, `ufc-node`, `ufc-api` + правила зависимостей §9.1 | core | — | ARCHITECT §9.1 | DONE (P0-01) |
| UFC-005 | CI: 3 платформы, gate `cargo test` + `clippy -D warnings` | ops | UFC-004 | ROADMAP DoD | DONE (P0-02) |
| UFC-006 | `ufc-core/serialize.rs`: каноническая бинарная кодировка tx/genesis, `txid` (blake3), `format_version` | core | UFC-004 | Инв. 11 | DONE (P0-03) |
| UFC-007 | Golden-векторы сериализации + proptest (roundtrip, каноничность) | security | UFC-006 | ARCHITECT §3.1 | DONE (P0-03) |
| UFC-008 | `ufc-wallet`: secp256k1 ECDSA, подпись канонических байтов | wallet | UFC-006 | ADR-0006 | DONE (P0-04) |
| UFC-009 | Keystore AES-256-GCM + PBKDF2 ≥210k; `OperatorKeystore`/`AgentKeystore` compile-time split | wallet | UFC-008 | Инв. 24; ADR-0010 | DONE (P0-04) |
| UFC-010 | HD BIP-39/44 `m/44'/1234'/...`, bech32 HRP `ufc1/tufc1/rufc1` | wallet | UFC-008 | ADR-0006/0010 | DONE (P0-04) |
| UFC-011 | Replay protection: `chain_id` (1/2/3), nonce строго монотонный | core | UFC-006 | Инв. 2 | DONE (P0-05) |
| UFC-012 | Детерминированный `genesis.json` + `EXPECTED_GENESIS_HASH`; pre-mint cap + параметры tail emission 0.6%/год | core | UFC-006 | Инв. 10; ADR-0012 | DONE (P0-05) |
| UFC-013 | Лимиты `MAX_TX_SIZE/MAX_MESSAGE_SIZE/MAX_BATCH_TXS`; length-prefixed framing с проверкой до аллокации | net | UFC-006 | Инв. 8 | DONE (P0-06) |
| UFC-014 | `tracing` structured logging; typed errors (`error.rs`); EventBus skeleton | core | UFC-004 | ARCHITECT §11 (anti-goals) | DONE (P0-02) |
| UFC-015 | `docs/security/THREAT_MODEL.md`: STRIDE, векторы 1–28 | security | — | ARCHITECT §6 | IN PROGRESS (P0-07) |
| UFC-016 | `docs/spec/dag_consensus.tla` skeleton (safety: no conflicting certs finalized; liveness) | security | UFC-015 | ARCHITECT §3.17 | IN PROGRESS (P0-07) |
| UFC-017 | Reproducible builds: cosign + SLSA provenance в release CI | ops | UFC-005 | Инв. 14 | DONE (P0-08) |
| UFC-018 | cargo-fuzz targets: serialize, framing | security | UFC-007 | ARCHITECT §3.17 | DONE (P0-06) |
| UFC-019 | `analytics/BACKLOG.md` создан (этот документ), связан с ADR/spec | docs | UFC-001..003 | ROADMAP Этап 0 | DONE |
| UFC-020 | README.md: позиционирование UFC (DAG + BFT + sharding + rollup + agent-native) | docs | — | ROADMAP Этап 0 | DONE (P0-09) |

DoD Stage 0: тесты green на 3 платформах; golden-векторы; wallet roundtrip
(sign/verify/replay-reject); genesis hash сверяется; threat model + TLA+
ревьюнуты; reproducible builds в CI; changelog `0.1.0 — foundation`.

Сверка P0-10 (сводный промпт, нового UFC ID не вводит): интеграционный тест
`crates/ufc-node/tests/stage0_integration.rs` (keystore → HD → canonical tx →
sign/verify → replay → framing → genesis hash) и запись `CHANGELOG.md`
`0.1.0 — foundation` созданы. DoD-пункты по golden-векторам, wallet
roundtrip, genesis, reproducible builds и changelog закрыты
(UFC-004..014, UFC-017..020 — `DONE`). Переносы:
- `UFC-015`/`UFC-016` остаются `IN PROGRESS (P0-07)`: черновики готовы,
  пункт «ревьюнуты» исполняет ревьюер коммитом (правило commit-linked).
- UI-фундамент P0-11..P0-14 (UFC-174..177) не реализован на момент 0.1.0:
  P0-10 зависит только от P0-01..P0-09 (`prompt-stage0.md` §8), промпты
  P0-11..P0-14 исполняются следующими коммитами; в `CHANGELOG.md` помечен
  как запланированный. UFC-095..098 остаются `TODO` (Stage 5).

Счётчик Stage 0 в сводке не меняется (18/20): P0-10 не добавляет новый UFC ID.

Сверка CI (фикс джобов run 50523337209, коммит `b32b761`; новых ID не вводится —
UFC-005, UFC-018): шаг `Build fuzz targets` в `.github/workflows/ci.yml`
выполняет `cargo +nightly fuzz build` — явный nightly обязателен, так как корневой
`rust-toolchain.toml` (`1.97.1`) переопределяет тулчейн, установленный
`dtolnay/rust-toolchain@nightly`, а `-Zsanitizer=address` от cargo-fuzz принимается
только nightly. Падение матрицы `check` из-за `clippy::manual_option_zip` в
`ufc-vm-wasm/src/host.rs` закрыто коммитом `d91ff68` (P1-04, замена на `.ok().zip`).

Сверка CI (фикс джоба run 51603932409, коммит `6ccdcba`; новых ID не вводится —
UFC-005, UFC-182): падение шага `Clippy` только на `check (ubuntu-latest)`
вызвано Linux-веткой `#[cfg(target_os = "linux")]` в
`crates/ufc-ui/tests/launcher_screenshots.rs`: `png::Decoder::new` требует
`BufRead + Seek` (передан `fs::File` без `BufReader`), а
`reader.output_buffer_size()` возвращает `Option<usize>` в `png 0.18.1`.
Исправлено обёрткой `BufReader` и явным `.expect`; проверено кросс-таргетной
компиляцией `x86_64-unknown-linux-gnu` с `-D warnings`.

Сверка CI (фикс джобов run 51626628305 / 51821668617, коммит `bfac121` и
последующий фикс; новых ID не вводится — UFC-005, UFC-037, UFC-182):
1) после `bfac121` шаг `Clippy` на `ubuntu-latest` стал зелёным, но вскрылся
шаг `Test`: `02-Wallet-dark.png: расхождение с golden-скриншотом` — 12 PNG в
`docs/ui/screenshots/` были побайтово сгенерированы на Windows, тогда как
пиксельный golden-gate включён только на Linux (`#[cfg(target_os = "linux")]`)
и отличается растеризацией текста. Golden перегенерированы на `ubuntu-latest`;
каноническая платформа зафиксирована в `crates/ufc-ui/README.md`.
2) следующим замаскированным отказом на Ubuntu стал differential-кейс
`host_weight_out_of_gas` (`crates/ufc-vm-wasm/tests/differential.rs`): при
`gas_limit = 250` расхождение таблиц fuel wasmi/wasmtime (правило
`COMPARE_GAS_USED = false`) выводило кейс на границу — на Windows оба движка
давали `OutOfGas`, на Ubuntu wasmtime укладывался в 240 gas. Лимит перенесён
на 215 (вне зоны расхождения), проверка отката буферизованной записи сохранена.

Сверка CI (устранение корневых причин тех же падений; новых ID не вводится —
UFC-005, UFC-037, UFC-182):
1) `crates/ufc-ui/tests/launcher_screenshots.rs` +
   `crates/ufc-ui/tests/golden/screenshots.json`: пиксельный golden-gate
   привязан к канонической платформе (`canonical_os: linux`, `runner_image:
   ubuntu-26.04`) и включается только при `UFC_UI_GOLDEN=1`; манифест хранит
   SHA-256 каждого PNG и отвергает goldens, перезаписанные на другой ОС
   (регенерация — `UFC_UI_UPDATE_GOLDEN=1` на каноническом раннере). В
   `.github/workflows/ci.yml` плавающий `ubuntu-latest` заменён на
   `ubuntu-26.04`, `UFC_UI_GOLDEN=1` выставляется только для
   `check (ubuntu-26.04)`.
2) `crates/ufc-vm-wasm/tests/differential.rs`: удалён магический
   `gas_limit = 215` в `host_weight_out_of_gas`; добавлен свип
   `differential_out_of_gas_rollback_is_independent_of_fuel_tables` с лимитами
   из весов host-функций: ниже веса первой host-операции оба движка обязаны
   дать `OutOfGas`, при любом `OutOfGas` эффекты откатываются, при высоком
   лимите статус/эффекты совпадают. Расхождение fuel-таблиц в промежуточной
   зоне больше не ломает тест.
3) Гигиена CI: `actions/checkout`, `actions/setup-node`,
   `actions/upload-artifact` обновлены до v7 (Node 24) — устранены 5
   deprecation-warning annotation.

Сверка CI (run 51827505083, PR #2 `diag/linux-screenshots`, коммит `3b05973`;
новых ID не вводится — UFC-005, UFC-037, UFC-182): в диагностическом коммите
пиксельная сверка goldens была временно отключена для генерации Linux-скриншотов,
что вскрыло шаг `Test` джоба `check (ubuntu-latest)` (exit code 101) на том же
differential-кейсе `host_weight_out_of_gas` (`gas_limit = 250`, граница
fuel-таблиц wasmi/wasmtime). Пин target Cranelift (`012c449`, run 51829966250)
причину не устранил; перенос лимита на 215 (`c8b8516`, run 51831065132) и
перегенерация goldens на `ubuntu-26.04` (`dd6fad2`, run 51833083262) дали
зелёные прогоны; корневое закрытие в `2c4187d` (run 51921734272, success) —
свип от весов host-функций, канонический раннер с манифестом SHA-256 и actions v7.
Дополнительно в `.github/workflows/release.yml` `actions/checkout`,
`actions/upload-artifact`, `actions/download-artifact` обновлены до v7, а
`ubuntu-latest` заменён на `ubuntu-26.04` (устранены warning'и Node 20 в
release-сборках).

---

## Stage 1 — Ядро + WASM VM + SMT state (single-validator)

Preconditions: Stage 0 закрыт.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-021 | Зафиксировать ADR-0007 (WASM/wasmi) | docs | UFC-020 | ADR-0007 | DONE |
| UFC-022 | Зафиксировать ADR-0008 (SMT + witness v2, ZK-friendly) | docs | UFC-020 | ADR-0008 | DONE |
| UFC-023 | Зафиксировать ADR-0014 (gas metering) | docs | UFC-020 | ADR-0014 | DONE |
| UFC-024 | Зафиксировать ADR-0015 (precompiles) | docs | UFC-020 | ADR-0015 | DONE |
| UFC-025 | `ufc-core/state.rs`: SMT, `apply_block/unapply_block` (чистые), `root_after(block) == block.state_root` | state | UFC-021..024 | ADR-0008; инв. 1 | DONE (P1-01) |
| UFC-026 | Witness v2: `prove_storage/verify_storage_proof`, code preimages (`blake3(code)==code_hash`) | state | UFC-025 | ADR-0008 | DONE (P1-02) |
| UFC-027 | Stateless verify: `verify_block_stateless` + light-client тест | state | UFC-026 | ADR-0008 | DONE (P1-02) |
| UFC-028 | `ufc-vm-wasm`: wasmi runtime, host functions (secp256k1_verify, bls_verify, blake3, keccak, storage_read/write, call/delegatecall/staticcall, block_context, gas_left, emit_log) | vm | UFC-021 | ADR-0007 | DONE (P1-03) |
| UFC-029 | Precompiles: ecrecover, sha256, keccak, blake3, bls_aggregate, modexp | vm | UFC-028 | ADR-0015 | DONE (P1-04) |
| UFC-030 | Gas metering: instruction counting + host weights | vm | UFC-028 | ADR-0014 | DONE (P1-05) |
| UFC-031 | VM limits: code 24KB, storage 1MB, depth 1024; reentrancy guard | vm | UFC-028 | Инв. (threat 20) | DONE (P1-06) |
| UFC-032 | JSON ABI (+ задел на WIT) | vm | UFC-028 | ARCHITECT §3.2 | DONE (P1-07) |
| UFC-033 | Tx-типы: `transfer` / `create` / `call` / `blob` (DA-заготовка) / `stake_deposit` / `stake_withdraw` | core | UFC-025 | ADR-0004/0018 (заготовки) | DONE (P1-08) |
| UFC-034 | Receipts: `Receipt { gas_used, logs, status }`, неизменность | state | UFC-025 | Инв. 13 | DONE (P1-08) |
| UFC-035 | `ufc-core/economics.rs`: fixed block gas limit, `min_relay_fee` (фаза 0), `block_reward_at_epoch` | economics | UFC-033 | ADR-0019 (контур) | DONE (P1-09) |
| UFC-036 | `ufc-core/governance.rs`: `consensus_version`, activation epoch механизм, UFIP struct | governance | UFC-033 | ADR-0012; инв. 22 | DONE (P1-09) |
| UFC-037 | Differential testing wasmi vs wasmtime; fuzz vm/gas; regtest e2e tx→block→state→receipt | security | UFC-025..032 | ARCHITECT §3.17 | DONE (P1-10) |

DoD Stage 1: single-node regtest полный цикл; deploy/call контрактов; witness
verify проходит; fuzzing 0 crashes за 7 дней; changelog `0.2.0 — core + VM +
state`.

Сверка P1-03 (нового UFC ID не вводит): крейт `ufc-vm-wasm` добавлен в
workspace; в `ufc-core/vm_traits.rs` — трейты `Host`/`Executor` (инверсия по
§9.1, `ufc-vm-wasm` зависит только от core и audited crypto). Реализованы
загрузка/валидация/инстанциация/invoke, все 12 host functions Этапа 1,
read-only `staticcall`, storage-контекст `delegatecall`, откат эффектов при
revert. Политика детерминизма: `floats(false)`, SIMD/memory64 не включены,
`allow_start_fn(false)`, `consume_fuel(false)`. 12 fixture-контрактов
(`crates/ufc-vm-wasm/tests/fixtures/*.wat`) + 12 интеграционных тестов green;
`cargo tree -p ufc-vm-wasm` не нарушает §9.1. Честные переносы (инвариант #29):
precompiles — P1-04 (UFC-029), gas metering/`gas_left` — P1-05 (UFC-030),
лимиты/reentrancy — P1-06 (UFC-031), JSON ABI — P1-07 (UFC-032). Параметры,
не зафиксированные ADR (`BLOCK_GAS_LIMIT_PLACEHOLDER`, `ROUND_PLACEHOLDER`,
`BLS_DST`, `MAX_HOST_BUFFER`, host-ABI layout) — константы с
`TODO(ADR-xxxx amendment)` (правило 10 P1-00).

Сверка P1-04 (нового UFC ID не вводит): `ufc-vm-wasm/src/precompiles.rs` —
все 6 прекомпайлов ADR-0015 по фиксированным адресам `0x01..0x06`, доступные
из контрактов через 13-ю host-функцию `ufc.precompile_call`. Реализация только
на audited crates (`secp256k1`, `blst`, `sha2`, `tiny-keccak`, `blake3`);
modexp — через `num-bigint` (без hand-written big-int, новую
production-зависимость вынести на ревью). Golden `tests/golden/precompiles.json` покрывает валидные и
невалидные входы всех 6; fixture `precompile_call.wat` подтверждает вызов всех
6 из WASM. ADR-0015/0014 не фиксируют байтовый ABI, лимиты и gas-веса — это
зафиксировано константами с `TODO(ADR-0015/0014 amendment)` (правило 10 P1-00);
списание gas остаётся за P1-05 (UFC-030). Честные переносы: gas metering —
P1-05, лимиты/reentrancy — P1-06, JSON ABI — P1-07.

Сверка P1-05 (нового UFC ID не вводит): `ufc-vm-wasm/src/gas.rs` и
`gas_weights.rs` — wasmi fuel (`consume_fuel(true)`), конверсия fuel↔gas и
веса host-функций как provisional-константы с `TODO(ADR-0014 amendment)`,
списание ДО операции, `VmError::OutOfGas` в `ufc-core/vm_traits.rs` с полным
revert кадра, реальный `gas_left`, передача остатка gas во вложенный вызов
(`CallRequest.gas_limit`, `CallOutcome.gas_used`, `HostError::OutOfGas`).
Источник лимита — `ExecutionParams.gas_limit`; `BLOCK_GAS_LIMIT_PLACEHOLDER`
остаётся 0 до P1-09 (решение пользователя при исполнении промпта). Golden
`tests/golden/gas.json` фиксирует версию весов, конверсию и `gas_used` на
фикстурах; proptest (256 cases) подтверждает детерминизм `gas_used`. Тесты
покрывают OutOfGas из инструкции, из host-функции, во вложенном вызове и при
рекурсии (явный depth limit 1024 — P1-06/UFC-031, в P1-05 gas-истощение
до guard-а теста). Честные переносы: лимиты/reentrancy — P1-06 (UFC-031),
JSON ABI — P1-07 (UFC-032).

Сверка P1-06 (нового UFC ID не вводит): `ufc-vm-wasm/src/limits.rs` фиксирует
код 24 КБ (`ufc_core::serialize::MAX_CODE_LEN` — единый источник), storage
1 МиБ на контракт, глубину вызовов 1024 и делитель EIP-150 64. Новые
типизированные ошибки `VmError::{CodeTooLarge, StorageLimitExceeded,
DepthLimitExceeded}` в `ufc-core/vm_traits.rs`; `call_depth` проходит через
`ExecutionParams`/`CallRequest` (инверсия ARCHITECT §9.1 сохранена). Лимит
storage проверяется до буферизации записи (инвариант #8); полный per-contract
учёт — Stage 4/RocksDB, честно оговорён в docs. Режим reentrancy выбран
EIP-150-стиль (gas-limited): повторный вход разрешён, вложенный кадр получает
63/64 остатка gas, глубина ограничена жёстко; ADR-0007 режим не фиксирует —
константы и режим помечены `TODO(ADR-0007 amendment)` (правило 10 P1-00).
Checked arithmetic в `limits.rs`, `executor.rs` и `abi.rs` (без паник).
Фикстуры `code_too_large.wat`, `storage_limit.wat`, `reentrant_call.wat`,
`arith_overflow.wat`; golden `tests/golden/vm_limits.json`; тест
`tests/vm_limits.rs`. Временный depth-guard=32 в тестовом хосте `gas_metering.rs`
заменён реальным лимитом 1024 (gas по-прежнему истощается раньше).
Честный перенос: JSON ABI — P1-07 (UFC-032).

Сверка P1-07 (нового UFC ID не вводит): `ufc-core/src/abi_codec.rs` фиксирует
каноническую упаковку вызова (инвариант #11): `format_version: u16` |
`selector: [u8; 4]` | `count: u32` | `tag: u8` + значение; типы
`u256/i256/address` — 32 байта LE, `bytes/string` — `u32 length-prefix`,
массивы и fixed map — `u32 count`. Лимиты проверяются до аллокации, все
ошибки типизированы (`AbiCodecError`).
`ufc-vm-wasm/src/json_abi.rs` — serde-схема `AbiDocument` (функции/входы/выходы,
события для `emit_log`, типы u256/i256/bytes/bool/address/string/arrays/fixed
maps) и сверка с каноническим кодеком; `serde` добавлен в runtime-зависимости,
`serde_json` остаётся dev-зависимостью и в consensus-путь не попадает. Golden:
`ufc-core/tests/golden/abi.json` (упаковка), `ufc-vm-wasm/tests/golden/abi.json`
(ABI JSON, selector, event_id), `ufc-vm-wasm/tests/golden/abi.wit`; тесты
`tests/abi_codec.rs` (proptest roundtrip) и `tests/json_abi.rs` (ABI JSON →
упаковка → fixture `abi_echo.wat` → декод логов → roundtrip). WIT — частичная
генерация (`ufc-vm-wasm/src/wit.rs`, example `gen_wit`): u256/i256/address
lowering в `list<u8>` (32 байта LE, дополнительный код для i256), fixed map —
в `list<tuple<K,V>>` с проверкой длины декодером; ADR-0007 не фиксирует схему
lowering, имя пакета и вывод селектора — помечено `TODO(ADR-0007 amendment)`,
текст `.wit` не валидируется WIT-парсером (честный задел, не полноценная
поддержка component model).

Сверка P1-08 (нового UFC ID не вводит): `ufc-core/src/tx_types.rs` фиксирует
типизированную нагрузку всех 6 tx-типов (`TxPayload`) и канонический кодек
`encode_tx_payload`/`decode_tx_payload` поверх оболочки `Transaction` P0-03
(оболочка и golden `serialization.json` не изменены); `signed_bytes` исключает
поле подписи, `receipt_hash = blake3(encode_receipt)` защищает иммутабельность
receipt; `consensus_rules::check_tx_shape` проверяет `chain_id`, тег, длины,
нулевые суммы, 24 КБ кода и min stake. В `ufc-node/src/executor.rs` добавлен
`RegtestExecutor`: sequential single-validator поверх `State` и `WasmExecutor`
(новая зависимость `ufc-node → ufc-vm-wasm`, §9.1 без циклов), проверка
secp256k1-подписи через `ufc-wallet`, in-memory `txid → Receipt`, реестр
`code_hash → code` и регтест-батч blob'ов; `apply_transaction` порождает
`Block{ops, receipts, state_root}` с `old/new` для `unapply_last`. Golden:
`ufc-core/tests/golden/tx_types.json` (6 кодировок + txid),
`ufc-core/tests/golden/receipts.json` (3 receipt + hash); тесты
`ufc-core/tests/tx_types.rs` (9, proptest 512 cases) и
`ufc-node/tests/tx_execution.rs` (6: каждый тип happy path + битая подпись,
replay nonce, недостаточно баланса, code/blob сверх лимита, stake > баланса).
Честные переносы (инвариант #29): DA-механизм и data-fee market для blob —
Stage 8 (`UFC-131`, ADR-0004; executor только валидирует размер и сохраняет
данные); delegation/slashing/экономика стейкинга — Stage 6 (`UFC-103`,
ADR-0018; реализован ровно реестр locked-сумм в слоте SMT); RocksDB для
receipts — Stage 4. Производные параметры, не зафиксированные ADR (отображение
адреса в ключ SMT через `blake3`, адрес контракта `blake3(sender || nonce)`,
дополнение storage-слота до 32 байт, decimals для min stake 1000 UFC) —
константы с `TODO(ADR-xxxx amendment)` (правило 10 P1-00).

Сверка P1-09 (нового UFC ID не вводит): `ufc-core/src/economics.rs` фиксирует
контур фазы 0 (ADR-0019) — `BLOCK_GAS_LIMIT = 30_000_000`
(`TODO(ADR-0019 amendment)`), а `min_relay_fee_base = 1` и `epochs_per_year = 365`
задаются consensus-полями генезиса (BF-22), `check_block_gas`
(инвариант #12 в контуре), `annual_tail_emission` и `block_reward_at_epoch`
из параметров генезиса: до достижения `pre_mint_cap` предложением награда 0,
после — `floor(cap * tail_emission_bps / 10_000 / genesis.epochs_per_year)`
(fixture: 1_000_000_000 × 60 bps / 365 = 16_438 за эпоху), checked-арифметика без паник.
`ufc-core/src/governance.rs` (ADR-0012, инвариант #22): `INITIAL_CONSENSUS_VERSION
= 1`, `Ufip { id, hash, activation_epoch, description }`, `BlockVersion`,
`consensus_version_at_epoch`, `valid_version_for_epoch` (версия меняется только
на границе activation epoch, блок отвергает чужую версию); константы signaling
из ADR-0020 (`7500 bps`, `2 эпохи`), `on_chain_signaling` — честная typed-заглушка
`Error::NotImplemented { issue: "UFC-108" }`. `BLOCK_GAS_LIMIT_PLACEHOLDER`
удалён из `vm_traits.rs`: реальный `BLOCK_GAS_LIMIT` подключён в
`ufc-node/src/executor.rs` (`block_context`, `check_block_gas`) и в тесты
`ufc-vm-wasm`. Интеграционные тесты `ufc-core/tests/economics.rs` (4: против
`config/genesis.json` + `EXPECTED_GENESIS_HASH`, граница активации cap-1/cap,
overflow) и `ufc-core/tests/governance.rs` (6, включая proptest монотонности и
изменения версии только на границе эпохи). Честные переносы (инвариант #29):
полная экономика (EIP-1559-аналог per shard, multidim fees, стейкинг/slashing,
распределение награды внутри эпохи) — Stage 6 (`UFC-103..107`, ADR-0018/0019);
on-chain signaling (BLS-аттестации, 75% за 2 эпохи) — Stage 6 (`UFC-108`,
ADR-0020).

Сверка P1-10 (нового UFC ID не вводит): `ufc-vm-wasm/tests/differential.rs`
прогоняет единый корпус и последовательность вызовов на `WasmExecutor`
(wasmi) и `WasmtimeExecutor` (test-only `wasmtime = 50.0.5` в
`[dev-dependencies]`, прод-зависимости не изменены). Сравниваются status,
storage-эффекты, логи и класс типизированной ошибки; `gas_used` не
сравнивается (разные таблицы стоимости инструкций, правило зафиксировано
константой `COMPARE_GAS_USED = false` в тесте). Общий gate подмножества WASM
(`floats(false)`, `allow_start_fn(false)`) выполняется через `wasmi::Module`.
Корпус — все 22 fixture-контракта P1-03..P1-07, канонические ABI-вызовы
(`golden/abi.json`), входы всех 6 прекомпайлов (`golden/precompiles.json`),
negative/OOG-кейсы; `wasm-smith` не применяется (достаточно фикстурного
корпуса, покрывающего весь host-ABI). В `fuzz/` добавлены таргеты
`vm_host_functions`, `gas_metering`, `abi_codec` (общий харнесс
`fuzz/harness/src/lib.rs` с in-memory `FuzzHost`, все фикстуры вшиты через
`include_str!`; smoke-тесты по 60 с на каждый таргет в
`fuzz/harness`), существующие `serialize_roundtrip`/`framing_decode`
сохранены; CI fuzz-джоба остаётся build-only (`continue-on-error`, как в
P0-06). Интеграционный тест `ufc-node/tests/stage1_regtest.rs` проходит
полный цикл genesis → funded account → transfer → create → call → receipt →
state root → `verify_block_stateless` (включая reject без code preimage) →
unapply/apply roundtrip на `State` и `RegtestExecutor`. `CHANGELOG.md`:
записан `0.2.0 — core + VM + state`.

Сверка BF-01/BF-18 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-025): в `ufc-core/src/state.rs` `apply_ops` при `undo` применяет ops в обратном порядке (блок с ≥2 ops на один ключ ранее откатывался к промежуточному значению); в `tests/state_proptest.rs` `block_from` вычисляет `old` последовательно по мере применения ops, добавлены детерминированный тест `unapply_restores_original_value_after_repeated_ops` и proptest `apply_unapply_restores_pre_state_with_repeated_keys` (2–5 ops на 1–2 ключах, insert/update/delete). Оба новых теста падают на непрефиксной версии; golden-векторы и статус `UFC-025` (`DONE (P1-01)`) не меняются.

Сверка BF-02 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-033): в `ufc-core/src/consensus_rules.rs` добавлен `RulesError::StakeOwnerMismatch { sender, validator }`; в `ufc-node/src/executor.rs` ветка `StakeWithdraw` отклоняет вывод, если `validator != sender` (self-custody в границах Stage 1; делегирование и per-staker реестр — Stage 6, UFC-103/ADR-0018). В `ufc-node/tests/tx_execution.rs` success-путь переведён на вывод со своего ключа и добавлен регрессионный тест `stake_withdraw_rejects_non_owner` (чужой вывод reject'ится без изменения root, locked-слота, балансов и nonce). Golden-векторы и статус `UFC-033` (`DONE (P1-08)`) не меняются.

Сверка BF-03 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-026/027): в `ufc-core/src/witness.rs` добавлен `WitnessError::OldValueMismatch` и проверка `verify_ops_old_values` сразу после `verify_proof` — каждый `StateOp.old` сверяется строго с верифицированным pre-state (включая `None` ↔ отсутствие ключа), до восстановления дерева и `apply_block`; в `ufc-core/src/state.rs` добавлен `StateError::OldValueMismatch` и проверка `verify_op_old` в `apply_ops` на прямом ходе (последовательный cursor, совместимый с BF-01/BF-18; при `undo` не выполняется). В `tests/witness_v2.rs` добавлены регрессионные тесты на подмену `old` в account/storage ops (при валидном `block.state_root`) и на откат полного `apply_block`; тест `multi_proof_shares_common_prefixes` избавлен от повторного apply с устаревшими `old`. Попутно `ufc-node/src/executor.rs` в stake deposit/withdraw теперь объявляет `old`/`new` = `None` для отсутствующего/очищенного слота (ранее `Some(0)` ломал `unapply_block`), а `apply_ops` обновляет `storage_root` после каждого op для согласованного последовательного `old`; в `tests/tx_execution.rs` добавлен roundtrip `stake_ops_unapply_restore_pre_state_root`. Формат witness и golden-векторы не меняются, статусы `UFC-026`/`UFC-027` (`DONE (P1-02)`) не меняются.

Сверка BF-04 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-026/027): в `ufc-core/src/witness.rs` добавлен `required_code_hashes`, объединяющий `code_hash != EMPTY_HASH` из верифицированных аккаунтов пре-стейта и из `new`-значений всех `StateOp::Account` блока (создание и обновление кода контракта). `verify_code_preimages::<H>` и проверка наличия каждого обязательного преимажа перенесены до восстановления SMT и `apply_block`; отсутствие преимажа (включая create-оп) → `WitnessError::MissingCodePreimage`, что обеспечивает `H::hash(code) == code_hash` при stateless-исполнении (P1-02, ADR-0008). В `tests/witness_v2.rs` добавлены регрессионные тесты на create без преимажа / с чужим преимажем, на смену `code_hash` и на создание EOA без кода; в `ufc-node/tests/stage1_regtest.rs` преимаж создаваемого контракта теперь включается в witness блока create и проверяется typed reject без него. Формат witness и golden-векторы не меняются, статусы `UFC-026`/`UFC-027` (`DONE (P1-02)`) не меняются.

Сверка BF-05 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-033/034): в `ufc-node/src/executor.rs` добавлен per-block индекс `side_index: Vec<BlockSide>` (blob_index + code_hash/code_previous), параллельный `blocks` (включая `allocate_dev_funds`); запись в `blobs`/`codes` отложена до успешного `state.apply_block`, а `unapply_last` откатывает оба реестра — `blobs.truncate(index)` и восстановление предыдущего преимажа по `code_hash` (или удаление при его отсутствии, что корректно при повторном деплое одного байткода). В `ufc-node/tests/tx_execution.rs` добавлены регрессионные тесты `unapply_last_reverts_blob_and_code_registries` (unapply → reapply с проверкой root, receipts, `code()`, `blobs()`) и `unapply_last_restores_previous_code_preimage_on_duplicate_deploy`. Golden-векторы и статусы `UFC-033`/`UFC-034` (`DONE (P1-08)`) не меняются.

Сверка BF-06 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-178): в `ufc-ui/src/launcher.rs` `set_screen` теперь вызывает `self.wallet.wipe_secrets()` при уходе с `Screen::Wallet` (Esc, Tab/Enter по навигации, клик по другому экрану), затирая мнемонику и пароли из `WalletPanel` при прерванном `WalletMode::Create` (P1-11 треб. 5, инвариант #15). В `ufc-ui/tests/wallet_client.rs` добавлен регрессионный тест `screen_switch_wipes_wallet_secrets` (уход через Esc и через `set_screen`, проверка `secrets_wiped()`, `mnemonic_phrase()`, `Debug` без секретов; повторный выбор `Screen::Wallet` секреты сохраняет). Golden-векторы и статус `UFC-178` (`DONE (P1-11)`) не меняются.

Сверка BF-08 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-028): в корневом `Cargo.toml` зависимость `wasmi` закреплена через `default-features = false` с features `["auto-dispatch", "stable", "std", "validate", "wat"]` — без `simd` и `memory64` (последний ранее входил в `default`, из-за чего `memory64`-модули принимались вопреки документации). Добавлены негативные фикстуры `tests/fixtures/{simd,relaxed_simd,memory64}_rejected.wat`, регрессионный тест `simd_relaxed_simd_and_memory64_are_rejected_by_determinism_policy` в `vm_host_functions.rs` и соответствующие кейсы в differential-корпус; все три расширения отвергаются валидатором с `VmError::InvalidBytecode` в обоих движках. Политика детерминизма в `ufc-vm-wasm/src/lib.rs` и `README.md` приведена в соответствие с реальной сборкой. Golden-векторы и статус `UFC-028` (`DONE (P1-03)`) не меняются.

Сверка BF-09 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-032): протухшая строка таблицы «Честный статус» в `crates/ufc-vm-wasm/README.md` («JSON ABI / WIT | P1-07 (UFC-032), не реализовано») приведена в соответствие с кодом и BACKLOG: реализованы `src/json_abi.rs`, `src/wit.rs` (частичная генерация WIT), канонический кодек `ufc_core::abi_codec`, golden `tests/golden/abi.json` / `abi.wit`, тесты `tests/json_abi.rs` и пример `examples/gen_wit.rs`; также дополнены разделы «Состав» и «Тесты». Код, golden-векторы и статус `UFC-032` (`DONE (P1-07)`) не меняются.

Сверка BF-10 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-031): фикстура `crates/ufc-vm-wasm/tests/fixtures/arith_overflow.wat` теперь вызывает реальный integer overflow (`i32.div_s -2147483648 -1` → `integer overflow`), а прежний путь деления на ноль вынесен в `arith_div_zero.wat` (делитель из входных байтов по адресу 0). В `tests/vm_limits.rs` оба случая проверяются на типизированный `VmError::Invoke` с уточнением `reason` (`integer overflow` / `integer divide by zero`), без паники; оба кейса добавлены в differential-корпус (`tests/differential.rs`) и fuzz-корпус (`fuzz/harness/src/lib.rs`), README крейта дополнен. Golden-векторы и статус `UFC-031` (`DONE (P1-06)`) не меняются.

Сверка BF-11 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-030/034): в `ufc-core/src/vm_traits.rs` добавлены `VmFailure { error, gas_used }` и `Executor::execute_with_failure` (fallback `gas_used: 0` только для executor'ов без metering, с doc-комментарием); `WasmExecutor` переопределяет метод и пробрасывает фактический расход из remaining fuel кадра при любом провале (trap/revert/лимиты/host error), сохраняя семантику `OutOfGas { used }`; `vm_failure_receipt` в `ufc-node/src/executor.rs` теперь берёт `gas_used` из `VmFailure`, а не обнуляет его для не-OOG ошибок. В `ufc-node/tests/tx_execution.rs` OOG-путь дополнен проверкой `gas_used <= 1` (при лимите 1 wasmi прерывает до списания топлива за блок инструкций) и добавлен регрессионный тест `failed_vm_calls_report_actual_gas_used` (trap/revert → `gas_used > 0`, детерминизм receipt при `unapply_last` + reapply), в `ufc-vm-wasm/tests/gas_metering.rs` — `execute_with_failure_reports_gas_for_non_oog_errors`. Golden-векторы и статусы `UFC-030` (`DONE (P1-05)`) / `UFC-034` (`DONE (P1-08)`) не меняются.

Сверка BF-15 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится, статусы задач не меняются): итог сводки исправлен «61» → «62» (и проза `61/182` → `62/182`) — сумма строк сводки 18+17+1+1+2+3+3+3+2+2+1+4+5 и число табличных строк `DONE` равны 62. Пропущенная 62-я задача — `UFC-036` (`DONE (P1-09)`, `ufc-core/governance.rs`): в `5d6b0e4` закрылись `UFC-035`/`UFC-036`, но итог и строка Stage 1 выросли только на 1; в `e95c735` строка Stage 1 поправлена на +2, а итог — снова на +1, откуда и возник отрыв на единицу. Метрика P1-14 исправлена «34 теста» → «42 теста в 9 файлах»: на момент аудита (`stage1_dod_audit.md`) было 39 тестов в 8 файлах, BF-13 (`7af24e4`) добавил `tools/explorer/tests/screenshots_golden.test.ts` ещё с 3 тестами. Чек #10 `analytics/stage1_dod_audit.md` снят из FAIL в OK.

Сверка BF-16 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится, статусы задач не меняются): принят Amendment 1 в `docs/ADR/0014-gas-metering.md` (новая секция, принятое решение не переписывается задним числом; запись в `CHANGELOG.md` по `docs/ADR/README.md:49-50`) — fuel-счётчик `wasmi 2.0.6` с `FUEL_PER_GAS = 1`, таблица весов host functions (`GAS_WEIGHTS_VERSION = 1`) и веса прекомпайлов зафиксированы как normative-источник инструкционных весов Stage 1 с оговоркой consensus-стабильности (смена версии wasmi / весов / конверсии — UFIP + activation epoch; калибровка UFC-169 остаётся открытой). Обновлены комментарии `TODO(ADR-0014 amendment)` в `crates/ufc-vm-wasm/src/{gas.rs,gas_weights.rs,precompiles.rs,lib.rs}` и `README.md`, а также протухшие ссылки на `BLOCK_GAS_LIMIT_PLACEHOLDER = 0` в `analytics/ECONOMICS.md` / `ECONOMICS_RUS.md` на фактический `BLOCK_GAS_LIMIT = 30_000_000` (`ufc-core/src/economics.rs`). Чек #6 `analytics/stage1_dod_audit.md` снят из FAIL в OK. Код, golden-векторы и статусы `UFC-023` / `UFC-030` (`DONE`) не меняются.

Сверка BF-17 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится, статусы задач не меняются): закрыт тест-гэп P1-05 треб. 6 («gas исчерпан при depth limit») — в `crates/ufc-vm-wasm/tests/vm_limits.rs` и `tests/gas_metering.rs` добавлены регрессионные тесты `out_of_gas_at_depth_limit_boundary_reverts_effects`: старт на глубине `MAX_CALL_DEPTH - 1` с бюджетом 850 и старт на `MAX_CALL_DEPTH - 2` с подбором бюджета 1700..2100 (EIP-150-вызов доходит до кадра `MAX_CALL_DEPTH - 1`), упреждающее списание веса `call` (700) даёт `OutOfGas`, а не `DepthLimitExceeded`, буферизованная запись и логи откатываются. Явный вход в кадр `MAX_CALL_DEPTH` при избытке gas по-прежнему даёт `DepthLimitExceeded` → `ContractRevert` (резервирование nested-call gas — отдельный BF-19). Консенсусный код, golden-векторы и статус `UFC-030` (`DONE (P1-05)`) не меняются.

Сверка BF-19 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится, статусы задач не меняются): в `crates/ufc-vm-wasm/src/gas.rs` добавлены хелперы `reserve` (авансовое списание fuel по `gas_to_fuel`) и `refund` (возврат неиспользованного остатка с клампингом к резерву и начальному топливу кадра); `host.rs::do_call` резервирует EIP-150 `nested_limit` до `ctx.host.call` и возвращает `nested_limit - outcome.gas_used` после возврата, а при `HostError::OutOfGas` резерв не возвращается (`gas::trap_out_of_gas` обнуляет fuel вызывающего кадра). При `FUEL_PER_GAS = 1` итоговый `gas_used` по-прежнему равен `R - outcome.gas_used` (а при child `OutOfGas` — полному лимиту кадра), поэтому консенсусный код, golden-векторы `tests/golden/gas.json` и статусы `UFC-030` (`DONE (P1-05)`) / `UFC-031` (`DONE (P1-06)`) не меняются; doc + `TODO(ADR-0014 amendment)` фиксируют consensus-чувствительность резервирования при смене конверсии. Добавлены регрессионные тесты `reserve_charges_upfront_and_refund_returns_unused_gas`, `refund_never_exceeds_reserved_or_initial_frame_fuel`, `reserve_without_fuel_traps_out_of_gas` в `gas.rs` и `nested_call_reserves_limit_and_refunds_unused_gas`, `nested_out_of_gas_burns_reserved_gas` в `crates/ufc-vm-wasm/tests/gas_metering.rs`.

Сверка BF-20 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-028): в `crates/ufc-core/src/vm_traits.rs` добавлен `VmError::MissingExport { name }` (`#[error("missing export: {name}")]`), а `MissingImport { module, name }` сохранён для подлинно отсутствующих host-импортов; `executor.rs` (`invoke`, `memory`) и `abi.rs::memory` теперь репортят `MissingExport` вместо `MissingImport { module: "contract" }`. Reference-исполнитель wasmtime в `tests/differential.rs` приведён к той же семантике (отсутствующий экспорт → `MissingExport`, несовпадение сигнатуры → `Instantiation`), в `error_class` добавлен класс `MissingExport`; в `tests/vm_host_functions.rs` обновлены ожидания и проверен `Display` (`missing export: invoke` / `memory`). Консенсусные байты, golden-векторы и статус `UFC-028` (`DONE (P1-03)`) не меняются.

Сверка BF-21 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-034): в `crates/ufc-core/src/serialize.rs` добавлен `SerializeError::LogCountOverflow` и хелпер `receipt_log_count`, заменяющий `u32::try_from(len).unwrap_or(u32::MAX)`; `encode_receipt` и `receipt_hash` стали fail-typed (`Result<_, SerializeError>`), без молчаливого усечения счётчика логов. Обновлены вызывающие тесты (`ufc-core/tests/{tx_types,witness_v2}.rs`, `ufc-node/tests/tx_execution.rs`), добавлены юнит-тесты на переполнение `u32` (`u32::MAX` / `u32::MAX + 1` / `usize::MAX`), `Display` и roundtrip на границе `MAX_RECEIPT_LOGS`. Decode-сторона по-прежнему ограничена `MAX_RECEIPT_LOGS = 32`; консенсусные байты, golden-векторы и статус `UFC-034` (`DONE (P1-08)`) не меняются.

Сверка BF-22 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-035): выполнено требование P1-09 «параметры — из Genesis, без дублирования хардкодом» — константы `EPOCHS_PER_YEAR` и `MIN_RELAY_FEE` удалены из `crates/ufc-core/src/economics.rs`; в `Genesis` (`crates/ufc-core/src/serialize.rs`) добавлены consensus-поля `epochs_per_year: u64` и `min_relay_fee_base: u128` (канонический порядок — после `tail_emission_bps`), в `config/genesis.json` и `config/genesis.regtest.json` зафиксированы значения 365 и 1. `epoch_tail_emission` делит на `genesis.epochs_per_year` (0 → `EconomicsError::InvalidGenesisParameter { field: "epochs_per_year" }`), `min_fee_for_gas(gas_used, genesis)` умножает на `genesis.min_relay_fee_base` с checked-арифметикой; `BLOCK_GAS_LIMIT` остаётся константой с `TODO(ADR-0019 amendment)` (вне скоупа BF-22). Легитимно пересчитаны канонические хэши генезиса (`EXPECTED_GENESIS_HASH`, `EXPECTED_REGTEST_GENESIS_HASH`) и golden `crates/ufc-core/tests/golden/serialization.json`; кодировки tx/witness/receipt и статус `UFC-035` (`DONE (P1-09)`) не меняются. Добавлены тесты на genesis-параметры, нулевой `epochs_per_year`, нестандартные значения и overflow `min_fee_for_gas`.

Сверка BF-23 (фикс по аудиту `analytics/BUGFIXES-stage1.md`; новых UFC ID не вводится — UFC-025/UFC-033/UFC-034): прямые вызовы `blake3::hash` в `ufc-core` (`serialize.rs::{txid,genesis_hash}`, `tx_types.rs::account_key`) заменены на `<Blake3Hasher as StateHasher>::hash`, `receipt_hash` delegation не меняется; единственная реализация blake3 в ядре — `impl StateHasher for Blake3Hasher` (`state.rs`). ADR-0008 Amendment 1 нормативно фиксирует `StateHasher` как единый хэш-трейт consensus-пути и неизменность L1-идентификаторов (`txid`, `genesis_hash`, `receipt_hash`, `account_key`) при Poseidon-SMT amendment для rollup-пути (смена L1-хэша — UFIP + activation epoch). Добавлен регрессионный тест `crates/ufc-core/tests/hash_trait.rs` (вектор BLAKE3("abc") + граница абстракции на альтернативном `StateHasher`). Канонические байты, golden-векторы и статусы UFC не меняются.

Явные переносы DoD Этапа 1 (инвариант #29, Honesty):
- «Fuzzing: 0 crashes за 7 дней на новых targets» — заменено фактически
  выполненными 60-секундными smoke-прогонами всех новых таргетов и
  build-only CI-джобой; непрерывный 7-дневный прогон (как и 30 дней для
  инварианта #30) относится к операционной задаче Continuous Fuzzing и
  не помечается `DONE` без факта.
- «wasm-smith» (опциональная часть корпуса P1-10, «если применимо») —
  не применён: корпус из 22 fixture-контрактов и golden-векторов ABI/
  precompiles покрывает весь host-ABI и канонический кодек.

---

## Stage 2 — DAG-mempool (Narwhal-слой)

Preconditions: Stage 1 закрыт.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-038 | **ADR-0001 (Narwhal vs Hashgraph)** — ключевая развилка, до кода | docs | — | ADR-0001 | DONE |
| UFC-039 | `ufc-dag/worker.rs`: приём tx от api, батчи ≤MAX_BATCH_TXS, dissemination | dag | UFC-038 | ADR-0001 | TODO |
| UFC-040 | `ufc-dag/primary.rs`: DagBlock{round, batch_hashes, certs[r-1]}, сбор подписей → Certificate (BLS 2f+1) | dag | UFC-039 | Инв. 3 | TODO |
| UFC-041 | `round_manager.rs`: счётчик раундов, тайм-ауты пустых раундов, GC (commit + 3 раунда) | dag | UFC-040 | ADR-0001 | TODO |
| UFC-042 | `cert_store.rs`: content-addressed хранение, LRU + RocksDB backing | dag | UFC-040 | ADR-0016 (контур) | TODO |
| UFC-043 | `equivocation_guard.rs`: double-propose → typed slash-сигнал (исполнение — Stage 6) | dag | UFC-040 | Инв. 4 | TODO |
| UFC-044 | `ufc-net`: DAG_* сообщения (batch/block/vote/cert), codecs + golden-векторы | net | UFC-038 | ADR-0009 | TODO |
| UFC-045 | Rate limiting per peer per message-type; penalty/ban | net | UFC-044 | Инв. 9 | TODO |
| UFC-046 | BLS12-381 ключи валидаторов, registration tx | net | UFC-008 | ADR-0006 | TODO |
| UFC-047 | Комитет конфигурируется genesis/UFIP | governance | UFC-046 | ADR-0012 | TODO |
| UFC-048 | Тесты: 4/7/10 валидаторов, byzantine primary (equivocation, бездействие), partition recovery | dag | UFC-039..044 | ROADMAP Этап 2 | TODO |
| UFC-049 | Property test: tx у честного валидатора попадает в certified-блок при f Byzantine из 3f+1 | security | UFC-048 | Инв. 3 | TODO |
| UFC-050 | Throughput smoke ≥10k tx/s на 7 валидаторах → `docs/ops/benchmarks.md` | ops | UFC-048 | ROADMAP Этап 2 | TODO |
| UFC-051 | BLS агрегация: caching + batch verify | dag | UFC-040 | ROADMAP риски Этап 2 | TODO |

DoD Stage 2: availability через сертификат `2f+1`; certificates верифицируются
всеми; GC без потери данных ordering; changelog `0.3.0 — DAG mempool`.

---

## Stage 3 — BFT-ordering (Bullshark) + финальность + devnet

Preconditions: Stage 2 закрыт.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-052 | **ADR-0002 (Bullshark vs Jolteon/HotStuff)** — до кода | docs | UFC-038 | ADR-0002 | DONE |
| UFC-053 | `ufc-bft/ordering.rs`: fast path (лидер над 2f+1 cert'ами r) / slow path; детерминированный лог `(round, commit_rule, dag_block_id)` | bft | UFC-052 | Инв. 5; ADR-0002 | TODO |
| UFC-054 | VRF leader selection пропорционально стейку | bft | UFC-053 | Инв. 21 | TODO |
| UFC-055 | `finality.rs`: `FinalizedEvent`, light-client proof format (beacon headers + cert) | bft | UFC-053 | ADR-0017 (контур) | TODO |
| UFC-056 | Fallback Jolteon/HotStuff (линейный режим) за feature flag — только деградация | bft | UFC-053 | ADR-0002 amendment | TODO |
| UFC-057 | `ufc-node`: сборка validator-ноды (runtime, EventBus, конфигурация) | core | UFC-053 | ARCHITECT §9 | TODO |
| UFC-058 | `tools/devnet/`: `ufc devnet start --validators N` — one-command local DAG network | ops | UFC-057 | ROADMAP Этап 3 | TODO |
| UFC-059 | Sync engine: докачка DAG после checkpoint; разрыв цикла net↔ordering | net | UFC-053 | ADR-0017 (контур) | TODO |
| UFC-060 | TLC model-checking commit-rule (safety/liveness, малые модели) | security | UFC-053; UFC-016 | dag_consensus.tla | TODO |
| UFC-061 | Differential fuzz: реализация vs reference-модель (mini-interpreter) | security | UFC-060 | ROADMAP риски Этап 3 | TODO |
| UFC-062 | Тесты: reorg невозможен после финальности; partition → slow path; leader equivocation → slash-сигнал | bft | UFC-053..056 | ROADMAP Этап 3 | TODO |
| UFC-063 | Финальность P95 < 1 сек на healthy devnet (7 валидаторов) → benchmarks | ops | UFC-062 | ROADMAP DoD Этап 3 | TODO |

DoD Stage 3: byte-identical линейный лог у всех честных узлов; devnet 7
валидаторов + 3 агент-аккаунта tx→finalized→balance; TLC passes; changelog
`0.4.0`.

---

## Stage 4 — Storage, sync, indexer-база

Preconditions: Stage 3 закрыт. Параллельно со Stage 5.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-064 | Зафиксировать ADR-0016 (storage schema RocksDB CF) | docs | UFC-038; UFC-052 | ADR-0016 | DONE |
| UFC-065 | Зафиксировать ADR-0017 (snapshot sync + witness wire) | docs | UFC-064 | ADR-0017 | DONE |
| UFC-066 | `ufc-storage`: CF `beacon/dag/batches/certs/blobs/transactions/nonces/meta/peers`; `schema.rs` KeyPrefix | storage | UFC-064 | ADR-0016 | TODO |
| UFC-067 | `migrations.rs`: versioned schema migrations | storage | UFC-066 | ADR-0016 | TODO |
| UFC-068 | Snapshot sync per beacon (+ per-shard placeholder) | storage | UFC-065 | ADR-0017 | TODO |
| UFC-069 | Witness wire relay: `GET_WITNESS/WITNESS`, capability negotiation | net | UFC-065 | ADR-0017 | TODO |
| UFC-070 | Pruning: state старше N эпох; archival-режим | storage | UFC-066 | ARCHITECT §3.9 | TODO |
| UFC-071 | Indices: address→balance, txid→round, batch_id→cert | storage | UFC-066 | ARCHITECT §3.9 | TODO |
| UFC-072 | Метрики Prometheus: peers, rounds/s, cert latency, mempool, GC backlog | ops | UFC-066 | ROADMAP Этап 4 | TODO |
| UFC-073 | Crash-recovery тесты (kill -9 между commit и persist) | security | UFC-066 | ROADMAP Этап 4 | TODO |
| UFC-074 | Light client верифицирует финальность по beacon + witness по сети | state | UFC-069 | UFC-027 | TODO |
| UFC-075 | docker-compose dev-окружение (node + metrics) | ops | UFC-072 | Ops track | TODO |

DoD Stage 4: новый узел синхронизируется snapshot'ом; pruning уменьшает диск,
archival полон; changelog `0.5.0`.

---

## Stage 5 — Dev-experience + AI agents (наследование Strangecoin)

Preconditions: Stage 1 + Stage 3 закрыты; Stage 4 параллельно.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-076 | Зафиксировать ADR-0010 (agent orientation: agent = EOA) | docs | — | ADR-0010 | DONE |
| UFC-077 | Зафиксировать ADR-0011 (MCP + ACP фасады) | docs | UFC-076 | ADR-0011 | DONE |
| UFC-078 | Зафиксировать ADR-0013 (профессиональный UI) | docs | — | ADR-0013 | DONE |
| UFC-079 | `ufc-api`: `eth_*`-совместимость + MetaMask smoke test | api | UFC-076..078 | ADR-0006 | TODO |
| UFC-080 | `ufc_*` RPC: getRound, getCertificate, getShardStateRoot (typed stub), getReceiptStatus, getChannel (stub), getRollupBatch (stub), getFinality | api | UFC-079 | Инв. 29 (honesty) | TODO |
| UFC-081 | `agent_getSession` (двухшаговый challenge), permission matrix, height-based TTL | api | UFC-079 | ADR-0010 | TODO |
| UFC-082 | `agent_signAndSubmitBatch`, `agent_estimateTaskCost`, `agent_getActivity` | api | UFC-081 | ADR-0010/0011 | TODO |
| UFC-083 | `agent_sponsorTx` (typed stub до paymaster Stage 8) | api | UFC-081 | Инв. 29 | TODO |
| UFC-084 | `agent_acpSend` (relay поверх RPC) | api | UFC-081 | ADR-0011 | TODO |
| UFC-085 | `ufc-mcp`: tools/resources (`chain://round/{r}`, `chain://shard/{s}` stub, `chain://channel/{id}` stub), stdio + HTTP+SSE | mcp | UFC-077 | ADR-0011 | TODO |
| UFC-086 | MCP: детерминизм output + подпись ответов node-identity; pagination; session auth | mcp | UFC-085 | Инв. 23 | TODO |
| UFC-087 | ACP: `ACP_NEGOTIATE/TASK/SETTLE/REVOKE`, escrow onchain (txid), lifecycle persisted | acp | UFC-084 | Инв. 25/26; ADR-0011 | TODO |
| UFC-088 | ACP Timeout sweep + replay protection per (agent, counterparty) | acp | UFC-087 | Инв. 26 | TODO |
| UFC-089 | SDK Rust: wallet, sign, submit, MCP-client, ACP-client | sdk | UFC-079..087 | ARCHITECT §9 | TODO |
| UFC-090 | SDK TS (ts-rs codegen) | sdk | UFC-089 | ARCHITECT §9 | TODO |
| UFC-091 | SDK Python | sdk | UFC-089 | ARCHITECT §9 | TODO |
| UFC-092 | `docs/agents/cookbook.md` + SDK docs | docs | UFC-089..091 | Docs track | TODO |
| UFC-093 | Devnet `--agents M --fund UFC`: funded агент-аккаунты | ops | UFC-058 | ROADMAP Этап 5 | TODO |
| UFC-094 | Faucet: отдельный процесс, HD hot wallet, квоты, captcha seam, web UI | ops | UFC-093 | ROADMAP Этап 5 | TODO |
| UFC-095 | `ufc-ui` Stage 5 expansion: UI-компоненты и экраны, расширение i18n и WCAG AA gate на все экраны (фундамент tokens/i18n/contrast — UFC-174/175) | ui | UFC-078, UFC-174, UFC-175 | Инв. 28; ADR-0013 | TODO |
| UFC-096 | egui launcher: реальные данные для wallet, node dashboard (rounds/certs/committee), agent activity, tx detail, settings (skeleton — UFC-176) | ui | UFC-095, UFC-176 | ADR-0013 | TODO |
| UFC-097 | Web-SPA explorer expansion: подключение к ufc-api, rounds/certs/batches/shard view (skeleton — UFC-177) | ui | UFC-095, UFC-177 | ADR-0013 | TODO |
| UFC-098 | Agent console (ACP inspector, escrow lifecycle, MCP playground) + faucet UI + docs site (mdBook) | ui | UFC-095..097 | ADR-0013 | TODO |
| UFC-099 | `ufc-indexer`: GraphQL + activity index (agents, ACP, batches) | api | UFC-071 | ARCHITECT §9 | TODO |

DoD Stage 5: MetaMask tx; MCP deterministic output; ACP two-agent сессия
negotiate→task→settle (replay отклонён, Timeout sweep); SDK cookbook проходит;
devnet multi-agent e2e (3 агента, ACP task chain); UI WCAG AA + i18n parity;
changelog `0.6.0`.

Примечание (P0-11..P0-14): фундамент UI заложен в Stage 0 (`UFC-174..177`:
tokens/i18n/contrast gate, egui и web-скелеты); `UFC-095..098` остаются
`TODO` (Stage 5) и сужены до реальных данных, экранов и подключения к
`ufc-api` (см. `analytics/prompt-stage0.md` §2).

---

## Stage 6 — Экономика и validator-слой

Preconditions: Stage 4 + Stage 5 закрыты.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-100 | Зафиксировать ADR-0018 (staking/slashing) | docs | UFC-052 | ADR-0018 | DONE |
| UFC-101 | Зафиксировать ADR-0019 (fee market EIP-1559-аналог + multidim) | docs | UFC-100 | ADR-0019 | DONE |
| UFC-102 | Зафиксировать ADR-0020 (UFIP on-chain signaling) | docs | UFC-003 | ADR-0020 | DONE |
| UFC-103 | Staking: депозиты/выводы, delegation с комиссией, epoch-ротация комитета | economics | UFC-100 | ADR-0018 | TODO |
| UFC-104 | Slashing enforcement: double-propose, invalid cert, downtime, fork-signing; whistleblower rewards | economics | UFC-103 | Инв. 16; ADR-0018 | TODO |
| UFC-105 | Max stake per validator 5% (анти централизация) | economics | UFC-103 | Инв. 21 | TODO |
| UFC-106 | EIP-1559-аналог: base_fee ↔ загрузка; `fee_burned + fee_to_validator = total_fees` | economics | UFC-101 | ADR-0019 | TODO |
| UFC-107 | Tail emission активация по формуле (параметр генезиса) | economics | UFC-012 | ADR-0019 | TODO |
| UFC-108 | UFIP on-chain signaling: BLS-аттестация UFIP-hash, threshold 75% за 2 эпохи, activation epoch | governance | UFC-102 | Инв. 22; ADR-0020 | TODO |
| UFC-109 | MEV: design ADR threshold encryption mempool (SCIP-gated); leaderless уже структурно | security | UFC-102 | ARCHITECT §7.4 | TODO |
| UFC-110 | Epoch-ротация e2e: новый комитет подтверждает beacon-чекпоинт без ручного вмешательства | bft | UFC-103 | ROADMAP DoD Этап 6 | TODO |
| UFC-111 | UFIP signaling e2e на devnet; slash-сценарии покрыты интеграционными тестами | security | UFC-108; UFC-104 | ROADMAP DoD Этап 6 | TODO |

DoD Stage 6: fee invariant enforced; base_fee корректируется; UFIP e2e;
changelog `0.7.0`.

---

## Stage 7 — Шардирование (Nightshade фаза A → Cerberus фаза B)

Preconditions: Stage 3 + Stage 5 + Stage 6 закрыты.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-112 | **ADR-0003 (Nightshade фаза A / Cerberus фаза B; K и размер комитета)** — до кода | docs | UFC-052 | ADR-0003 | DONE |
| UFC-113 | Зафиксировать ADR-0021 (cross-shard receipt протокол) | docs | UFC-112 | ADR-0021 | DONE |
| UFC-114 | Зафиксировать ADR-0022 (resharding) | docs | UFC-112 | ADR-0022 | DONE |
| UFC-115 | `ufc-shard`: shard committees (пересечение с beacon разрешено); per-shard DAG-mempool сабсеты — оркестрация в ufc-node поверх ufc-dag | dag | UFC-112 | ADR-0003 | TODO |
| UFC-116 | Beacon-блок содержит `state_roots[shard]` + счётчики receipts | core | UFC-115 | Инв. 6 | TODO |
| UFC-117 | Cross-shard 2-phase receipts; `receipt_id` per (src,dst) — exactly-once | core | UFC-116 | Инв. 7; ADR-0021 | TODO |
| UFC-118 | Принудительное включение pending receipts; лимит глубины receipt-цепочек | core | UFC-117 | Threat 9 | TODO |
| UFC-119 | Hidden-shard защита: beacon re-validation sampling | security | UFC-115 | Инв. 27 | TODO |
| UFC-120 | Light client: per-shard witnesses, агрегат в beacon | state | UFC-115 | ADR-0008/0017 | TODO |
| UFC-121 | Resharding: split по account-prefix через beacon-чекпоинт + UFIP + activation epoch | core | UFC-116 | ADR-0022 | TODO |
| UFC-122 | Devnet K=4 шарда, cross-shard e2e (transfer A→B→C через 2 шарда) | ops | UFC-117 | ROADMAP Этап 7 | TODO |
| UFC-123 | Метрики: receipt latency, per-shard throughput | ops | UFC-122 | ROADMAP Этап 7 | TODO |
| UFC-124 | Property test: receipt ровно один раз (дублирование/потеря receipts) | security | UFC-117 | Инв. 7 | TODO |
| UFC-125 | Throughput масштабируется ~линейно по K (benchmarks, 2 значения K) | ops | UFC-122 | ROADMAP DoD Этап 7 | TODO |
| UFC-126 | Resharding e2e на devnet (K=4 → 8) | ops | UFC-121 | ROADMAP DoD Этап 7 | TODO |
| UFC-127 | Фаза B (Cerberus confirmation certificates): UFIP draft (включение — отдельный UFIP) | governance | UFC-124 | ADR-0003 | TODO |
| UFC-128 | `docs/spec/shard_spec.md`: протокол receipts, counters, resharding | docs | UFC-117..121 | Docs track | TODO |

DoD Stage 7: cross-shard tx финализируется, exactly-once; линейный масштаб по
K; resharding e2e; changelog `0.8.0 — sharding phase A`.

---

## Stage 8 — Rollup (zkVM) + Channels

Preconditions: Stage 1 + Stage 3 (для rollup); Stage 5 (для channels).
Параллельно со Stage 7.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-129 | **ADR-0004 (zk-rollup на zkVM + DA blobs)** — до кода | docs | UFC-021; UFC-038 | ADR-0004 | DONE |
| UFC-130 | **ADR-0005 (payment/state channels + ACP escrow mode)** — до кода | docs | UFC-076; UFC-077 | ADR-0005 | DONE |
| UFC-131 | `blob` tx: DA через Narwhal-сертификаты (инвариант #18); data-fee market | core | UFC-129 | Инв. 18; ADR-0004 | TODO |
| UFC-132 | zkVM интеграция: `tools/prover/` (отдельный сервис), proof исполнения RollupBatch | vm | UFC-129 | ADR-0004 | TODO |
| UFC-133 | L1 bridge: precompile + WASM-контракт `verify_proof(frame)` | core | UFC-132 | Инв. 17; ADR-0004 | TODO |
| UFC-134 | Sequencer v1 (single): ordering-обязательство в DAG, slash за нарушение | core | UFC-131 | ADR-0004; threat 12 | TODO |
| UFC-135 | Shared sequencing v2 (через DAG-сертификаты): UFIP draft | governance | UFC-134 | ADR-0004 amendment | TODO |
| UFC-136 | Bridge: BridgeDeposit (мгновенно) / BridgeWithdraw (по proof) | core | UFC-133 | ADR-0004 | TODO |
| UFC-137 | Forced-inclusion exit hatch (анти censoring секвенсора) | core | UFC-134 | Threat 12/14 | TODO |
| UFC-138 | Differential testing zkVM vs wasmi (same result на корпусе контрактов) | security | UFC-132 | ARCHITECT §3.17 | TODO |
| UFC-139 | Rollup e2e: deposit→batch→proof→verify→withdraw; invalid proof отвергается | security | UFC-136 | Инв. 17 | TODO |
| UFC-140 | `channel-rules.rs`: seq-монотонность, challenge period T эпох, спор по max-seq | core | UFC-130 | Инв. 19/20 | TODO |
| UFC-141 | ChannelOpen/Update/Close/Dispute (cooperative + dispute) | core | UFC-140 | ADR-0005 | TODO |
| UFC-142 | State-channel режим (app-state в update) | core | UFC-141 | ADR-0005 | TODO |
| UFC-143 | ACP: `ESCROW_MODE = channel`; `agent_channelOpen/Pay/Close`; settlement по channel seq | acp | UFC-141 | ADR-0005/0011 | TODO |
| UFC-144 | Paymaster-канал: спонсирование gas агентам через канал | core | UFC-143 | ARCHITECT §3.8 | TODO |
| UFC-145 | Per-account channel limit + min deposit (анти channel-spam) | core | UFC-141 | Threat (channel spam) | TODO |
| UFC-146 | Channel-экраны в explorer/agent-console (lifecycle, dispute status) | ui | UFC-141 | ADR-0013 | TODO |
| UFC-147 | Channel e2e: 10k off-chain updates → cooperative close 1 tx; stale-state dispute отвергнут; ACP 2 агента × 1000 micropayments без on-chain tx | security | UFC-143 | ROADMAP DoD Этап 8 | TODO |

DoD Stage 8: rollup e2e; forced inclusion при отключённом секвенсоре; channel
dispute работает; changelog `0.9.0`.

---

## Stage 9 — Security, formal verification, audit

Preconditions: Stage 7 + Stage 8 закрыты.

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-148 | Зафиксировать ADR-0023 (выбор аудиторской фирмы) | docs | — | ADR-0023 | DONE |
| UFC-149 | Зафиксировать ADR-0024 (scope bug bounty) | docs | — | ADR-0024 | DONE |
| UFC-150 | TLA+ полные модели: DAG consensus (fast/slow), sharding receipts, channels disputes, rollup bridge | security | UFC-016; UFC-128; UFC-136; UFC-141 | dag_consensus.tla и др. | TODO |
| UFC-151 | K-framework / spec-семантика WASM subset | security | UFC-150 | ROADMAP Этап 9 | TODO |
| UFC-152 | Внешний аудит: consensus → sharding → rollup/channels → agents | security | UFC-148 | ADR-0023 | TODO |
| UFC-153 | Аудит-отчёт опубликован (`docs/security/AUDIT_REPORTS/`), findings закрыты | security | UFC-152 | ROADMAP Этап 9 | TODO |
| UFC-154 | Fuzzing: 0 crashes за 30 дней; continuous fuzzing в CI | security | UFC-018 | Инв. 30 | TODO |
| UFC-155 | Bug bounty (Immunefi), SLA < 48h | security | UFC-149 | ADR-0024 | TODO |
| UFC-156 | Shadow-net: replay testnet-эпох на staging; upgrade rehearsal перед каждым UFIP activation | ops | UFC-150 | ROADMAP Этап 9 | TODO |
| UFC-157 | Mainnet readiness: genesis ceremony (multi-party, reproducible) | governance | UFC-156 | Инв. 10 | TODO |
| UFC-158 | Seed-ноды, operator runbooks, validator onboarding docs | docs | UFC-156 | Ops track | TODO |
| UFC-159 | Reproducible builds SLSA L3 verified; changelog `1.0.0 — mainnet candidate` | ops | UFC-152..157 | Инв. 14 | TODO |

DoD Stage 9: TLC passes на всех моделях; audit report published; SLSA L3;
changelog `1.0.0`.

---

## Сквозные треки (Security / Governance / Docs / Ops)

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-160 | STRIDE maintenance: PR с новым вектором атаки обязан обновить THREAT_MODEL.md | security | UFC-015 | Threat model | TODO |
| UFC-161 | Квартальный fuzz-отчёт (crashes, coverage targets) | security | UFC-018 | ARCHITECT §3.17 | TODO |
| UFC-162 | UFIP процесс: шаблон + реестр (`docs/UFIP/`); очередь: фаза B, shared sequencing, threshold encryption, state expiry, Block-STM | governance | UFC-003 | ADR-0012 | TODO |
| UFC-163 | CONTRIBUTING.md (правила PR, чек-лист ARCHITECT §13) | docs | UFC-019 | ARCHITECT §13 | TODO |
| UFC-164 | Индекс ADR: `docs/ADR/README.md` (таблица 0001–0024 со статусами) | docs | UFC-001..003, UFC-021..024, UFC-038, UFC-052, UFC-064..065, UFC-076..078, UFC-100..102, UFC-112..114, UFC-129..130, UFC-148..149 | docs/ADR/ | DONE |
| UFC-165 | OpenAPI спецификация JSON-RPC (eth_*/ufc_*/agent_*) | docs | UFC-079..084 | Docs track | TODO |
| UFC-166 | Спеки протоколов: `wire_format`, `acp_messages`, `mcp_server`, `ui_professional` | docs | UFC-044..086 | docs/spec/ | TODO |
| UFC-167 | Спеки Stage 7/8: shard protocol, rollup bridge, channel protocol | docs | UFC-117..141 | Docs track | TODO |
| UFC-168 | Operator guides (запуск, мониторинг, апгрейды) | docs | UFC-158 | Ops track | TODO |
| UFC-169 | Benchmark regression gate в CI (порог из benchmarks.md) | ops | UFC-050..063 | Ops track | TODO |
| UFC-170 | gh-pages docs-site deploy (mdBook) | ops | UFC-098 | Ops track | TODO |
| UFC-171 | Мониторинг/алертинг testnet-валидаторов (stale rounds, timeouts, slashing) | ops | UFC-072 | Ops track | TODO |
| UFC-172 | Release automation: changelog-driven versioning, cosign, SLSA | ops | UFC-017 | Инв. 14 | TODO |
| UFC-173 | Периодический аудит чек-листа ARCHITECT §13: инварианты 1–30 enforce на каждом DoD | security | UFC-160 | ARCHITECT §13 | TODO |

---

## UI-фундамент (Stage 0, вынесен из Stage 5 — см. `analytics/prompt-stage0.md` §2)

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-174 | UI design system: `design/tokens.toml` → egui `tokens.rs` + web `tokens.css`, codegen, паритет/golden-тесты | ui | UFC-078 | Инв. 28; ADR-0013; ARCHITECT §3.14 | DONE (P0-11) |
| UFC-175 | UI i18n en/ru/zh из единого источника + WCAG AA CI-gate (contrast + axe; axe подключён P0-14) | ui | UFC-174 | Инв. 28; ADR-0013 | DONE (P0-12) |
| UFC-176 | UI egui launcher skeleton (навигация, темы, honest-stub экраны) | ui | UFC-174, UFC-175 | ADR-0013 | DONE (P0-13) |
| UFC-177 | UI web-SPA explorer skeleton (Vite + SolidJS + TS, honest-stub, axe) | ui | UFC-174, UFC-175 | ADR-0013 | DONE (P0-14) |

P0-12: i18n `i18n/{en,ru,zh}.toml` → `src/i18n.rs` + `web/i18n/*.json`
(паритет — `tests/i18n_parity.rs`); WCAG AA contrast gate —
`tests/wcag_contrast.rs`, значения пар зафиксированы в
`crates/ufc-ui/docs/wcag-contrast.md`; axe-core job в CI подключён на P0-14.

P0-13: `ufc-launcher` (bin в `ufc-ui`) — навигация, темы из `tokens`, локаль из
i18n, несекретный TOML-конфиг, Tab/Shift+Tab/Enter с видимым focus ring,
honest-stub экраны. Скриншоты пяти экранов получены headless через
`dream-soft-render` (`docs/ui/screenshots/`, `tests/launcher_screenshots.rs`);
клавиатура проверена симуляцией событий (`tests/launcher_ui.rs`).
Интерактивный запуск на Linux и аудит скринридером остаются за человеком —
ограничение egui a11y и fallback Tauri+Web зафиксированы в `ufc-ui/README.md`
(ADR-0013 amendment).

P0-14: `tools/explorer/` — Vite + SolidJS + TS: роуты `/`, `/round/:id`,
`/certs`, `/batches`, `/tx/:id`; стили только из сгенерированного `tokens.css`,
локали из сгенерированных JSON, типизированный `DataSource` с честным
`Err(NotImplemented { feature, issue: "UFC-177" })` (инвариант #29). Тесты
`tests/{routes,i18n,datasource,tokens}` зелёны; CI-джоб `web` прогоняет
axe-core в headless Chromium на всех роутах в двух темах — 0 критических
нарушений (инвариант #28). UFC-095..098 остаются `TODO` (Stage 5).

---

## UI-клиент (Stage 1, вынесен из Stage 5 — см. `analytics/prompt-stage1.md` §2)

| ID | Задача | Track | Зависится от | ADR/спека/инвариант | Статус |
|------|--------|-------|--------------|---------------------|--------|
| UFC-178 | UI: wallet-клиент на реальных примитивах `ufc-wallet`/`ufc-core` (создание/открытие keystore, BIP-39/44 HD, bech32 HRP ufc1/tufc1/rufc1, изоляция AgentKeystore, honest unavailable) | ui | UFC-176 | ADR-0013; инв. 15/24/29 | DONE (P1-11) |
| UFC-179 | UI: offline tx-builder (сборка, подпись, verify, экспорт/импорт канонических байтов, replay-предупреждение) | ui | UFC-178, UFC-033 | Инв. 2/11; ADR-0013 | DONE (P1-12) |
| UFC-180 | UI: embedded regtest-режим (`ufc-node` in-process, receipt/балансы, rounds/certs — honest unavailable) | ui | UFC-179, UFC-037 | ADR-0013; инв. 29 | DONE (P1-13) |
| UFC-181 | UI: web-SPA tx-inspector (канонический декодер, golden-паритет Rust ↔ TS) | ui | UFC-033, UFC-177 | Инв. 11/29; ADR-0013 | DONE (P1-14) |
| UFC-182 | UI: UX/a11y/i18n доводка клиента + скриншоты | ui | UFC-178..181 | Инв. 28/29; ADR-0013 | DONE (P1-15) |

UFC-095..098 остаются `TODO` (Stage 5): их DoD шире и зависит от Stage 3–5
(explorer по rounds/certs/batches, agent console, faucet).

Сверка P1-11 (нового UFC ID сверх UFC-178 не вводится): `ufc-ui` получил прямые
зависимости `ufc-core`, `ufc-wallet`, `zeroize` (SDK-роль по ARCHITECT §9.1,
`cargo tree` без циклов, `ufc-node` подключается на P1-13). Для сохранения
HD-мнемоники расширен публичный API `ufc-wallet`: `encrypt_agent_mnemonic` /
`decrypt_agent_mnemonic` (AES-256-GCM + PBKDF2 210k, формат keystore v1 без
изменения golden для 32-байтовых секретов, `MAX_MNEMONIC_PHRASE_LEN = 256`
до аллокации; `tests/wallet_keystore.rs`). Экран Wallet (`src/wallet.rs`,
`src/error.rs::WalletUiError`) реализует создание keystore с one-time показом
BIP-39 фразы и явным подтверждением сохранения, открытие по паролю с типизированной
ошибкой, деривацию `m/44'/1234'/0'/0/{i}`, переключатель сетей
`ufc1/tufc1/rufc1` (по умолчанию regtest) с перерисовкой адресов без рестарта;
мнемоника (`bip32::Mnemonic`, zeroize в `Drop`) и пароли (`zeroize`) затираются
после операции, файл keystore пишется только байтами `ufc-wallet`, секреты не
попадают в конфиг/логи/Debug (инв. #15). Инвариант #24 enforce через
`tests/key_isolation.rs` (grep: 0 упоминаний `OperatorKeystore` в `ufc-ui/src`);
баланс/история — `common.unavailable` + `wallet.stage-note` (инв. #29);
клавиатура Tab/Shift+Tab/Enter с видимым focus ring, все строки из i18n en/ru/zh
(full parity), стили только из `tokens`. Тесты: `tests/{wallet_client,key_isolation,
launcher_ui,i18n_parity,wcag_contrast,launcher_screenshots}` — green. Честные
переносы (инв. #29): балансы/история и подача tx → P1-13/Stage 2+ (сети и API
на Stage 1 нет); прямая зависимость `ufc-node` → P1-13.

Сверка P1-12 (нового UFC ID сверх UFC-179 не вводится): в `ufc-ui` добавлен
`src/tx_builder.rs` и 6-й пункт навигации `Screen::NewTransaction` (расширены
`Screen::ALL`, фокус Tab/Shift+Tab/Enter и `content_keys`; `chain_id` берётся из
выбранной сети, не редактируется). Формы: transfer, stake_deposit,
stake_withdraw, create (WASM hex), call (32-байтовый ключ контракта SMT +
вход/gas), blob — честно `unavailable` (`DA — Stage 8`, ADR-0004). Валидация
ДО подписи: HRP bech32 выбранной сети, нулевая сумма, min stake, code ≤ 24 КБ,
gas > 0, nonce назад/повтор → `TxBuildError` с i18n-ключом; replay по
локальному счётчику (`used_nonces`, `next_nonce_hint`) визуализирован (инв. #2).
Подпись secp256k1 на канонических байтах (`ufc-core/serialize`) через
`ufc-wallet` после разблокировки keystore паролем (`decrypt_agent_mnemonic` +
`derive_secret`, `Zeroizing<[u8; 32]>`, затирание при уходе с экрана; инв. #15),
display `txid = blake3(canonical)`, `sign → verify` roundtrip, экспорт hex/файл
канонических байтов и импорт с декодом/сверкой полей (инв. #11). i18n en/ru/zh
расширен с полным паритетом (codegen `src/i18n.rs` + `web/i18n/*.json`);
`tests/launcher_ui.rs` добавил `src/tx_builder.rs` в gate на хардкод
цветов/английских строк, `tests/key_isolation.rs` покрывает новый модуль
(инв. #24). Golden `tests/golden/tx_builder.json` (keystore, канонические байты
и `txid` на фиксированных полях, генератор за флагом
`UFC_GENERATE_TX_GOLDEN=1`) и `tests/tx_builder.rs` (5 тестов: roundtrip,
ошибки формы/replay, битый импорт, клавиатура/изоляция секретов). Честные
переносы (инв. #29): автоматический nonce из состояния цепи и подача tx в
regtest-ноду → P1-13 (UFC-180); DA-механизм blob → Stage 8 (UFC-131).

Сверка P1-13 (нового UFC ID сверх UFC-180 не вводится): `ufc-ui` получил
зависимость `ufc-node` как библиотеки (ARCHITECT §9.1, `cargo tree` без циклов
и без `ufc-api`). В `ufc-node/src/regtest.rs` — профиль `RegtestNode` поверх
`RegtestExecutor`: старт с обязательной сверкой `EXPECTED_REGTEST_GENESIS_HASH`
(`verify_startup_regtest_genesis`, инв. #10; `UFC_REGTEST_GENESIS_PATH`), явная dev-аллокация
баланса выбранного HD-аккаунта отдельным блоком (`RegtestExecutor::allocate_dev_funds`,
`DEV_FUND_AMOUNT`, `TODO(ADR-0019 amendment)`, не эмиссия сети), подача
подписанной tx, `receipt_by_hex`, `balance`, `history` по адресу, graceful
`stop`. События ноды — типизированный EventBus (`mpsc`, без Mutex-polling) +
структурированный `tracing::info!`, без парсинга stdout. `config/genesis.regtest.json`
имеет `chain_id = 3` (`rufc1`, BF-12; testnet-fixture `config/genesis.json`
остаётся `chain_id = 2` / `tufc1` для автономного `ufc-node`): при старте
кошелёк и tx-builder (дефолт P1-11 — `rufc1`) синхронизируют сеть с нодой
без переключения на Testnet, несовпадение `chain_id`/HRP → типизированная
ошибка. Экран Node
Dashboard (`ufc-ui/src/node_dashboard.rs`) показывает статус, chain_id, genesis
hash, счётчики блоков/tx, state root, receipt `{ gas_used, logs, status }`,
балансы и историю по адресу; раунды/сертификаты/комитет и потеря состояния при
остановке — честные `common.unavailable` / предупреждение из i18n en/ru/zh
(инв. #29). Клавиатура Tab/Shift+Tab/Enter с видимым focus ring,
`tests/embedded_regtest.rs` (3 теста: полный цикл wallet → build → sign →
submit → receipt → баланс, дашборд в egui-кадре, typed-ошибки генезиса/chain_id),
i18n parity, WCAG AA и `key_isolation` green. Честные переносы (инв. #29):
DAG-раунды/сертификаты/комитет — Stage 2/3, персистентность — Stage 4,
полная экономика/faucet — Stage 6.

Сверка P1-14 (нового UFC ID сверх UFC-181 не вводится): в `tools/explorer/`
добавлен роут `/tx/inspect` (offline-инспектор канонических байт): ввод hex или
загрузка файла → декод в структуру (`format_version`, `chain_id`, `tx_type`,
`nonce`, `sender_pubkey`, payload по 6 типам, `signature`) и `txid =
blake3(canonical)`; рендер только полного результата, при ошибке — типизированное
сообщение из i18n без частичных полей. `src/data/txCodec.ts` повторяет
канонический кодек `ufc-core/serialize.rs` + `tx_types.rs` + `consensus_rules.rs`
(лимиты проверяются до аллокации, `u64/u128` через `BigInt`, `finish()` на
trailing bytes); `blake3` — из audited `@noble/hashes` (без hand-written crypto,
анти-goal §11). vitest `tests/tx_codec.test.ts` переиспользует golden-векторы
`crates/ufc-core/tests/golden/{serialization,tx_types}.json` и
`crates/ufc-ui/tests/golden/tx_builder.json` (паритет структур, канонических байт
и `txid` для всех 6 tx-типов и реальной подписанной tx), `tests/tx_inspect.test.tsx`
покрывает форму/ошибки/локализацию. Проверка secp256k1 в браузере — честная
типизированная заглушка `NotImplemented { feature: 'verify in web', issue:
'UFC-181' }`, в UI `common.unavailable` (инв. #29). i18n en/ru/zh расширен с
полным паритетом (кодеген `src/i18n.rs` + `web/i18n/*.json`); `scripts/axe.mjs`
дополнен новым роутом — 0 критических нарушений в 2 темах; `npm run build` и
`npm test` (42 теста в 9 файлах) green. Честные переносы (инв. #29): верификация подписи в
web и подключение к `ufc-api` — Stage 5 (UFC-097), UFC-095..098 остаются `TODO`.

Сверка P1-15 (нового UFC ID сверх UFC-182 не вводится): `design/tokens.toml`
расширен токеном `surface-muted` (обе темы; codegen `src/tokens.rs` +
`web/tokens.css`, golden `token_names.json`), `tests/wcag_contrast.rs` дополнен
6 новыми парами с отчётом в `crates/ufc-ui/docs/wcag-contrast.md` (минимум
4.62:1); тест `contrast_report_matches_tokens` сверяет таблицу отчёта с
`tokens.toml` в CI (BF-14). Единые компоненты состояний `src/state_view.rs` и web
`components/StateView.tsx` (`loading` только у реальных операций, `error`
типизированная с retry для конфига/старта regtest, `empty`, `unavailable`);
добавлен `common.empty` в i18n en/ru/zh с полным паритетом, расширенный
`tests/i18n_parity.rs` покрывает экраны P1-11..14 и state-ключи. Клавиатура:
`Esc` возвращает на Home с затиранием секретов, `Tab/Shift+Tab/Enter` обходят
все экраны включая Settings (видимый focus ring на всех интерактивах,
исправлены visuals светлой темы через `ctx.set_theme`); проверено симуляцией
в `tests/{launcher_ui,wallet_client,tx_builder,embedded_regtest}.rs`.
Locale-aware числа/даты: `ufc-ui/src/format.rs` и `tools/explorer/src/format.ts`
(`Intl.NumberFormat`/`DateTimeFormat`), даты на Stage 1 не отображаются (честно,
`TODO(ADR-0013 amendment)` до CLDR/ICU). Скриншот-регрессия: 12 golden PNG egui
(6 экранов × 2 темы, `docs/ui/screenshots/`, точное пиксельное сравнение на
Linux; на остальных ОС — детерминизм/непустота/непрозрачность из-за системных
шрифтов), 4 golden PNG `/tx/inspect` в `docs/ui/screenshots/web/` +
`tests/golden/screenshots.json` и шаг `npm run screenshots` с `UFC_WEB_GOLDEN=1`
в CI `web`: канонические SHA-256 для `platforms.linux` на закреплённом
`ubuntu-26.04` (точное пиксельное сравнение, BF-13; `win32` — вторичный блок,
на остальных ОС без golden — структурная проверка PNG 1280×900; снимки
загружаются артефактом). axe-core: 6 роутов × 2 темы = 0 критических. `ufc-ui/README.md`
дополнен картой экранов, честной таблицей «Stage 1 / Stage 3–5» и актуальными
ограничениями egui a11y (ADR-0013 amendment, P0-13); `CHANGELOG.md` — блок
«UI-клиент (UFC-178..182)» в составе `0.2.0`. Честные переносы (инв. #29):
интерактивный скринридер-аудит egui и подключение к `ufc-api` — за человеком /
Stage 5 (UFC-079..098).

---

## Связь с другими документами

- `analytics/ARCHITECT.md` — целевая архитектура, инварианты §5, threat model §6.
- `analytics/ROADMAP.md` — стадии 0–9, зависимости, per-stage DoD.
- `docs/ADR/0001..0024` — архитектурные решения (индекс: `docs/ADR/README.md`).
- `docs/UFIP/` — процесс консенсус-изменений (после genesis freeze).

**Принцип ведения:** BACKLOG обновляется в том же коммите, который двигает
задачу; ни один item не остается без ADR/spec-ссылки; статусы не «списывают»
работу — незакрытая задача переоткрывается с новым ID и ссылкой на старый.
