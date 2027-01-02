#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Детерминированный генезис и сверка хэша (UFC-012, P1-13/BF-12).
//! Изменение одного байта фикстуры ломает тест — это и есть цель.

use ufc_core::{EXPECTED_GENESIS_HASH, EXPECTED_REGTEST_GENESIS_HASH};
use ufc_node::{
    error::Error,
    genesis::{
        build_genesis, hash_of, verify_genesis, verify_regtest_genesis,
        verify_startup_regtest_genesis,
    },
};

const FIXTURE: &str = include_str!("../../../config/genesis.json");
const REGTEST_FIXTURE: &str = include_str!("../../../config/genesis.regtest.json");

#[test]
fn fixture_hash_matches_expected_constant() {
    let genesis = build_genesis(FIXTURE).expect("fixture must build");
    assert_eq!(hash_of(&genesis), EXPECTED_GENESIS_HASH);
    assert!(verify_genesis(FIXTURE).is_ok());
}

#[test]
fn changing_one_byte_breaks_the_hash() {
    let mutated = FIXTURE.replace("600000000", "600000001");
    assert_ne!(mutated, FIXTURE);

    let genesis = build_genesis(&mutated).expect("mutated fixture must build");
    assert_ne!(hash_of(&genesis), EXPECTED_GENESIS_HASH);
    assert!(matches!(
        verify_genesis(&mutated),
        Err(Error::GenesisHashMismatch { .. })
    ));
}

#[test]
fn genesis_fixture_has_expected_testnet_parameters() {
    let genesis = verify_genesis(FIXTURE).expect("verify");
    assert_eq!(genesis.chain_id, 2);
    assert_eq!(genesis.tail_emission_bps, 60);
    assert_eq!(genesis.pre_mint_cap, 1_000_000_000);
    assert_eq!(genesis.epochs_per_year, 365);
    assert_eq!(genesis.min_relay_fee_base, 1);
    assert_eq!(genesis.allocations.len(), 2);
}

#[test]
fn regtest_fixture_hash_matches_expected_constant() {
    let genesis = build_genesis(REGTEST_FIXTURE).expect("regtest fixture must build");
    assert_eq!(hash_of(&genesis), EXPECTED_REGTEST_GENESIS_HASH);
    assert_eq!(
        verify_regtest_genesis(REGTEST_FIXTURE).expect("verify"),
        genesis
    );
}

#[test]
fn regtest_fixture_is_isolated_from_testnet_genesis() {
    let mutated = REGTEST_FIXTURE.replace("600000000", "600000001");
    assert_ne!(mutated, REGTEST_FIXTURE);
    assert!(matches!(
        verify_regtest_genesis(&mutated),
        Err(Error::GenesisHashMismatch { .. })
    ));
    assert!(matches!(
        verify_regtest_genesis(FIXTURE),
        Err(Error::GenesisHashMismatch { .. })
    ));
}

#[test]
fn regtest_fixture_has_expected_regtest_parameters() {
    let genesis = verify_regtest_genesis(REGTEST_FIXTURE).expect("verify");
    assert_eq!(genesis.chain_id, 3);
    assert_eq!(genesis.tail_emission_bps, 60);
    assert_eq!(genesis.pre_mint_cap, 1_000_000_000);
    assert_eq!(genesis.epochs_per_year, 365);
    assert_eq!(genesis.min_relay_fee_base, 1);
    assert_eq!(genesis.allocations.len(), 2);
    assert!(genesis
        .allocations
        .iter()
        .all(|allocation| String::from_utf8_lossy(&allocation.address).starts_with("rufc1")));
}

#[test]
fn startup_regtest_genesis_loader_verifies_only_regtest_fixture() {
    let regtest_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../config/genesis.regtest.json"
    );
    std::env::set_var("UFC_REGTEST_GENESIS_PATH", regtest_path);
    let genesis = verify_startup_regtest_genesis().expect("regtest startup fixture");
    assert_eq!(genesis.chain_id, 3);
    assert_eq!(hash_of(&genesis), EXPECTED_REGTEST_GENESIS_HASH);

    let testnet_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config/genesis.json");
    std::env::set_var("UFC_REGTEST_GENESIS_PATH", testnet_path);
    assert!(matches!(
        verify_startup_regtest_genesis(),
        Err(Error::GenesisHashMismatch { .. })
    ));
    std::env::remove_var("UFC_REGTEST_GENESIS_PATH");
}
