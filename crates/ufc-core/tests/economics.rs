#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Интеграционные тесты экономических контуров Stage 1 (UFC-035, ADR-0019 фаза 0).
//!
//! Значения сверяются с закоммиченной фикстурой `config/genesis.json` (P0-05).

use serde::Deserialize;
use std::fs;
use ufc_core::economics::{
    annual_tail_emission, block_reward_at_epoch, check_block_gas, EconomicsError, BLOCK_GAS_LIMIT,
    EPOCHS_PER_YEAR, MIN_RELAY_FEE,
};
use ufc_core::serialize::{encode_genesis, genesis_hash, Allocation, Genesis, FORMAT_VERSION};
use ufc_core::EXPECTED_GENESIS_HASH;

#[derive(Debug, Deserialize)]
struct GenesisConfig {
    chain_id: u16,
    allocations: Vec<AllocationConfig>,
    pre_mint_cap: u128,
    tail_emission_bps: u16,
}

#[derive(Debug, Deserialize)]
struct AllocationConfig {
    address: String,
    amount: u128,
}

fn fixture_genesis() -> Genesis {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config/genesis.json");
    let raw = fs::read_to_string(path).expect("genesis fixture must be readable");
    let config: GenesisConfig = serde_json::from_str(&raw).expect("genesis fixture must be JSON");
    let mut allocations: Vec<Allocation> = config
        .allocations
        .iter()
        .map(|item| Allocation {
            address: item.address.as_bytes().to_vec(),
            amount: item.amount,
        })
        .collect();
    allocations.sort_by(|left, right| left.address.cmp(&right.address));
    let genesis = Genesis {
        format_version: FORMAT_VERSION,
        chain_id: config.chain_id,
        allocations,
        pre_mint_cap: config.pre_mint_cap,
        tail_emission_bps: config.tail_emission_bps,
    };
    assert_eq!(
        genesis_hash(&encode_genesis(&genesis)),
        EXPECTED_GENESIS_HASH,
        "fixture must match EXPECTED_GENESIS_HASH"
    );
    genesis
}

fn custom_genesis(pre_mint_cap: u128, tail_emission_bps: u16) -> Genesis {
    Genesis {
        format_version: FORMAT_VERSION,
        chain_id: 2,
        allocations: Vec::new(),
        pre_mint_cap,
        tail_emission_bps,
    }
}

#[test]
fn fixture_parameters_define_annual_tail_emission() {
    let genesis = fixture_genesis();
    assert_eq!(genesis.pre_mint_cap, 1_000_000_000);
    assert_eq!(genesis.tail_emission_bps, 60);
    assert_eq!(annual_tail_emission(&genesis).unwrap(), 6_000_000);
    assert_eq!(
        block_reward_at_epoch(1, genesis.pre_mint_cap, &genesis).unwrap(),
        6_000_000 / u128::from(EPOCHS_PER_YEAR)
    );
    assert_eq!(
        block_reward_at_epoch(1, genesis.pre_mint_cap, &genesis).unwrap(),
        16_438
    );
}

#[test]
fn tail_emission_activates_only_at_pre_mint_cap() {
    let genesis = fixture_genesis();
    let cap = genesis.pre_mint_cap;
    assert_eq!(block_reward_at_epoch(0, cap, &genesis).unwrap(), 0);
    assert_eq!(block_reward_at_epoch(10, cap - 1, &genesis).unwrap(), 0);
    assert_eq!(block_reward_at_epoch(1, cap, &genesis).unwrap(), 16_438);
    assert_eq!(
        block_reward_at_epoch(1_000, cap + 1, &genesis).unwrap(),
        16_438
    );
    assert_eq!(
        block_reward_at_epoch(5, cap, &genesis).unwrap(),
        block_reward_at_epoch(42, cap, &genesis).unwrap()
    );
}

#[test]
fn annual_tail_emission_uses_genesis_params_and_checked_arithmetic() {
    assert_eq!(
        annual_tail_emission(&custom_genesis(10_000, 60)).unwrap(),
        60
    );
    assert_eq!(annual_tail_emission(&custom_genesis(10_000, 0)).unwrap(), 0);
    assert_eq!(
        annual_tail_emission(&custom_genesis(10_000, 10_001)),
        Err(EconomicsError::InvalidGenesisParameter {
            field: "tail_emission_bps"
        })
    );
    assert_eq!(
        annual_tail_emission(&custom_genesis(u128::MAX, 60)),
        Err(EconomicsError::ArithmeticOverflow {
            field: "annual_tail_emission"
        })
    );
}

#[test]
fn phase0_fee_and_block_gas_limit_enforced() {
    const { assert!(MIN_RELAY_FEE > 0) };
    const { assert!(BLOCK_GAS_LIMIT > 0) };
    assert_eq!(check_block_gas(0), Ok(()));
    assert_eq!(check_block_gas(BLOCK_GAS_LIMIT), Ok(()));
    assert_eq!(
        check_block_gas(BLOCK_GAS_LIMIT.saturating_add(1)),
        Err(EconomicsError::BlockGasLimitExceeded {
            requested: BLOCK_GAS_LIMIT.saturating_add(1),
            max: BLOCK_GAS_LIMIT,
        })
    );
}
