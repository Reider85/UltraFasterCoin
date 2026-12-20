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
  `CallOutcome.gas_used`). Конверсия fuel↔gas и веса provisional с пометкой
  `TODO(ADR-0014 amendment)`, защищены golden `tests/golden/gas.json` и
  proptest детерминизма `gas_used`.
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
