//! Детерминированный генезис: JSON-конфиг → `Genesis` → канонические байты → blake3.
//!
//! `serde`/`serde_json` используются только здесь (config-путь, ARCHITECT §3.1),
//! никогда в consensus-кодировке. См. ARCHITECT.md §5, инвариант #10.

use crate::error::Error;
use serde::Deserialize;
use ufc_core::{
    serialize::{encode_genesis, genesis_hash, Allocation, Genesis, FORMAT_VERSION},
    EXPECTED_GENESIS_HASH, EXPECTED_REGTEST_GENESIS_HASH,
};

/// путь к генезису по умолчанию (относительно корня репозитория).
pub const GENESIS_PATH: &str = "config/genesis.json";

/// путь к regtest-генезису встроенной ноды (относительно корня репозитория).
pub const REGTEST_GENESIS_PATH: &str = "config/genesis.regtest.json";

#[derive(Debug, Deserialize)]
struct GenesisConfig {
    chain_id: u16,
    allocations: Vec<AllocationConfig>,
    pre_mint_cap: u64,
    tail_emission_bps: u16,
    epochs_per_year: u64,
    min_relay_fee_base: u128,
}

#[derive(Debug, Deserialize)]
struct AllocationConfig {
    address: String,
    amount: u64,
}

/// Собирает `Genesis` из JSON; аллокации сортируются по адресу канонично.
pub fn build_genesis(json: &str) -> Result<Genesis, Error> {
    let config: GenesisConfig = serde_json::from_str(json)?;

    let mut allocations: Vec<Allocation> = config
        .allocations
        .iter()
        .map(|item| Allocation {
            address: item.address.as_bytes().to_vec(),
            amount: u128::from(item.amount),
        })
        .collect();
    allocations.sort_by(|left, right| left.address.cmp(&right.address));

    Ok(Genesis {
        format_version: FORMAT_VERSION,
        chain_id: config.chain_id,
        allocations,
        pre_mint_cap: u128::from(config.pre_mint_cap),
        tail_emission_bps: config.tail_emission_bps,
        epochs_per_year: config.epochs_per_year,
        min_relay_fee_base: config.min_relay_fee_base,
    })
}

/// Хэш канонических байт генезиса.
pub fn hash_of(genesis: &Genesis) -> [u8; 32] {
    genesis_hash(&encode_genesis(genesis))
}

/// Сверяет хэш генезиса с `EXPECTED_GENESIS_HASH` (фатально при несовпадении).
pub fn verify_genesis(json: &str) -> Result<Genesis, Error> {
    verify_genesis_with_expected(json, EXPECTED_GENESIS_HASH)
}

/// Сверяет хэш regtest-генезиса встроенной ноды с `EXPECTED_REGTEST_GENESIS_HASH`.
pub fn verify_regtest_genesis(json: &str) -> Result<Genesis, Error> {
    verify_genesis_with_expected(json, EXPECTED_REGTEST_GENESIS_HASH)
}

fn verify_genesis_with_expected(json: &str, expected: [u8; 32]) -> Result<Genesis, Error> {
    let genesis = build_genesis(json)?;
    let got = hash_of(&genesis);
    if got != expected {
        return Err(Error::GenesisHashMismatch { expected, got });
    }
    Ok(genesis)
}

/// Загружает генезис при старте узла: `UFC_GENESIS_PATH` или путь по умолчанию.
pub fn verify_startup_genesis() -> Result<Genesis, Error> {
    let path = std::env::var("UFC_GENESIS_PATH").unwrap_or_else(|_| GENESIS_PATH.to_string());
    let json = std::fs::read_to_string(path)?;
    verify_genesis(&json)
}

/// Загружает regtest-генезис встроенной ноды: `UFC_REGTEST_GENESIS_PATH`
/// или `REGTEST_GENESIS_PATH`, со сверкой `EXPECTED_REGTEST_GENESIS_HASH`.
pub fn verify_startup_regtest_genesis() -> Result<Genesis, Error> {
    let path = std::env::var("UFC_REGTEST_GENESIS_PATH")
        .unwrap_or_else(|_| REGTEST_GENESIS_PATH.to_string());
    let json = std::fs::read_to_string(path)?;
    verify_regtest_genesis(&json)
}
