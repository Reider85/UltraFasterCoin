#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Детерминированный генезис и сверка хэша (UFC-012).
//! Изменение одного байта фикстуры ломает тест — это и есть цель.

use ufc_core::EXPECTED_GENESIS_HASH;
use ufc_node::{
    error::Error,
    genesis::{build_genesis, hash_of, verify_genesis},
};

const FIXTURE: &str = include_str!("../../../config/genesis.json");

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
    assert_eq!(genesis.allocations.len(), 2);
}
