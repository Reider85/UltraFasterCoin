//! Преобразование ошибок `wasmi` в типизированные ошибки ядра.

use ufc_core::vm_traits::VmError;

/// Превращает типизированную ошибку в контролируемую wasmi-ловушку (trap).
pub fn wasm_error<E: std::fmt::Display>(error: E) -> wasmi::Error {
    wasmi::Error::new(error.to_string())
}

/// Маппинг ошибки вызова entry-функции в [`VmError`].
pub fn into_vm_error(function: &str, error: wasmi::Error) -> VmError {
    VmError::Invoke {
        function: function.to_string(),
        reason: error.to_string(),
    }
}
