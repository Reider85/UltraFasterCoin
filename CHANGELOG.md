# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Gas metering Stage 1 (P1-05, UFC-030): `ufc-vm-wasm/gas.rs` и
  `gas_weights.rs` — instruction counting через wasmi fuel, версионированная
  таблица весов host-функций, списание до операции, типизированный
  `VmError::OutOfGas` с полным revert кадра, реальный `gas_left`, передача
  остатка gas во вложенные вызовы (`CallRequest.gas_limit`/
  `CallOutcome.gas_used`). Конверсия fuel↔gas и веса защищены golden
  `tests/golden/gas.json` и
  proptest детерминизма `gas_used`; изначально provisional, зафиксированы
  normative в ADR-0014 Amendment 1 (см. Changed).
- Precompiles Stage 1 (P1-04, UFC-029): `ufc-vm-wasm/precompiles.rs` —
  ecrecover, sha256, keccak, blake3, bls_aggregate (агрегация и
  агрегированная верификация), modexp (EIP-198-подобный формат) по адресам
  `0x01..0x06`; вызов из WASM через `ufc.precompile_call`, golden-векторы на
  валидные/невалидные входы, provisional gas-веса с пометкой
  `TODO(ADR-0014/0015 amendment)`.
- UI-фундамент (Stage 0, P0-11): крейт `ufc-ui` с единым источником
  дизайн-токенов `design/tokens.toml` → `src/tokens.rs` (egui/Rust) +
  `web/tokens.css` (CSS custom properties, тёмная/светлая темы), codegen через
  `build.rs`, тесты паритета и golden-список имён токенов (UFC-174).
- UI-фундамент (Stage 0, P0-12): i18n en/ru/zh из одного источника
  (`i18n/*.toml` → `src/i18n.rs` + `web/i18n/*.json`), паритет ключей —
  `tests/i18n_parity.rs`; WCAG AA contrast gate — `tests/wcag_contrast.rs`,
  фактические значения пар зафиксированы в `crates/ufc-ui/docs/wcag-contrast.md`
  (UFC-175).
- UI-фундамент (Stage 0, P0-13): скелет egui-лаунчера `ufc-launcher` —
  навигация Home/Wallet/Node Dashboard/Agent Activity/Settings, темы из
  `tokens`, локали из i18n, сохранение несекретного конфига, клавиатурная
  навигация с видимым focus ring, honest-stub экраны и headless-скриншоты
  через `dream-soft-render` (UFC-176).
- UI-фундамент (Stage 0, P0-14): скелет web-SPA explorer на Vite + SolidJS +
  TS (`tools/explorer/`) — роуты `/`, `/round/:id`, `/certs`, `/batches`,
  `/tx/:id`, стили только из сгенерированного `tokens.css`, локали из
  сгенерированных JSON, типизированный `DataSource` с честным
  `NotImplemented`, vitest-тесты и axe-core гейт в CI на всех роутах в двух
  темах (UFC-177).

### Changed

- ADR-0014 Amendment 1 (BF-16): fuel-счётчик `wasmi 2.0.6` с
  `FUEL_PER_GAS = 1`, таблица весов host functions (`GAS_WEIGHTS_VERSION = 1`)
  и веса прекомпайлов объявлены normative-источником инструкционных весов
  Stage 1; снято противоречие ADR-0014 ↔ `ufc-vm-wasm/gas.rs`, обновлены
  устаревшие ссылки на `BLOCK_GAS_LIMIT_PLACEHOLDER = 0` в
  `analytics/ECONOMICS.md` / `ECONOMICS_RUS.md` на фактический
  `BLOCK_GAS_LIMIT = 30_000_000`.
- Genesis-параметры фазы 0 (BF-22, UFC-035): `epochs_per_year` и
   `min_relay_fee_base` перенесены из констант `ufc-core/economics.rs` в
   consensus-поля `Genesis` / `config/genesis*.json`; обновлены канонические
   хэши генезиса и golden `serialization.json`.
- ADR-0008 Amendment 1 (BF-23): `txid`, `genesis_hash`, `receipt_hash` и
   `account_key` в `ufc-core` переведены на единый хэш-трейт `StateHasher`
   (`Blake3Hasher`); зафиксировано, что L1-идентификаторы остаются blake3 даже
   при Poseidon-SMT amendment для rollup-пути. Consensus-байты не меняются.

## [0.2.0] — core + VM + state — 2026-12-23

### Added

