//! Host-ABI: границы linear memory и буферизация эффектов вызова.
//!
//! TODO(ADR-0007 amendment): размер host-буфера не задан в ADR — зафиксирован
//! константой `MAX_HOST_BUFFER` (1 MiB, как лимит storage контракта из ADR-0007)
//! и подлежит ревью; проверка выполняется ДО аллокации.

use ufc_core::vm_traits::{Host, HostError, Log, VmError};
use wasmi::{Caller, Extern, Memory};

/// TODO(ADR-0007 amendment): лимит одного host-буфера (вход/выход).
pub const MAX_HOST_BUFFER: usize = 1024 * 1024;

/// Состояние одного вызова: среда, отложенные эффекты и типизированная ошибка.
pub(crate) struct HostCtx<'a> {
    pub(crate) host: &'a mut dyn Host,
    pub(crate) writes: Vec<([u8; 32], Vec<u8>)>,
    pub(crate) logs: Vec<Log>,
    pub(crate) static_ctx: bool,
    /// Лимит gas кадра (P1-05/UFC-030): источник для типизированной ошибки
    /// OutOfGas при списании веса host-функции.
    pub(crate) gas_limit: u64,
    pub(crate) error: Option<VmError>,
    /// Глубина текущего кадра в стеке вызовов (P1-06/UFC-031).
    pub(crate) call_depth: u32,
    /// Суммарные байты буферизованных записей storage этого кадра (P1-06).
    pub(crate) storage_used: usize,
}

impl<'a> HostCtx<'a> {
    /// Создаёт контекст вызова.
    pub(crate) fn new(
        host: &'a mut dyn Host,
        static_ctx: bool,
        gas_limit: u64,
        call_depth: u32,
    ) -> Self {
        Self {
            host,
            writes: Vec::new(),
            logs: Vec::new(),
            static_ctx,
            gas_limit,
            error: None,
            call_depth,
            storage_used: 0,
        }
    }

    /// Буферизует запись storage, проверив лимит 1 МиБ ДО аллокации
    /// (P1-06/UFC-031, инвариант #8).
    pub(crate) fn buffer_write(&mut self, key: [u8; 32], value: Vec<u8>) -> Result<(), VmError> {
        let next = crate::limits::add_storage_bytes(self.storage_used, value.len())?;
        self.writes.push((key, value));
        self.storage_used = next;
        Ok(())
    }

    /// Чтение слота с учётом ещё не закоммиченных записей текущего кадра.
    pub(crate) fn read_slot(&self, key: &[u8; 32]) -> Option<Vec<u8>> {
        self.writes
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .or_else(|| self.host.storage_read(key))
    }

    /// Фиксирует эффекты только при успешном завершении кадра (иначе откат)
    /// и возвращает зафиксированные логи для receipt.
    pub(crate) fn commit(self) -> Result<Vec<Log>, VmError> {
        for (key, value) in &self.writes {
            self.host.storage_write(*key, value)?;
        }
        for log in &self.logs {
            self.host.emit_log(log.clone())?;
        }
        Ok(self.logs)
    }
}

/// Устанавливает типизированную ошибку и возвращает контролируемую ловушку.
pub(crate) fn trap<T>(
    caller: &mut Caller<'_, HostCtx<'_>>,
    error: VmError,
) -> Result<T, wasmi::Error> {
    caller.data_mut().error = Some(error.clone());
    Err(crate::error::wasm_error(error))
}

/// Безопасный доступ к экспортируемой контрактом памяти `memory`.
pub(crate) fn memory(caller: &Caller<'_, HostCtx<'_>>) -> Result<Memory, VmError> {
    caller
        .get_export("memory")
        .and_then(Extern::into_memory)
        .ok_or_else(|| VmError::MissingImport {
            module: "contract".to_string(),
            name: "memory".to_string(),
        })
}

/// Копирует `len` байт из памяти контракта, проверив лимит до аллокации.
pub(crate) fn read_bytes(
    caller: &Caller<'_, HostCtx<'_>>,
    ptr: u32,
    len: u32,
) -> Result<Vec<u8>, VmError> {
    let len_usize = usize::try_from(len).map_err(|_| VmError::MemoryBounds { ptr, len })?;
    if len_usize > MAX_HOST_BUFFER {
        return Err(VmError::LimitExceeded {
            field: "host_buffer",
            len: len_usize,
            max: MAX_HOST_BUFFER,
        });
    }
    let memory = memory(caller)?;
    let mut bytes = vec![0u8; len_usize];
    memory
        .read(
            caller,
            usize::try_from(ptr).unwrap_or(usize::MAX),
            &mut bytes,
        )
        .map_err(|_| VmError::MemoryBounds { ptr, len })?;
    Ok(bytes)
}

/// Записывает байты в память контракта с проверкой границ.
pub(crate) fn write_bytes(
    caller: &mut Caller<'_, HostCtx<'_>>,
    ptr: u32,
    bytes: &[u8],
) -> Result<(), VmError> {
    if bytes.len() > MAX_HOST_BUFFER {
        return Err(VmError::LimitExceeded {
            field: "host_buffer",
            len: bytes.len(),
            max: MAX_HOST_BUFFER,
        });
    }
    let memory = memory(caller)?;
    memory
        .write(
            &mut *caller,
            usize::try_from(ptr).unwrap_or(usize::MAX),
            bytes,
        )
        .map_err(|_| VmError::MemoryBounds {
            ptr,
            len: u32::try_from(bytes.len()).unwrap_or(u32::MAX),
        })
}

/// Читает ровно 32 байта (ключ storage / хэш) из памяти контракта.
pub(crate) fn read_key(
    caller: &Caller<'_, HostCtx<'_>>,
    ptr: u32,
    function: &'static str,
) -> Result<[u8; 32], VmError> {
    let bytes = read_bytes(caller, ptr, 32)?;
    let mut key = [0u8; 32];
    if bytes.len() != 32 {
        return Err(VmError::InvalidInput {
            function,
            reason: "expected 32-byte key",
        });
    }
    key.copy_from_slice(&bytes);
    Ok(key)
}

/// Проверка static-контекста перед записью storage.
pub(crate) fn check_storage_write(ctx: &HostCtx<'_>) -> Result<(), HostError> {
    if ctx.static_ctx {
        Err(HostError::StaticWriteDenied)
    } else {
        Ok(())
    }
}

/// Проверка static-контекста перед испусканием лога.
pub(crate) fn check_log(ctx: &HostCtx<'_>) -> Result<(), HostError> {
    if ctx.static_ctx {
        Err(HostError::StaticLogDenied)
    } else {
        Ok(())
    }
}
