//! Типизированные ошибки крейта `ufc-node`.

use thiserror::Error;

/// Ошибки сборки и запуска узла.
#[derive(Debug, Error)]
pub enum Error {
    /// Ошибка чтения конфигурации/генезиса.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// Ошибка разбора JSON-конфигурации (разрешённый config-путь).
    #[error("json config: {0}")]
    Json(#[from] serde_json::Error),
    /// Хэш генезиса не совпал с ожидаемым — фатальная ошибка старта.
    #[error("genesis hash mismatch: expected {expected:?}, got {got:?}")]
    GenesisHashMismatch {
        /// Ожидаемый хэш.
        expected: [u8; 32],
        /// Фактический хэш.
        got: [u8; 32],
    },
    /// Функциональность ещё не реализована (честная заглушка, инвариант #29).
    #[error("not implemented: {feature} (issue {issue})")]
    NotImplemented {
        /// Название функциональности.
        feature: &'static str,
        /// Ссылка на задачу в BACKLOG.
        issue: &'static str,
    },
}