- SMT state (P1-01, UFC-025): `ufc-core/state.rs` — 256-битное разреженное
  дерево с хэшером за трейтом (`Blake3Hasher` по ADR-0008), чистые
  `apply_block`/`unapply_block`/`root_after`, модель аккаунта
  `{ nonce, balance, code_hash, storage_root }` и контрактный storage как
  отдельное sparse-поддерево; детерминизм и roundtrip защищены proptest.
- Witness v2 + stateless verify (P1-02, UFC-026/027):
  `ufc-core/witness.rs` — компактный multi-proof `prove_storage`/
  `verify_storage_proof`, code preimages (`blake3(code) == code_hash`),
  `build_witness`/`verify_block_stateless`; версионированный канонический
  формат с golden-векторами и light-client-тестом на регтест-блоке.
- WASM VM (P1-03, UFC-028): крейт `ufc-vm-wasm` (зависит только от `ufc-core`
  и audited crypto), `wasmi`-рантайм с зафиксированной политикой
  детерминизма, трейты `Host`/`Executor` в `ufc-core/vm_traits.rs`, 12 host
  functions Stage 1, read-only `staticcall`, storage-контекст
  `delegatecall`, откат эффектов при revert, fixture-контракты `.wat`.
- Precompiles (P1-04, UFC-029): `ufc-vm-wasm/precompiles.rs` — ecrecover,
  sha256, keccak, blake3, bls_aggregate (агрегация и верификация),
  modexp по адресам `0x01..0x06`; вызов из WASM через `ufc.precompile_call`,
  golden-векторы на валидные/невалидные входы, provisional gas-веса с
  пометкой `TODO(ADR-0014/0015 amendment)`.
- Gas metering (P1-05, UFC-030): `ufc-vm-wasm/gas.rs` и `gas_weights.rs` —
  instruction counting через wasmi fuel, версионированная таблица весов
  host-функций, списание до операции, типизированный `VmError::OutOfGas` с
  полным revert кадра, реальный `gas_left`, передача остатка gas во
  вложенные вызовы; golden `gas.json` и proptest детерминизма `gas_used`.
- VM limits + reentrancy guard (P1-06, UFC-031): `ufc-vm-wasm/limits.rs` —
  код 24 КБ, storage 1 МиБ на контракт, глубина вызовов 1024, EIP-150-стиль
  gas-limited reentrancy, checked-арифметика и типизированные ошибки
  `CodeTooLarge`/`StorageLimitExceeded`/`DepthLimitExceeded`.
- JSON ABI (P1-07, UFC-032): `ufc-core/abi_codec.rs` — каноническая упаковка
  аргументов вызова; `ufc-vm-wasm/json_abi.rs` — serde-схема ABI,
  селекторы, события, сверка с кодеком; частичная генерация `.wit`
  (`ufc-vm-wasm/wit.rs`, `TODO(ADR-0007 amendment)`). Golden-векторы
  `abi.json`/`abi.wit` и roundtrip через fixture-контракт.
- Tx-типы + Receipts (P1-08, UFC-033/034): `ufc-core/tx_types.rs` —
  `transfer`/`create`/`call`/`blob`/`stake_deposit`/`stake_withdraw` с
  каноническими байтами и валидацией; `Receipt { gas_used, logs, status }`
  с `receipt_hash` и гарантией иммутабельности; `RegtestExecutor` в
  `ufc-node/src/executor.rs` (последовательное исполнение, in-memory
  `txid → receipt`, реестр кодов и стейка). DA-механизм blob и экономика
  стейкинга — Stage 8/6 (честные переносы).
- Economics + Governance контуры (P1-09, UFC-035/036):
  `ufc-core/economics.rs` — `BLOCK_GAS_LIMIT`, `MIN_RELAY_FEE`,
  `check_block_gas`, `block_reward_at_epoch` из параметров генезиса;
  `ufc-core/governance.rs` — `consensus_version`, `Ufip`, activation epoch,
  typed-stub `on_chain_signaling` (`UFC-108`).
- Differential testing и fuzz (P1-10, UFC-037): `tests/differential.rs`
  (`wasmtime` только в dev-зависимостях) сверяет status, storage-эффекты и
  логи на корпусе fixture-контрактов P1-03..P1-07; новые cargo-fuzz-таргеты
  `vm_host_functions`, `gas_metering`, `abi_codec` при сохранении
  `serialize_roundtrip`/`framing_decode`.
- Single-node regtest e2e (P1-10, UFC-037):
  `ufc-node/tests/stage1_regtest.rs` — genesis → funded account → transfer →
  create → call → receipt → state root → `verify_block_stateless` →
  `unapply` → `apply` roundtrip, полностью in-process.

