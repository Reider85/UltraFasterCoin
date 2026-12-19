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
//! - SIMD, relaxed-SIMD и memory64 **не включены в сборке wasmi** (feature
//!   flags), поэтому такие модули отвергаются валидатором; дополнительно
//!   отключены `multi_memory`, `tail_call` и `reference_types` — расширения,
//!   чья семантика может расходиться между движками (задел на differential
//!   wasmi vs wasmtime).
//! - `allow_start_fn(false)`: стартовые функции не исполняются — побочные
//!   эффекты возможны только через явный вызов entry-функции.
//! - `consume_fuel(false)`: metering включается в P1-05 (UFC-030). До этого
//!   `gas_left` — честная typed-заглушка, а `gas_used` всегда 0.
//! - Ни wall-clock, ни RNG, ни I/O в host-функциях; все крипто-операции —
//!   через audited crates (`secp256k1`, `blst`, `sha2`, `blake3`, `tiny-keccak`),
//!   модульная арифметика modexp — через `num-bigint` (без hand-written big-int).
//! - Лимиты проверяются до аллокации; ошибки — типизированные, без паник.
//!
//! Precompiles (`precompiles.rs`, P1-04/UFC-029) доступны из контрактов через
//! host-функцию `ufc.precompile_call`. Gas-веса зафиксированы как provisional
//! константы (TODO(ADR-0014 amendment)); списание gas — P1-05.
//!
//! Не реализовано (честные заглушки / следующие промпты): gas metering
//! (P1-05, UFC-030), лимиты и reentrancy guard (P1-06, UFC-031), JSON ABI
//! (P1-07, UFC-032).
//!
//! TODO(ADR-0007 amendment): режим reentrancy и веса host-функций не заданы в
//! ADR — зафиксированы как константы с пометкой в `README.md` для ревью.

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod abi;
pub mod error;
pub mod executor;
pub mod host;
pub mod precompiles;

pub use error::{into_vm_error, wasm_error};
pub use executor::WasmExecutor;
