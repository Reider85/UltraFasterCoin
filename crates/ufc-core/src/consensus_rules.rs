//! Правила консенсуса: `chain_id`, replay protection, nonce (инвариант #2).
//!
//! Чистые функции без I/O; state-tracking появится на Stage 1.
//! См. ARCHITECT.md §3.2, §5.

use crate::serialize::Transaction;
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
