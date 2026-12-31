//! Gas metering поверх wasmi fuel (ADR-0014 Amendment 1, P1-05/UFC-030).
//!
//! Инструкции считаются встроенным fuel-счётчиком `wasmi 2.0.6`; веса
//! host-функций списываются этим модулем ДО выполнения операции. Конверсия
//! fuel ↔ gas зафиксирована в ADR-0014 Amendment 1: 1 fuel = 1 gas
//! (`FUEL_PER_GAS`). Изменение конверсии, весов или версии wasmi —
//! consensus-изменение (UFIP + activation epoch).
//!
//! wasmi 2.0.6 не предоставляет `Caller::consume_fuel`: списание идёт через
//! `get_fuel`/`set_fuel` с проверкой `checked_sub`; при нехватке топлива
//! выставляется типизированная ошибка [`VmError::OutOfGas`] и возвращается
//! контролируемая ловушка — эффекты кадра не коммитятся.

use ufc_core::vm_traits::VmError;
use wasmi::Caller;

use crate::abi::{trap, HostCtx};
use crate::error::wasm_error;

/// Normative конверсия fuel ↔ gas (ADR-0014 Amendment 1): 1 fuel = 1 gas.
/// Изменение константы меняет `gas_used` и является consensus-изменением.
pub const FUEL_PER_GAS: u64 = 1;

/// Перевод gas в fuel; `None` при переполнении (трактуется как OutOfGas).
pub fn gas_to_fuel(gas: u64) -> Option<u64> {
    gas.checked_mul(FUEL_PER_GAS)
}

/// Перевод fuel в gas (деление на normative `FUEL_PER_GAS = 1`).
pub fn fuel_to_gas(fuel: u64) -> u64 {
    fuel / FUEL_PER_GAS
}

/// Списать `gas` ДО выполнения host-операции.
///
/// При нехватке топлива обнуляет fuel кадра, сохраняет `VmError::OutOfGas` в
/// контексте и возвращает ловушку: вызывающий кадр не закоммитит эффекты.
pub(crate) fn charge(caller: &mut Caller<'_, HostCtx<'_>>, gas: u64) -> Result<(), wasmi::Error> {
    let Some(fuel) = gas_to_fuel(gas) else {
        return trap_out_of_gas(caller);
    };
    let remaining = caller.get_fuel().map_err(wasm_error)?;
    if fuel > remaining {
        let limit = caller.data().gas_limit;
        let used = limit.saturating_sub(fuel_to_gas(remaining));
        caller.set_fuel(0).map_err(wasm_error)?;
        return trap(
            caller,
            VmError::OutOfGas {
                limit,
                used: used.min(limit),
            },
        );
    }
    caller.set_fuel(remaining - fuel).map_err(wasm_error)
}

/// Зарезервировать `gas` авансом ДО выполнения вложенного вызова (BF-19).
///
/// Семантический эквивалент [`charge`]: лимит вложенного кадра (EIP-150) списывается
/// из вызывающего кадра сразу после расчёта, а неиспользованный остаток
/// возвращается через [`refund`]. При [`FUEL_PER_GAS`] = 1 суммарный расход
/// совпадает со списанием `outcome.gas_used` после возврата, поэтому
/// consensus-байты и golden-векторы не меняются; смена конверсии требует
/// UFIP + activation epoch (ADR-0014 Amendment 1).
pub(crate) fn reserve(caller: &mut Caller<'_, HostCtx<'_>>, gas: u64) -> Result<(), wasmi::Error> {
    charge(caller, gas)
}

