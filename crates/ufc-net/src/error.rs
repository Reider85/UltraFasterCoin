//! Типизированные ошибки крейта `ufc-net`.

use thiserror::Error;

/// Ошибки P2P-слоя.
#[derive(Debug, Error)]
pub enum Error {
    /// Заявленная длина кадра превышает предел (проверено до аллокации).
    #[error("frame too large: len {len}, max {max}")]
    FrameTooLarge {
        /// Заявленная длина.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Вход оборван раньше конца кадра.
    #[error("unexpected eof: need {need}, got {got}")]
    UnexpectedEof {
        /// Требуемое число байт.
        need: usize,
        /// Доступное число байт.
        got: usize,
    },
    /// Кадр нулевой длины не допускается.
    #[error("zero length frame")]
    ZeroLength,
    /// Функциональность ещё не реализована (честная заглушка, инвариант #29).
    #[error("not implemented: {feature} (issue {issue})")]
    NotImplemented {
        /// Название функциональности.
        feature: &'static str,
        /// Ссылка на задачу в BACKLOG.
        issue: &'static str,
    },
}
