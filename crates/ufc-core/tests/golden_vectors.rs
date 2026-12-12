#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Golden-векторы канонической сериализации (UFC-007).
//!
//! Изменение кодировки ломает этот тест — это и есть цель.

use serde::Deserialize;
use std::fs;
use ufc_core::serialize::{
    decode_genesis, decode_transaction, encode_genesis, encode_transaction, genesis_hash, txid,
};

#[derive(Debug, Deserialize)]
struct Fixture {
    version: u32,
    transactions: Vec<TxVector>,
    geneses: Vec<GenesisVector>,
}

#[derive(Debug, Deserialize)]
struct TxVector {
    name: String,
    hex: String,
    txid_hex: String,
}

#[derive(Debug, Deserialize)]
struct GenesisVector {
    name: String,
    hex: String,
    hash_hex: String,
}

fn fixture() -> Fixture {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/golden/serialization.json"
    );
    let raw = fs::read_to_string(path).expect("golden fixture must be readable");
    serde_json::from_str(&raw).expect("golden fixture must be valid JSON")
}

#[test]
fn golden_transactions_are_byte_stable() {
    let fixture = fixture();
    assert_eq!(fixture.version, 1);
    assert!(!fixture.transactions.is_empty());

    for vector in &fixture.transactions {
        let bytes = hex::decode(&vector.hex).expect("golden hex must be valid");
        let decoded = decode_transaction(&bytes).expect("golden tx must decode");

        assert_eq!(
            encode_transaction(&decoded),
            bytes,
            "decode→encode: {}",
            vector.name
        );
        assert_eq!(
            decode_transaction(&encode_transaction(&decoded)).expect("re-decode"),
            decoded,
            "encode→decode: {}",
            vector.name
        );
        assert_eq!(
            hex::encode(txid(&bytes)),
            vector.txid_hex,
            "txid: {}",
            vector.name
        );
    }
}

#[test]
fn golden_geneses_are_byte_stable() {
    let fixture = fixture();
    assert!(!fixture.geneses.is_empty());

    for vector in &fixture.geneses {
        let bytes = hex::decode(&vector.hex).expect("golden hex must be valid");
        let decoded = decode_genesis(&bytes).expect("golden genesis must decode");

        assert_eq!(
            encode_genesis(&decoded),
            bytes,
            "decode→encode: {}",
            vector.name
        );
        assert_eq!(
            decode_genesis(&encode_genesis(&decoded)).expect("re-decode"),
            decoded,
            "encode→decode: {}",
            vector.name
        );
        assert_eq!(
            hex::encode(genesis_hash(&bytes)),
            vector.hash_hex,
            "hash: {}",
            vector.name
        );
    }
}