### UI-клиент (UFC-178..182)

- Wallet-клиент (P1-11, UFC-178): экраны `ufc-ui` на реальных примитивах
  `ufc-wallet`/`ufc-core` — создание/открытие keystore (BIP-39, PBKDF2 210k,
  AES-256-GCM), HD-деривация `m/44'/1234'/0'/0/{i}`, bech32 `ufc1/tufc1/rufc1`
  с переключением без рестарта, `AgentKeystore`-изоляция (инв. #24),
  zeroize секретов, честный `unavailable` для балансов/истории (инв. #29).
- Offline tx-builder (P1-12, UFC-179): сборка 5 tx-типов (blob — `DA — Stage 8`),
  валидация формы до подписи, replay-предупреждение по nonce, secp256k1 на
  канонических байтах, `sign → verify`, экспорт/импорт hex/файла, golden `txid`.
- Embedded regtest (P1-13, UFC-180): `ufc-node` как библиотека in-process,
  сверка `EXPECTED_GENESIS_HASH`, dev-аллокация, подача tx, receipt/балансы/
  история из реального state, EventBus + `tracing`, rounds/certs/committee —
  `unavailable` (Stage 2/3).
- Web-SPA tx-inspector (P1-14, UFC-181): роут `/tx/inspect`, TS-кодек с
  golden-паритетом Rust ↔ TS, `txid = blake3(canonical)`, верификация подписи
  в браузере — типизированная `NotImplemented` (Stage 5).
- UX/a11y/i18n-доводка и скриншоты (P1-15, UFC-182): `Esc` + видимый focus ring
  на всех интерактивах, единые состояния `loading/error/empty/unavailable`
  (новый токен `surface-muted`, расширенный WCAG AA gate), locale-aware числа
  и даты (`ufc-ui/format.rs` + `Intl`), i18n parity en/ru/zh, 12 golden-скриншотов
  egui (6 экранов × 2 темы) и скриншот-гейт `/tx/inspect` в CI `web`,
  axe-core 12 аудитов — 0 критических.

## [0.1.0] — foundation — 2026-12-13

### Added

- Workspace `ufc-core`, `ufc-net`, `ufc-storage`, `ufc-wallet`, `ufc-node`,
  `ufc-api` с правилами зависимостей ARCHITECT §9.1; CI на 3 платформах,
  `tracing`, типизированные ошибки, EventBus-skeleton (UFC-004/005/014).
- Каноническая бинарная кодировка tx/genesis в `ufc-core/serialize`, `txid`
  (blake3), golden-векторы и протексты roundtrip/каноничности (UFC-006/007).
- `ufc-wallet`: secp256k1 ECDSA подпись канонических байт, keystore
  AES-256-GCM + PBKDF2 ≥210k с compile-time split `OperatorKeystore`/
  `AgentKeystore`, HD BIP-39/44 `m/44'/1234'/...`, bech32
  `ufc1/tufc1/rufc1` (UFC-008..010).
- Replay protection: `chain_id` 1/2/3 и строго монотонный nonce (UFC-011);
  детерминированный `config/genesis.json` + `EXPECTED_GENESIS_HASH`,
  pre-mint cap и tail emission 0.6%/год (UFC-012).
- Лимиты `MAX_TX_SIZE/MAX_MESSAGE_SIZE/MAX_BATCH_TXS`, length-prefixed
  framing с проверкой до аллокации, fuzz-таргеты `serialize_roundtrip`
  и `framing_decode` (UFC-013/018).
- `docs/security/THREAT_MODEL.md` (STRIDE, векторы 1–28) и
  `docs/spec/dag_consensus.tla` skeleton — черновики, ожидают ревью
  человеком (UFC-015/016, статус `IN PROGRESS`).
- Reproducible builds: cosign + SLSA provenance в release CI (UFC-017);
  `analytics/BACKLOG.md` и README с позиционированием проекта (UFC-019/020).
- Интеграционный тест `crates/ufc-node/tests/stage0_integration.rs`:
  keystore → HD → канонические байты tx → sign/verify → replay →
  framing → genesis hash (P0-10).

> **Не реализовано на момент 0.1.0:** UI-фундамент (P0-11..P0-14 /
> UFC-174..177) — `tokens.toml` + codegen, i18n en/ru/zh и WCAG AA CI-gate,
> скелеты egui launcher и web-SPA explorer. Промпты P0-11..P0-14 не были
> исполнены на момент релиза и исполнены в разделе [Unreleased]; UFC-095..098
> остаются в Stage 5.
