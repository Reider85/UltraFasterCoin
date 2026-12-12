//! Типизированные ошибки крейта `ufc-storage`.

use thiserror::Error;

/// Ошибки слоя хранения.
#[derive(Debug, Error)]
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
