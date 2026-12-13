//! Типизированные ошибки крейта `ufc-ui`.

use thiserror::Error;

/// Ошибки дизайн-системы и UI-слоя.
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
