//! Правила консенсуса: `chain_id`, replay protection, nonce (инвариант #2).
//!
//! Чистые функции без I/O; state-tracking появится на Stage 1.
//! См. ARCHITECT.md §3.2, §5.

use crate::serialize::{
    SerializeError, Transaction, MAX_CODE_LEN, MAX_PAYLOAD_LEN, MAX_PUBKEY_LEN, MAX_SIGNATURE_LEN,
    TX_TYPE_BLOB, TX_TYPE_CALL, TX_TYPE_CREATE, TX_TYPE_STAKE_DEPOSIT, TX_TYPE_STAKE_WITHDRAW,
    TX_TYPE_TRANSFER,
};
use crate::tx_types::{decode_tx_payload, TxPayload, MIN_STAKE_BASE_UNITS};
use thiserror::Error;

/// Идентификатор сети (кодируется в канонических байтах транзакции).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainId {
    /// Mainnet, `chain_id = 1`.
    Mainnet = 1,
    /// Testnet, `chain_id = 2`.
    Testnet = 2,
    /// Regtest, `chain_id = 3`.
    Regtest = 3,
}

impl ChainId {
    /// Преобразует число в `ChainId`; неизвестное значение → ошибка.
    pub fn from_u16(value: u16) -> Result<Self, RulesError> {
        match value {
            1 => Ok(Self::Mainnet),
            2 => Ok(Self::Testnet),
            3 => Ok(Self::Regtest),
            other => Err(RulesError::InvalidChainId { chain_id: other }),
        }
    }

    /// Числовое значение `chain_id`.
    pub fn as_u16(self) -> u16 {
        self as u16
    }
}

