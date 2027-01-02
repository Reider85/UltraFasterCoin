#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Интеграционные тесты экономических контуров Stage 1 (UFC-035, ADR-0019 фаза 0).
//!
//! Значения сверяются с закоммиченной фикстурой `config/genesis.json` (P0-05, BF-22).

use serde::Deserialize;
use std::fs;
use ufc_core::economics::{
    annual_tail_emission, block_reward_at_epoch, check_block_gas, epoch_tail_emission,
    min_fee_for_gas, EconomicsError, BLOCK_GAS_LIMIT,
};
use ufc_core::serialize::{encode_genesis, genesis_hash, Allocation, Genesis, FORMAT_VERSION};
use ufc_core::EXPECTED_GENESIS_HASH;

#[derive(Debug, Deserialize)]
struct GenesisConfig {
    chain_id: u16,
    allocations: Vec<AllocationConfig>,
    pre_mint_cap: u128,
    tail_emission_bps: u16,
    epochs_per_year: u64,
    min_relay_fee_base: u128,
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
        epochs_per_year: config.epochs_per_year,
        min_relay_fee_base: config.min_relay_fee_base,
    };
    assert_eq!(
        genesis_hash(&encode_genesis(&genesis)),
        EXPECTED_GENESIS_HASH,
        "fixture must match EXPECTED_GENESIS_HASH"
    );
    genesis
}

fn custom_genesis(
    pre_mint_cap: u128,
    tail_emission_bps: u16,
    epochs_per_year: u64,
    min_relay_fee_base: u128,
) -> Genesis {
    Genesis {
        format_version: FORMAT_VERSION,
        chain_id: 2,
        allocations: Vec::new(),
        pre_mint_cap,
        tail_emission_bps,
        epochs_per_year,
        min_relay_fee_base,
    }
}

#[test]
fn fixture_parameters_define_annual_tail_emission() {
    let genesis = fixture_genesis();
    assert_eq!(genesis.pre_mint_cap, 1_000_000_000);
    assert_eq!(genesis.tail_emission_bps, 60);
    assert_eq!(genesis.epochs_per_year, 365);
    assert_eq!(genesis.min_relay_fee_base, 1);
    assert_eq!(annual_tail_emission(&genesis).unwrap(), 6_000_000);
    assert_eq!(
        block_reward_at_epoch(1, genesis.pre_mint_cap, &genesis).unwrap(),
        6_000_000 / u128::from(genesis.epochs_per_year)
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
        annual_tail_emission(&custom_genesis(10_000, 60, 365, 1)).unwrap(),
        60
    );
    assert_eq!(
        annual_tail_emission(&custom_genesis(10_000, 0, 365, 1)).unwrap(),
        0
    );
    assert_eq!(
        annual_tail_emission(&custom_genesis(10_000, 10_001, 365, 1)),
        Err(EconomicsError::InvalidGenesisParameter {
            field: "tail_emission_bps"
        })
    );
    assert_eq!(
        annual_tail_emission(&custom_genesis(u128::MAX, 60, 365, 1)),
        Err(EconomicsError::ArithmeticOverflow {
            field: "annual_tail_emission"
        })
    );
}

#[test]
fn epochs_per_year_and_min_relay_fee_come_from_genesis() {
    let genesis = fixture_genesis();
    assert_eq!(
        epoch_tail_emission(&genesis).unwrap(),
        epoch_tail_emission(&custom_genesis(1_000_000_000, 60, 365, 1)).unwrap()
    );
    assert_eq!(
        epoch_tail_emission(&custom_genesis(10_000, 60, 100, 1)).unwrap(),
        0
    );
    assert_eq!(
        epoch_tail_emission(&custom_genesis(100_000, 60, 200, 1)).unwrap(),
        3
    );
    assert_eq!(
        epoch_tail_emission(&custom_genesis(10_000, 60, 0, 1)),
        Err(EconomicsError::InvalidGenesisParameter {
            field: "epochs_per_year"
        })
    );

    assert_eq!(
        min_fee_for_gas(21_000, &genesis).unwrap(),
        21_000 * genesis.min_relay_fee_base
    );
    assert_eq!(
        min_fee_for_gas(21_000, &custom_genesis(10_000, 60, 365, 7)).unwrap(),
        147_000
    );
    assert_eq!(
        min_fee_for_gas(u64::MAX, &custom_genesis(10_000, 60, 365, u128::MAX)),
        Err(EconomicsError::ArithmeticOverflow {
            field: "min_fee_for_gas"
        })
    );
}

#[test]
fn phase0_fee_and_block_gas_limit_enforced() {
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
