//! Governance Stage 1 — контур UFIP + activation epoch (чистые функции, 0 I/O).
//!
//! ADR-0012, инвариант #22: `consensus_version` меняется ТОЛЬКО на границе
//! эпохи (по activation epoch активированных UFIP); блок знает свою версию,
//! расхождение детектируется сразу. On-chain signaling (BLS-аттестации,
//! ≥75% за 2 эпохи) — Stage 6 (UFC-108, ADR-0020), здесь честная
//! typed-заглушка (инвариант #29).

use thiserror::Error;

use crate::{consensus_rules::RulesError, error::Error as CoreError};

/// Стартовая `consensus_version` (ADR-0012, инвариант #22).
pub const INITIAL_CONSENSUS_VERSION: u32 = 1;

/// Порог on-chain signaling: ≥75% стейка (ADR-0012/ADR-0020).
pub const SIGNALING_THRESHOLD_BPS: u16 = 7500;
/// Число эпох непрерывного signaling перед активацией (ADR-0012/ADR-0020).
pub const SIGNALING_EPOCHS: u64 = 2;

/// Ошибки governance-контура.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum GovernanceError {
    /// Блок объявил чужую `consensus_version` (форк виден мгновенно, ADR-0012).
    #[error("consensus_version mismatch at epoch {epoch}: expected {expected}, got {got}")]
    VersionMismatch {
        /// Эпоха блока.
        epoch: u64,
        /// Ожидаемая версия по расписанию UFIP.
        expected: u32,
        /// Версия, объявленная блоком.
        got: u32,
    },
    /// Число активаций не представимо в `u32` (checked-арифметика).
    #[error("consensus_version overflow: {count} activations")]
    VersionOverflow {
        /// Число активаций.
        count: usize,
    },
    /// Некорректный `chain_id`/порядок активации UFIP.
    #[error(transparent)]
    Rules(#[from] RulesError),
    /// Честная typed-заглушка функциональности Stage 6 (инвариант #29).
    #[error(transparent)]
    NotImplemented(#[from] CoreError),
}

/// UFIP (UltraFasterCoin Improvement Proposal, ADR-0012).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ufip {
    /// Уникальный номер UFIP.
    pub id: u64,
    /// blake3-хэш содержимого UFIP (идентификатор для on-chain signaling).
    pub hash: [u8; 32],
    /// Эпоха активации (граница эпох, не высота блока).
    pub activation_epoch: u64,
    /// Описание изменения (не участвует в consensus-правилах).
    pub description: String,
}

/// `consensus_version`, которую обязан нести блок в эпохе `epoch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockVersion {
    /// Номер эпохи.
    pub epoch: u64,
    /// Ожидаемая версия консенсуса.
    pub consensus_version: u32,
}

impl BlockVersion {
    /// Вычисляет версию блока в эпохе `epoch` по списку активированных UFIP.
    pub fn at_epoch(epoch: u64, ufips: &[Ufip]) -> Result<Self, GovernanceError> {
        Ok(Self {
            epoch,
            consensus_version: consensus_version_at_epoch(epoch, ufips)?,
        })
    }
}

/// `consensus_version` в эпохе `epoch`: стартовая версия плюс число UFIP,
/// активированных на границах `<= epoch` (не зависит от порядка списка).
pub fn consensus_version_at_epoch(epoch: u64, ufips: &[Ufip]) -> Result<u32, GovernanceError> {
    let activations = ufips
        .iter()
        .filter(|ufip| ufip.activation_epoch <= epoch)
        .count();
    let increment = u32::try_from(activations)
        .map_err(|_| GovernanceError::VersionOverflow { count: activations })?;
    INITIAL_CONSENSUS_VERSION
        .checked_add(increment)
        .ok_or(GovernanceError::VersionOverflow { count: activations })
}

/// Проверяет, что блок объявил корректную `consensus_version` для своей эпохи
/// (инвариант #22, ADR-0012).
pub fn valid_version_for_epoch(
    version: u32,
    epoch: u64,
    ufips: &[Ufip],
) -> Result<(), GovernanceError> {
    let expected = consensus_version_at_epoch(epoch, ufips)?;
    if version == expected {
        Ok(())
    } else {
        Err(GovernanceError::VersionMismatch {
            epoch,
            expected,
            got: version,
        })
    }
}

/// On-chain signaling: BLS-аттестация UFIP-hash валидаторами,
/// порог [`SIGNALING_THRESHOLD_BPS`] за [`SIGNALING_EPOCHS`] эпохи —
/// Stage 6 (UFC-108, ADR-0020); честная typed-заглушка, инвариант #29.
pub fn on_chain_signaling(
    _ufip_hash: [u8; 32],
    _threshold_bps: u16,
) -> Result<(), GovernanceError> {
    Err(CoreError::NotImplemented {
        feature: "UFIP on-chain BLS signaling",
        issue: "UFC-108",
    }
    .into())
}
