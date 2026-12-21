//! Лимиты VM и защита от reentrancy (ADR-0007, ROADMAP Этап 1,
//! ARCHITECT §6 threat 20, инвариант #8).
//!
//! TODO(ADR-0007 amendment): ADR фиксирует числа (24 КБ / 1 МиБ / 1024), но не
//! режим reentrancy. Зафиксирован EIP-150-стиль: повторный вход разрешён, но
//! вложенный кадр получает только `remaining - remaining / 64` gas, а
//! глубина стека ограничена жёстко. Полный запрет по адресу отклонён.
//! TODO(ADR-0007 amendment): учёт storage ведётся по байтам, буферизованным
//! в кадре; полный per-contract учёт появится вместе с RocksDB (Stage 4).

use ufc_core::vm_traits::VmError;

/// Лимит байткода контракта (24 КБ, ROADMAP Этап 1). Единственный источник —
/// канонический лимит `ufc-core`, чтобы не расходиться с witness/serialize.
pub use ufc_core::serialize::MAX_CODE_LEN;

/// TODO(ADR-0007 amendment): лимит storage одного контракта (1 МиБ).
pub const MAX_STORAGE_PER_CONTRACT: usize = 1024 * 1024;

/// TODO(ADR-0007 amendment): предельная глубина стека вызовов (1024).
pub const MAX_CALL_DEPTH: u32 = 1024;

/// TODO(ADR-0007 amendment): делитель EIP-150 — вложенный вызов получает
/// `remaining - remaining / 64` gas (1/64 остаётся вызывающему кадру).
pub const EIP150_GAS_DIVISOR: u64 = 64;

/// Глубина следующего вложенного вызова; переполнение — типизированная ошибка.
pub fn next_depth(depth: u32) -> Result<u32, VmError> {
    depth.checked_add(1).ok_or(VmError::DepthLimitExceeded {
        depth: u32::MAX,
        max: MAX_CALL_DEPTH,
    })
}

/// Gas-лимит вложенного вызова по EIP-150 (Checked arithmetic, без паники).
pub fn eip150_gas_limit(remaining: u64) -> u64 {
    remaining
        .checked_sub(remaining / EIP150_GAS_DIVISOR)
        .unwrap_or(0)
}

/// Добавляет байты буферизованной записи к суммарному объёму storage кадра;
/// лимит проверяется до попадания в буфер (инвариант #8).
pub fn add_storage_bytes(used: usize, bytes: usize) -> Result<usize, VmError> {
    let next = used
        .checked_add(bytes)
        .ok_or(VmError::StorageLimitExceeded {
            len: usize::MAX,
            max: MAX_STORAGE_PER_CONTRACT,
        })?;
    if next > MAX_STORAGE_PER_CONTRACT {
        return Err(VmError::StorageLimitExceeded {
            len: next,
            max: MAX_STORAGE_PER_CONTRACT,
        });
    }
    Ok(next)
}
