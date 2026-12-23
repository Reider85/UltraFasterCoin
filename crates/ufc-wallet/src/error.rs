//! Типизированные ошибки крейта `ufc-wallet`.

use thiserror::Error;

/// Ошибки криптографии ключей, keystore, HD и адресов.
#[derive(Debug, Error)]
pub enum Error {
    /// Ошибка audited-крейта `secp256k1`.
    #[error("secp256k1: {0}")]
    Secp256k1(#[from] secp256k1::Error),
    /// Ошибка декодирования bech32 (неверный checksum и т.п.).
    #[error("bech32 decode: {0}")]
    Bech32Decode(#[from] bech32::DecodeError),
    /// Ошибка кодирования bech32.
    #[error("bech32 encode: {0}")]
    Bech32Encode(#[from] bech32::EncodeError),
    /// Ошибка BIP-32/39 деривации.
    #[error("bip32: {0}")]
    Bip32(#[from] bip32::Error),
    /// Ошибка AES-GCM (неверный пароль или повреждённый файл).
    #[error("invalid password or corrupted keystore")]
    InvalidPassword,
    /// Неверная длина подписи.
    #[error("invalid signature length: {len}, expected {expected}")]
    InvalidSignatureLength {
        /// Фактическая длина.
        len: usize,
        /// Ожидаемая длина.
        expected: usize,
    },
    /// Неверная длина открытого ключа.
    #[error("invalid public key length: {len}, expected {expected}")]
    InvalidPublicKeyLength {
        /// Фактическая длина.
        len: usize,
        /// Ожидаемая длина.
        expected: usize,
    },
    /// Неверный формат файла keystore.
    #[error("invalid keystore format: {reason}")]
    InvalidKeystoreFormat {
        /// Причина.
        reason: &'static str,
    },
    /// Плайнтекст для keystore превысил лимит (проверено до аллокации).
    #[error("keystore plaintext too long: {len}, max {max}")]
    PlaintextTooLong {
        /// Фактическая длина.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Неизвестный `chain_id`.
    #[error("invalid chain_id: {chain_id}")]
    InvalidChainId {
        /// Значение `chain_id`.
        chain_id: u16,
    },
    /// Неизвестный HRP адреса.
    #[error("invalid address HRP")]
    InvalidNetworkHrp,
    /// Функциональность ещё не реализована (честная заглушка, инвариант #29).
    #[error("not implemented: {feature} (issue {issue})")]
    NotImplemented {
        /// Название функциональности.
        feature: &'static str,
        /// Ссылка на задачу в BACKLOG.
        issue: &'static str,
    },
}