/// Ошибки правил консенсуса Stage 0.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RulesError {
    /// Неизвестный `chain_id`.
    #[error("invalid chain_id: {chain_id}")]
    InvalidChainId {
        /// Полученное значение.
        chain_id: u16,
    },
    /// Nonce не строго монотонен (replay).
    #[error("nonce not monotonic: expected {expected}, got {got}")]
    NonceNotMonotonic {
        /// Ожидаемый nonce.
        expected: u64,
        /// Полученный nonce.
        got: u64,
    },
    /// Каноническая полезная нагрузка не декодируется (лимиты/версия/тег).
    #[error("invalid tx payload: {0}")]
    Payload(#[from] SerializeError),
    /// Неизвестный `tx_type` конверта.
    #[error("invalid tx type: {tx_type}")]
    InvalidTxType {
        /// Полученное значение.
        tx_type: u8,
    },
    /// Подпись отсутствует или превышает предел.
    #[error("invalid signature length: {len}, expected 1..={max}")]
    SignatureLength {
        /// Фактическая длина.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Открытый ключ отправителя отсутствует или превышает предел.
    #[error("invalid public key length: {len}, expected 1..={max}")]
    PublicKeyLength {
        /// Фактическая длина.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Нулевая сумма перевода/стейка.
    #[error("zero amount for tx_type {tx_type}")]
    ZeroAmount {
        /// Тип транзакции.
        tx_type: u8,
    },
    /// Байткод контракта превышает лимит 24 КБ (ROADMAP Этап 1).
    #[error("code too large: {len} > {max}")]
    CodeTooLarge {
        /// Фактический размер.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Blob превышает лимит payload (P0-06).
    #[error("blob too large: {len} > {max}")]
    BlobTooLarge {
        /// Фактический размер.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Депозит меньше минимального стейка (ADR-0018).
    #[error("stake below minimum: {amount} < {min}")]
    StakeBelowMinimum {
        /// Запрошенная сумма.
        amount: u128,
        /// Минимум.
        min: u128,
    },
    /// Недостаточно баланса отправителя.
    #[error("insufficient balance: available {available}, required {required}")]
    InsufficientBalance {
        /// Доступно.
        available: u128,
        /// Требуется.
        required: u128,
    },
    /// Вывод стейка превышает заблокированную сумму.
    #[error("stake exceeds locked: requested {requested}, locked {locked}")]
    StakeExceedsLocked {
        /// Запрошенный вывод.
        requested: u128,
        /// Заблокированная сумма.
        locked: u128,
    },
    /// Вывод стейка запрошен не владельцем валидаторского слота.
    #[error("stake owner mismatch: sender {sender:?}, validator {validator:?}")]
    StakeOwnerMismatch {
        /// Ключ SMT подписанта транзакции.
        sender: [u8; 32],
        /// Ключ SMT валидатора из полезной нагрузки.
        validator: [u8; 32],
    },
    /// Checked-арифметика при исполнении (без паник, anti-goal §11).
    #[error("arithmetic overflow in {field}")]
    ArithmeticOverflow {
        /// Поле, в котором произошло переполнение.
        field: &'static str,
    },
}

/// Проверяет `chain_id` и строго монотонный nonce (replay protection).
pub fn check_replay(tx: &Transaction, expected_nonce: u64) -> Result<(), RulesError> {
    ChainId::from_u16(tx.chain_id)?;

    if tx.nonce != expected_nonce {
        return Err(RulesError::NonceNotMonotonic {
            expected: expected_nonce,
            got: tx.nonce,
        });
    }
    Ok(())
}

/// Проверяет форму транзакции Stage 1 и возвращает типизированную нагрузку.
///
/// Криптографическую проверку подписи выполняет `ufc-node` (через
/// `ufc-wallet`): ядро остаётся 0 I/O и не зависит от secp256k1.
pub fn check_tx_shape(tx: &Transaction) -> Result<TxPayload, RulesError> {
    ChainId::from_u16(tx.chain_id)?;
    if !matches!(
        tx.tx_type,
        TX_TYPE_TRANSFER
            | TX_TYPE_CREATE
            | TX_TYPE_CALL
            | TX_TYPE_BLOB
            | TX_TYPE_STAKE_DEPOSIT
            | TX_TYPE_STAKE_WITHDRAW
    ) {
        return Err(RulesError::InvalidTxType {
            tx_type: tx.tx_type,
        });
    }
    if tx.signature.is_empty() || tx.signature.len() > MAX_SIGNATURE_LEN {
        return Err(RulesError::SignatureLength {
            len: tx.signature.len(),
            max: MAX_SIGNATURE_LEN,
        });
    }
    if tx.sender_pubkey.is_empty() || tx.sender_pubkey.len() > MAX_PUBKEY_LEN {
        return Err(RulesError::PublicKeyLength {
            len: tx.sender_pubkey.len(),
            max: MAX_PUBKEY_LEN,
        });
    }
    let payload = decode_tx_payload(tx.tx_type, &tx.payload)?;
    match &payload {
        TxPayload::Transfer { amount, .. }
        | TxPayload::StakeDeposit { amount, .. }
        | TxPayload::StakeWithdraw { amount, .. } => {
            if *amount == 0 {
                return Err(RulesError::ZeroAmount {
                    tx_type: tx.tx_type,
                });
            }
        }
        TxPayload::Create { code } => {
            if code.len() > MAX_CODE_LEN {
                return Err(RulesError::CodeTooLarge {
                    len: code.len(),
                    max: MAX_CODE_LEN,
                });
            }
        }
        TxPayload::Blob { data } => {
            if data.len() > MAX_PAYLOAD_LEN {
                return Err(RulesError::BlobTooLarge {
                    len: data.len(),
                    max: MAX_PAYLOAD_LEN,
                });
            }
        }
        TxPayload::Call { .. } => {}
    }
    if let TxPayload::StakeDeposit { amount, .. } = &payload {
        if *amount < MIN_STAKE_BASE_UNITS {
            return Err(RulesError::StakeBelowMinimum {
                amount: *amount,
                min: MIN_STAKE_BASE_UNITS,
            });
        }
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::{check_replay, ChainId, RulesError};
    use crate::serialize::{Transaction, FORMAT_VERSION, TX_TYPE_TRANSFER};

    fn tx(chain_id: u16, nonce: u64) -> Transaction {
        Transaction {
            format_version: FORMAT_VERSION,
            chain_id,
            tx_type: TX_TYPE_TRANSFER,
            sender_pubkey: vec![0x02; 33],
            nonce,
            payload: Vec::new(),
            signature: Vec::new(),
        }
    }

    #[test]
    fn valid_chain_id_and_nonce_pass() {
        assert_eq!(ChainId::from_u16(1), Ok(ChainId::Mainnet));
        assert_eq!(ChainId::from_u16(2), Ok(ChainId::Testnet));
        assert_eq!(ChainId::from_u16(3), Ok(ChainId::Regtest));
        assert!(check_replay(&tx(2, 7), 7).is_ok());
    }

    #[test]
    fn invalid_chain_id_is_rejected() {
        assert!(matches!(
            check_replay(&tx(99, 7), 7),
            Err(RulesError::InvalidChainId { chain_id: 99 })
        ));
    }

    #[test]
    fn stale_and_future_nonce_are_rejected() {
        assert!(matches!(
            check_replay(&tx(2, 6), 7),
            Err(RulesError::NonceNotMonotonic {
                expected: 7,
                got: 6
            })
        ));
        assert!(matches!(
            check_replay(&tx(2, 8), 7),
            Err(RulesError::NonceNotMonotonic {
                expected: 7,
                got: 8
            })
        ));
    }
}