/// Вернуть неиспользованную часть зарезервированного nested-call gas (BF-19).
///
/// Возврат ограничен как зарезервированной суммой (`reserved_gas`), так и
/// начальным топливом кадра (`gas_to_fuel(caller.data().gas_limit)`), поэтому
/// не может раздуть fuel сверх лимита кадра. При переполнении конверсии
/// возврат не производится.
pub(crate) fn refund(
    caller: &mut Caller<'_, HostCtx<'_>>,
    unused_gas: u64,
    reserved_gas: u64,
) -> Result<(), wasmi::Error> {
    let (Some(unused_fuel), Some(reserved_fuel)) =
        (gas_to_fuel(unused_gas), gas_to_fuel(reserved_gas))
    else {
        return Ok(());
    };
    let remaining = caller.get_fuel().map_err(wasm_error)?;
    let initial = gas_to_fuel(caller.data().gas_limit).unwrap_or(u64::MAX);
    let cap = remaining.saturating_add(reserved_fuel).min(initial);
    let restored = remaining.saturating_add(unused_fuel).min(cap);
    caller.set_fuel(restored).map_err(wasm_error)
}

/// Принудительный OutOfGas кадра (используется при OutOfGas во вложенном
/// вызове: вызывающий кадр тоже обязан откатить эффекты).
pub(crate) fn trap_out_of_gas<T>(caller: &mut Caller<'_, HostCtx<'_>>) -> Result<T, wasmi::Error> {
    let limit = caller.data().gas_limit;
    caller.set_fuel(0).map_err(wasm_error)?;
    trap(caller, VmError::OutOfGas { limit, used: limit })
}

/// Остаток gas кадра (для `gas_left` и для передачи во вложенный вызов).
pub(crate) fn remaining_gas(caller: &Caller<'_, HostCtx<'_>>) -> Result<u64, wasmi::Error> {
    caller.get_fuel().map(fuel_to_gas).map_err(wasm_error)
}

