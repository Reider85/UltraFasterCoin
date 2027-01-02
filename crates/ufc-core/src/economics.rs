//! Экономика Stage 1 — контур фазы 0 (чистые функции, 0 I/O; ADR-0019).
//!
//! ARCHITECT §3.15/§7.2: до шардов — фиксированный block gas limit и
//! `min_relay_fee`; tail emission 0.6%/год, epochs/год и `min_relay_fee_base`
//! вычисляются из параметров детерминированного генезиса (P0-05, BF-22),
//! без дублирования хардкодом.
//! Полная модель (EIP-1559-аналог per shard, multidim fees, staking) —
//! Stage 6 (UFC-103..107), здесь представлена честной typed-заглушкой
//! (инвариант #29).

use thiserror::Error;

use crate::serialize::Genesis;

/// TODO(ADR-0019 amendment): фиксированный block gas limit фазы 0 (до шардов).
/// Предел консервативен и укладывается в host-ABI `gas_left` (`i32`);
/// изменение — consensus-изменение (UFIP + activation epoch, инв. 22).
pub const BLOCK_GAS_LIMIT: u64 = 30_000_000;

// `min_relay_fee` фазы 0 и epochs/год задаются consensus-полями генезиса
// `Genesis::min_relay_fee_base` и `Genesis::epochs_per_year` (BF-22; формат
// эпохи — ARCHITECT §3.5, защита от спама — threat 18).

/// Эпоха генезиса: награда за блок в эпохе 0 равна 0.
pub const GENESIS_EPOCH: u64 = 0;

/// Знаменатель базисных пунктов (100% = 10_000 bps).
pub const BPS_DENOMINATOR: u128 = 10_000;

/// Ошибки контура экономики (checked-арифметика, без паник).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EconomicsError {
    /// Некорректный параметр генезиса.
    #[error("invalid genesis parameter {field}")]
    InvalidGenesisParameter {
        /// Имя параметра.
        field: &'static str,
    },
    /// Переполнение при расчёте (anti-goal ARCHITECT §11).
    #[error("arithmetic overflow in {field}")]
    ArithmeticOverflow {
        /// Имя расчёта/поля.
        field: &'static str,
    },
    /// Запрошенный лимит gas блока превышает фиксированный предел (инв. #12).
    #[error("block gas limit exceeded: requested {requested}, max {max}")]
    BlockGasLimitExceeded {
        /// Запрошенный gas.
        requested: u64,
        /// Предел ([`BLOCK_GAS_LIMIT`]).
        max: u64,
    },
}

/// Проверяет лимит gas блока фазы 0 (инвариант #12 в контуре).
pub fn check_block_gas(gas_limit: u64) -> Result<(), EconomicsError> {
    if gas_limit > BLOCK_GAS_LIMIT {
        Err(EconomicsError::BlockGasLimitExceeded {
            requested: gas_limit,
            max: BLOCK_GAS_LIMIT,
        })
    } else {
        Ok(())
    }
}

/// Годовой tail emission из параметров генезиса:
/// `pre_mint_cap * tail_emission_bps / 10_000` (0.6%/год при 60 bps).
pub fn annual_tail_emission(genesis: &Genesis) -> Result<u128, EconomicsError> {
    if genesis.tail_emission_bps > u16::try_from(BPS_DENOMINATOR).unwrap_or(u16::MAX) {
        return Err(EconomicsError::InvalidGenesisParameter {
            field: "tail_emission_bps",
        });
    }
    genesis
        .pre_mint_cap
        .checked_mul(u128::from(genesis.tail_emission_bps))
        .and_then(|value| value.checked_div(BPS_DENOMINATOR))
        .ok_or(EconomicsError::ArithmeticOverflow {
            field: "annual_tail_emission",
        })
}

/// Tail emission на одну эпоху: `annual_tail_emission / genesis.epochs_per_year`
/// (BF-22).
pub fn epoch_tail_emission(genesis: &Genesis) -> Result<u128, EconomicsError> {
    if genesis.epochs_per_year == 0 {
        return Err(EconomicsError::InvalidGenesisParameter {
            field: "epochs_per_year",
        });
    }
    annual_tail_emission(genesis)?
        .checked_div(u128::from(genesis.epochs_per_year))
        .ok_or(EconomicsError::ArithmeticOverflow {
            field: "epoch_tail_emission",
        })
}

/// Награда за блок в эпохе `epoch` (контур инварианта #12, ROADMAP Этап 6).
///
/// Tail emission активируется только по достижении `pre_mint_cap` (суммарный
/// выпуск `minted_supply >= genesis.pre_mint_cap`); до cap и в эпохе генезиса
/// награда равна 0. После активации — [`epoch_tail_emission`].
///
/// TODO(ADR-0019 amendment): распределение эпохальной эмиссии по блокам и
/// fee-рынок появятся в Stage 6 (UFC-106/UFC-107); в контуре Stage 1 одна
/// эпохальная награда соответствует награде за блок.
pub fn block_reward_at_epoch(
    epoch: u64,
    minted_supply: u128,
    genesis: &Genesis,
) -> Result<u128, EconomicsError> {
    if epoch == GENESIS_EPOCH || minted_supply < genesis.pre_mint_cap {
        return Ok(0);
    }
    epoch_tail_emission(genesis)
}

/// Минимальная комиссия за `gas_used` в фазе 0
/// (`gas_used * genesis.min_relay_fee_base`, BF-22).
pub fn min_fee_for_gas(gas_used: u64, genesis: &Genesis) -> Result<u128, EconomicsError> {
    u128::from(gas_used)
        .checked_mul(genesis.min_relay_fee_base)
        .ok_or(EconomicsError::ArithmeticOverflow {
            field: "min_fee_for_gas",
        })
}

/// EIP-1559-аналог `base_fee` и расщепление fee (burn/validator) — Stage 6
/// (UFC-106, ADR-0019); честная typed-заглушка, инвариант #29.
pub fn base_fee_at_epoch(_epoch: u64, _gas_used: u64) -> Result<u128, crate::error::Error> {
    Err(crate::error::Error::NotImplemented {
        feature: "EIP-1559 base_fee and fee split",
        issue: "UFC-106",
    })
}
