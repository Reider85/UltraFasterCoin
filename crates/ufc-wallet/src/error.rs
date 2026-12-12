//! Типизированные ошибки крейта `ufc-wallet`.

use thiserror::Error;

/// Ошибки работы с ключами и keystore.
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
