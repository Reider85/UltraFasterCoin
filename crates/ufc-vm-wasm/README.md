# ufc-vm-wasm

Детерминированный WASM-рантайм UltraFasterCoin (ADR-0007): `wasmi` + host
functions + precompiles + инверсия зависимостей через `ufc_core::vm_traits`.
Зависит только от `ufc-core` и audited crypto-крейтов (`secp256k1`, `blst`,
`sha2`, `blake3`, `tiny-keccak`), модульная арифметика modexp — `num-bigint`
(без hand-written big-int) — ARCHITECT §9.1. `wasmtime` — только test-only
в P1-10.

## Состав

- `HostCtx`/`abi.rs` — проверка границ linear memory до аллокации и
  буферизация эффектов кадра (write/log коммитятся только при успехе).
- `host.rs` — 13 host functions модуля `ufc`: `secp256k1_verify`, `bls_verify`,
  `blake3`, `keccak`, `storage_read`, `storage_write`, `call`, `delegatecall`,
  `staticcall`, `block_context`, `gas_left`, `emit_log`, `precompile_call`.
- `precompiles.rs` — 6 прекомпайлов ADR-0015 (`0x01..0x06`): `ecrecover`,
  `sha256`, `keccak`, `blake3`, `bls_aggregate`, `modexp`; типизированные
  `PrecompileError`, provisional gas-веса.
- `executor.rs` — `WasmExecutor: Executor`: загрузка/валидация байткода,
  инстанциация, вызов `invoke`, откат эффектов при revert.
- `gas.rs` / `gas_weights.rs` (P1-05) — конверсия fuel↔gas, списание весов до
  операции, типизированный `OutOfGas`, версионированная таблица весов.
- `limits.rs` (P1-06) — код 24 КБ, storage 1 МиБ на контракт, глубина 1024,
  EIP-150-стиль reentrancy (gas-limited), checked arithmetic.
- `json_abi.rs` / `wit.rs` (P1-07/UFC-032) — схема JSON ABI и частичная
  генерация WIT из ABI; каноническая упаковка аргументов — в
  `ufc_core::abi_codec`, `serde_json` не попадает в consensus-путь.

### Precompiles (P1-04)

Контракт вызывает `ufc.precompile_call(id, in_ptr, in_len, out_ptr, out_cap) ->
i32` (возвращает число записанных байт; ошибки — контролируемые trap’ы с
типизированным `VmError`). TODO(ADR-0007 amendment): layout host-ABI.

| id | Прекомпайл | Вход | Выход |
|----|------------|------|-------|
| 0x01 | ecrecover | 128 B: `hash[32] || v[32 BE] || r[32] || s[32]`, v=0/1 или 27/28, low-s | 20 B адрес = keccak(uncompressed pubkey)[12..] |
| 0x02 | sha256 | байты | 32 B |
| 0x03 | keccak256 | байты | 32 B |
| 0x04 | blake3 | байты | 32 B |
| 0x05 | bls_aggregate | байт режима `0x00`: `u64 count LE + sigs(count×96) + pks(count×48)`; `0x01`: `u32 msg_len LE + msg + agg_sig(96) + agg_pk(48)` | `agg_sig(96) || agg_pk(48)` либо 1 B статуса |
| 0x06 | modexp | EIP-198: `len_base[32 BE] || len_exp[32 BE] || len_mod[32 BE] || base || exp || mod` | результат, left-pad до `len_mod` |

TODO(ADR-0015 amendment): форматы входа/выхода, лимиты
(`MAX_BLS_AGGREGATE_ITEMS=256`, `MAX_MODEXP_LEN=1024`) и подрежимы BLS не
зафиксированы в ADR — требуют ревью. Gas-веса `[3000, 60, 30, 30, 1500, 1000]`
зафиксированы в ADR-0014 Amendment 1; списание реализовано в P1-05 (UFC-030)
через `gas.rs`.

## Детерминизм

- `floats(false)`: float-опкоды отклоняются валидатором (решение P1-03).
- SIMD/relaxed-SIMD/memory64 исключены из сборки `wasmi`: в корневом
  `Cargo.toml` закреплён набор features без `simd` и `memory64` (последний
  входил в `default`). Модули с v128/relaxed-SIMD/`memory i64` отвергаются
  валидатором (`VmError::InvalidBytecode`) — негативные фикстуры
  `simd_rejected.wat`, `relaxed_simd_rejected.wat`, `memory64_rejected.wat`.
- `multi_memory`, `tail_call`, `reference_types` отключены явно в `Config`;
  `allow_start_fn(false)`. Оставшиеся расширения (mutable-global, multi-value,
  sign-extension, bulk-memory, extended-const) детерминированы и покрыты
  differential-корпусом.
- `consume_fuel(true)` (P1-05/UFC-030): инструкции считаются fuel-счётчиком
  `wasmi 2.0.6` (ADR-0014 Amendment 1, `FUEL_PER_GAS = 1`); веса host-функций
  списываются до операции; `gas_left` возвращает реальный остаток; `gas_used` —
  детерминированная функция от `(code, input, state)`. Источник лимита —
  `ExecutionParams.gas_limit`, предел блока — `BLOCK_GAS_LIMIT = 30_000_000`
  (`ufc-core/economics.rs`, P1-09). OutOfGas → полный revert кадра; при любом другом
  провале кадра `Executor::execute_with_failure` отдаёт фактический расход
   через `VmFailure.gas_used` (BF-11), а `execute` сохраняет прежний
   `Result<ExecutionOutcome, VmError>`. У границы `MAX_CALL_DEPTH`: явный вход
   в кадр 1024 даёт `DepthLimitExceeded`, а исчерпание gas в кадре 1023 на
   упреждающем списании веса `call` — `OutOfGas` с полным откатом (BF-17).