/// Остаток gas в host-ABI (`i32`); значения больше `i32::MAX` ограничиваются.
///
/// TODO(ADR-0007 amendment): host-ABI `gas_left` — `i32`; для consensus-лимитов
/// ≥ 2^32 потребуется расширение host-ABI (UFIP).
pub(crate) fn remaining_gas_i32(caller: &Caller<'_, HostCtx<'_>>) -> Result<i32, wasmi::Error> {
    Ok(i32::try_from(remaining_gas(caller)?).unwrap_or(i32::MAX))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use ufc_core::vm_traits::{
        BlockContext, CallOutcome, CallRequest, Host, HostError, Log, ROUND_PLACEHOLDER,
    };
    use wasmi::{Config, Engine, Linker, Module, Store};

    use crate::abi::HostCtx;

    use super::*;

    struct StubHost {
        block: BlockContext,
    }

    impl Host for StubHost {
        fn contract_address(&self) -> [u8; 32] {
            [0; 32]
        }
        fn block_context(&self) -> &BlockContext {
            &self.block
        }
        fn storage_read(&self, _: &[u8; 32]) -> Option<Vec<u8>> {
            None
        }
        fn storage_write(&mut self, _: [u8; 32], _: &[u8]) -> Result<(), HostError> {
            Ok(())
        }
        fn emit_log(&mut self, _: Log) -> Result<(), HostError> {
            Ok(())
        }
        fn code_at(&self, _: &[u8; 32]) -> Option<Vec<u8>> {
            None
        }
        fn call(&mut self, _: CallRequest) -> Result<CallOutcome, HostError> {
            Err(HostError::Other("stub".to_string()))
        }
    }

    /// Прогоняет host-функцию `probe`, вызывающую `reserve` и `refund`,
    /// и возвращает наблюдённый fuel, финальный fuel и типизированную ошибку.
    fn run_probe(
        gas_limit: u64,
        reserve_gas: u64,
        refund_gas: u64,
    ) -> (u64, u64, u64, Option<VmError>) {
        let mut host = StubHost {
            block: BlockContext {
                chain_id: 3,
                round: ROUND_PLACEHOLDER,
                block_gas_limit: 30_000_000,
                sender: [0xaa; 32],
            },
        };
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let observed = Arc::new(Mutex::new((0u64, 0u64)));
        let observed_in_func = Arc::clone(&observed);
        let mut linker = Linker::<HostCtx<'_>>::new(&engine);
        linker
            .func_wrap(
                "test",
                "probe",
                move |mut caller: Caller<'_, HostCtx<'_>>, reserve_gas: u64, refund_gas: u64| {
                    reserve(&mut caller, reserve_gas)?;
                    let after_reserve = caller.get_fuel().unwrap_or(0);
                    refund(&mut caller, refund_gas, reserve_gas)?;
                    let after_refund = caller.get_fuel().unwrap_or(0);
                    *observed_in_func.lock().unwrap_or_else(|e| e.into_inner()) =
                        (after_reserve, after_refund);
                    Ok(())
                },
            )
            .unwrap();
        let wat = format!(
            "(module (import \"test\" \"probe\" (func $probe (param i64 i64))) \
             (func (export \"run\") (call $probe (i64.const {reserve_gas}) (i64.const {refund_gas}))))"
        );
        let module = Module::new(&engine, wat).unwrap();
        let mut store = Store::new(&engine, HostCtx::new(&mut host, false, gas_limit, 0));
        store.set_fuel(gas_limit).unwrap();
        let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
        let run = instance.get_typed_func::<(), ()>(&store, "run").unwrap();
        let call = run.call(&mut store, ());
        let final_fuel = store.get_fuel().unwrap_or(0);
        let ctx = store.into_data();
        assert!(call.is_ok(), "probe trap: {call:?}");
        let (after_reserve, after_refund) = *observed.lock().unwrap_or_else(|e| e.into_inner());
        (after_reserve, after_refund, final_fuel, ctx.error)
    }

    #[test]
    fn reserve_charges_upfront_and_refund_returns_unused_gas() {
        let (after_reserve, after_refund, final_fuel, error) = run_probe(1_000, 900, 300);
        // Несколько fuel расходуется самими инструкциями WASM до вызова probe.
        assert!(after_reserve < 100);
        assert_eq!(after_refund - after_reserve, 300);
        assert_eq!(final_fuel, after_refund);
        assert_eq!(error, None);
    }

    #[test]
    fn refund_never_exceeds_reserved_or_initial_frame_fuel() {
        let (after_reserve, after_refund, final_fuel, error) = run_probe(1_000, 900, 5_000);
        assert!(after_reserve < 100);
        assert_eq!(after_refund, after_reserve + 900);
        assert!(after_refund <= 1_000);
        assert_eq!(final_fuel, after_refund);
        assert_eq!(error, None);
    }

    #[test]
    fn reserve_without_fuel_traps_out_of_gas() {
        let mut host = StubHost {
            block: BlockContext {
                chain_id: 3,
                round: ROUND_PLACEHOLDER,
                block_gas_limit: 30_000_000,
                sender: [0xaa; 32],
            },
        };
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let mut linker = Linker::<HostCtx<'_>>::new(&engine);
        linker
            .func_wrap(
                "test",
                "over_reserve",
                |mut caller: Caller<'_, HostCtx<'_>>| -> Result<(), wasmi::Error> {
                    reserve(&mut caller, 1_001)
                },
            )
            .unwrap();
        let module = Module::new(
            &engine,
            "(module (import \"test\" \"over_reserve\" (func $f)) \
             (func (export \"run\") (call $f)))",
        )
        .unwrap();
        let mut store = Store::new(&engine, HostCtx::new(&mut host, false, 1_000, 0));
        store.set_fuel(1_000).unwrap();
        let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
        let run = instance.get_typed_func::<(), ()>(&store, "run").unwrap();
        assert!(run.call(&mut store, ()).is_err());
        assert_eq!(store.get_fuel().unwrap(), 0);
        assert!(matches!(
            store.into_data().error,
            Some(VmError::OutOfGas { limit: 1_000, .. })
        ));
    }
}
