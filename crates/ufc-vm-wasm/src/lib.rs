//! `ufc-vm-wasm` — детерминированный WASM-рантайм UltraFasterCoin (ADR-0007).
//!
//! Крейт зависит от `ufc-core` (и audited crypto-крейтов) и не знает о `state`:
//! доступ к storage/логам/контексту блока идёт через [`ufc_core::vm_traits::Host`],
//! точка входа в VM — [`ufc_core::vm_traits::Executor`]. Это соблюдает
//! ARCHITECT §9.1 и разрывает цикл `node → wasmi → state`.
//!
//! # Политика детерминизма (п.2 P1-03)
//!
//! - `Config::floats(false)`: floating-point инструкции **запрещены** —
//!   любой модуль с f32/f64-опкодами отклоняется на валидации. Это устраняет
//!   неопределённость NaN/округлений и делает результат независимым от железа
//!   (аксиома 1 ARCHITECT §1, инвариант 1).
//! - SIMD, relaxed-SIMD и memory64 **исключены из сборки `wasmi`**: корневой
//!   `Cargo.toml` фиксирует `wasmi` с `default-features = false` и набором
//!   features без `simd` и `memory64` (последний входил в `default`). Модули с
//!   v128/relaxed-SIMD или `memory i64` отвергаются валидатором с
//!   `VmError::InvalidBytecode`; негативные фикстуры
//!   `tests/fixtures/{simd,relaxed_simd,memory64}_rejected.wat` защищают
//!   политику от случайного включения features при сборке.
//! - Дополнительно `Config` отключает `multi_memory`, `tail_call` и
//!   `reference_types` — расширения, чья семантика может расходиться между
//!   движками (задел на differential wasmi vs wasmtime).
//!   Оставшиеся включённые расширения (mutable-global, multi-value,
//!   sign-extension, bulk-memory, extended-const) детерминированы в wasmi
//!   и совпадают в differential-корпусе.
//! - `allow_start_fn(false)`: стартовые функции не исполняются — побочные
//!   эффекты возможны только через явный вызов entry-функции.
//! - `consume_fuel(true)` (P1-05/UFC-030): инструкции считаются fuel-счётчиком
//!   wasmi, веса host-функций списываются до операции (`gas.rs`); `gas_left`
//!   возвращает реальный остаток, `gas_used` детерминирован.
//! - Ни wall-clock, ни RNG, ни I/O в host-функциях; все крипто-операции —
//!   через audited crates (`secp256k1`, `blst`, `sha2`, `blake3`, `tiny-keccak`),
//!   модульная арифметика modexp — через `num-bigint` (без hand-written big-int).
//! - Лимиты проверяются до аллокации; ошибки — типизированные, без паник.
//! - `limits.rs` (P1-06/UFC-031): код 24 КБ, storage 1 МиБ на контракт,
//!   глубина вызовов 1024; reentrancy — EIP-150-стиль (gas-limited): повторный
//!   вход разрешён, но вложенный кадр получает 63/64 остатка gas, а глубина
//!   ограничена жёстко. Все расчёты — checked arithmetic.
//!
//! Precompiles (`precompiles.rs`, P1-04/UFC-029) доступны из контрактов через
//! host-функцию `ufc.precompile_call`; их веса списываются вместе с весами
//! host-функций (P1-05/UFC-030). Все числа — provisional константы с пометкой
//! `TODO(ADR-0014 amendment)` и защищены golden-вектором.
//!
//! JSON ABI (`json_abi.rs`, P1-07/UFC-032): serde-схема интерфейса и частичная
//! генерация WIT (`wit.rs`); каноническая упаковка аргументов живёт в
//! `ufc_core::abi_codec`, `serde_json` не попадает в consensus-путь.
//!
//! TODO(ADR-0007 amendment): схема вывода селектора, представление 256-битных
//! чисел/адресов и WIT-lowering зафиксированы provisional-константами.
//!
//! TODO(ADR-0007 amendment): режим reentrancy (EIP-150-стиль) и учёт storage
//! по байтам кадра зафиксированы константами `limits.rs` и требуют ревью.
//! TODO(ADR-0014 amendment): веса и конверсия fuel↔gas
//! provisional, требуют ревью и калибровки (benchmarks, UFC-169).

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod abi;
pub mod error;
pub mod executor;
pub mod gas;
pub mod gas_weights;
pub mod host;
pub mod json_abi;
pub mod limits;
pub mod precompiles;
pub mod wit;

pub use error::{into_vm_error, wasm_error};
pub use executor::WasmExecutor;