- Ни wall-clock, ни RNG, ни I/O в консенсусном пути.

## Честный статус (инвариант #29)

| Возможность | Статус |
|-------------|--------|
| Загрузка/валидация/instantiate/invoke | P1-03, реализовано |
| 12 host functions Stage 1 | P1-03, реализовано и покрыто fixture-контрактами |
| `staticcall` read-only, `delegatecall` storage caller-а | P1-03, реализовано |
| Revert с откатом storage/логов | P1-03, реализовано |
| Precompiles (ecrecover, sha256, keccak, blake3, bls_aggregate, modexp) | P1-04 (UFC-029), реализовано; доступны через `precompile_call` |
| Gas metering / host weights / OutOfGas revert | P1-05 (UFC-030), реализовано; веса normative (ADR-0014 Amendment 1) |
| Лимиты 24KB/1MB/1024, reentrancy guard | P1-06 (UFC-031), реализовано: `CodeTooLarge` / `StorageLimitExceeded` / `DepthLimitExceeded`, EIP-150-стиль (gas-limited) |
| JSON ABI / WIT | P1-07 (UFC-032), реализовано: `src/json_abi.rs`, `src/wit.rs`, канонический кодек `ufc_core::abi_codec`; golden `tests/golden/abi.json`, `tests/golden/abi.wit` (WIT — частичная генерация) |

## Параметры с пометкой `TODO(ADR-xxxx amendment)` (правило 10)

- `MAX_HOST_BUFFER` = 1 MiB (ADR-0007 storage limit) — TODO(ADR-0007 amendment).
- `MAX_STORAGE_PER_CONTRACT` = 1 MiB, `MAX_CALL_DEPTH` = 1024,
  `EIP150_GAS_DIVISOR` = 64, режим reentrancy EIP-150-стиль (gas-limited,
  повторный вход разрешён) — TODO(ADR-0007 amendment); golden
  `tests/golden/vm_limits.json`. Учёт storage — по байтам кадра; полный
  per-contract учёт появится со Stage 4 (RocksDB).
- `BLOCK_GAS_LIMIT` = 30_000_000 в `ufc-core/economics.rs` — TODO(ADR-0019
  amendment), provisional; инвариант #12 в контуре, `block_context` отдаёт
  реальный предел; P1-05 метрит от `ExecutionParams.gas_limit`.
- `FUEL_PER_GAS` = 1 и веса host-функций (`gas_weights.rs`, версия 1) —
  normative (ADR-0014 Amendment 1), защищены golden `tests/golden/gas.json`;
  калибровка весов (benchmarks, UFC-169) остаётся открытой работой.
- `ROUND_PLACEHOLDER` = 0 — TODO(ADR-0001), round — концепция DAG Stage 2+.
- `BLS_DST` = `"UFC_BLS_VERIFY_V1_TODO_ADR0006"` — TODO(ADR-0006 amendment),
  DST в ADR-0006 не зафиксирован; до ревью не использовать в консенсусе.
- Host-ABI layout `block_context` (u16+u64+u64+[u8;32] = 50 байт) и вход
  `(ptr, len)` entry-функции — TODO(ADR-0007 amendment).
- `precompile_call` (id, ptr, len, out_ptr, out_cap) и форматы прекомпайлов —
  TODO(ADR-0007/0015 amendment).
- `MAX_BLS_AGGREGATE_ITEMS = 256`, `MAX_MODEXP_LEN = 1024` —
  TODO(ADR-0015 amendment); `PRECOMPILE_GAS_WEIGHTS` — normative
  (ADR-0014 Amendment 1).

## Тесты

`cargo test -p ufc-vm-wasm` — интеграционные тесты на закоммиченных
`tests/fixtures/*.wat`: storage roundtrip, emit_log, call/delegatecall/staticcall
(включая нарушение read-only), revert, crypto, block_context, gas_left,
типизированные ошибки байткода/экспортов/лимитов, отказ float-, SIMD-,
relaxed-SIMD- и memory64-кода (`tests/fixtures/*_rejected.wat`); golden
`tests/golden/precompiles.json` (все 6 прекомпайлов, валидные и невалидные
входы) и fixture `precompile_call.wat` (вызов всех 6 из WASM-контракта).
`tests/gas_metering.rs` (P1-05): golden `tests/golden/gas.json` с фиксированными
`gas_used`, proptest детерминизма, OutOfGas в инструкции/host-функции/вложенном
вызове, рекурсивные вызовы, передача gas в callee, OutOfGas на границе depth
(BF-17); `gas_left_value.wat`, `write_then_hash.wat`, `write_then_call.wat`.
`tests/vm_limits.rs` (P1-06): golden `tests/golden/vm_limits.json`,
типизированные лимиты (код/storage/глубина), EIP-150-ограничение рекурсии,
OutOfGas на границе глубины (BF-17), WASM-trap при арифметическом overflow
и делении на ноль, checked-арифметика
без паник; фикстуры `code_too_large.wat`, `storage_limit.wat`,
`reentrant_call.wat`, `arith_overflow.wat`, `arith_div_zero.wat`.
`tests/json_abi.rs` (P1-07): golden `tests/golden/abi.json` (ABI JSON →
канонические байты вызова → fixture `abi_echo.wat` → декод результата),
golden `tests/golden/abi.wit` и пример `examples/gen_wit.rs` (частичная
генерация WIT), типизированные отказы.
