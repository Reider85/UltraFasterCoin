//! Типизированные ошибки крейта `ufc-ui`.

use thiserror::Error;

use crate::i18n::Key;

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
    /// Ошибка чтения или записи несекретного конфига лаунчера.
    #[error("config error for {path}: {detail}")]
    Config {
        /// Путь конфиг-файла.
        path: String,
        /// Причина ошибки.
        detail: String,
    },
}

/// Типизированные ошибки wallet-клиента (инварианты #15, #24, #29).
#[derive(Debug, Error)]
pub enum WalletUiError {
    /// Ошибка публичного API `ufc-wallet` (пароль, формат, BIP-32/39, bech32).
    #[error("wallet: {0}")]
    Wallet(#[from] ufc_wallet::error::Error),
    /// Пустой пароль.
    #[error("empty password")]
    EmptyPassword,
    /// Пароль и подтверждение не совпали.
    #[error("passwords do not match")]
    PasswordMismatch,
    /// Пользователь не подтвердил сохранение мнемоники.
    #[error("recovery phrase confirmation required")]
    ConfirmationRequired,
    /// Ошибка чтения/записи файла keystore.
    #[error("keystore file {path}: {detail}")]
    Io {
        /// Путь файла.
        path: String,
        /// Причина ошибки.
        detail: String,
    },
}

impl WalletUiError {
    /// Ключ i18n для отображения ошибки в UI (без сырых секретов/путей в тексте).
    pub const fn i18n_key(&self) -> Key {
        match self {
            Self::Wallet(ufc_wallet::error::Error::InvalidPassword) => {
                Key::WalletErrorInvalidPassword
            }
            Self::Wallet(ufc_wallet::error::Error::Bip32(_)) => Key::WalletErrorInvalidMnemonic,
            Self::Wallet(_) => Key::WalletErrorUnsupported,
            Self::EmptyPassword => Key::WalletErrorEmptyPassword,
            Self::PasswordMismatch => Key::WalletErrorPasswordMismatch,
            Self::ConfirmationRequired => Key::WalletErrorConfirmRequired,
            Self::Io { .. } => Key::WalletErrorIo,
        }
    }
}
