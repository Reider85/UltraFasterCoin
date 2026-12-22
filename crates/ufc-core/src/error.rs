//! Типизированные ошибки крейта `ufc-core`.

use thiserror::Error;

/// Ошибки чистое ядра.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Error {
    /// Функциональность ещё не реализована (честная заглушка, инвариант #29).
    #[error("not implemented: {feature} (issue {issue})")]
    NotImplemented {
        /// Название функциональности.
        feature: &'static str,
        /// Ссылка на задачу в BACKLOG.
        issue: &'static str,
    },
}
