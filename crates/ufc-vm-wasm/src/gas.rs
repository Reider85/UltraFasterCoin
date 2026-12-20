//! Gas metering поверх wasmi fuel (ADR-0014, P1-05/UFC-030).
//!
//! Инструкции считаются встроенным fuel-счётчиком wasmi; веса host-функций
//! списываются этим модулем ДО выполнения операции. Конверсия fuel ↔ gas —
//! константа: 1 fuel = 1 gas. Значение не задано в ADR-0014, поэтому оно
//! provisional и помечено `TODO(ADR-0014 amendment)` (правило 10 P1-00).
//!
//! wasmi 2.0.6 не предоставляет `Caller::consume_fuel`: списание идёт через
//! `get_fuel`/`set_fuel` с проверкой `checked_sub`; при нехватке топлива
//! выставляется типизированная ошибка [`VmError::OutOfGas`] и возвращается
//! контролируемая ловушка — эффекты кадра не коммитятся.

use ufc_core::vm_traits::VmError;
use wasmi::Caller;

use crate::abi::{trap, HostCtx};
use crate::error::wasm_error;

/// TODO(ADR-0014 amendment): конверсия fuel ↔ gas; 1 fuel = 1 gas.
/// Изменение константы меняет `gas_used` и является consensus-изменением.
pub const FUEL_PER_GAS: u64 = 1;

/// Перевод gas в fuel; `None` при переполнении (трактуется как OutOfGas).
pub fn gas_to_fuel(gas: u64) -> Option<u64> {
    gas.checked_mul(FUEL_PER_GAS)
}

/// Перевод fuel в gas (deferred-деление для будущего amendment).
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
