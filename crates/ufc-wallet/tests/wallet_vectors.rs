#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Golden-векторы HD-деривации и bech32-адресов (UFC-010).

use serde::Deserialize;
use std::fs;
use ufc_wallet::{
    address::{decode_address, encode_address, AddressNetwork},
    crypto::public_key_bytes,
    hd::{derive_secret, parse_mnemonic},
};

#[derive(Debug, Deserialize)]
struct Fixture {
    mnemonic: String,
    derivations: Vec<Derivation>,
    addresses: Vec<AddressVector>,
}

#[derive(Debug, Deserialize)]
struct Derivation {
    path: String,
    secret_hex: String,
    pubkey_hex: String,
}

#[derive(Debug, Deserialize)]
struct AddressVector {
    chain_id: u16,
    pubkey_hex: String,
    address: String,
}

fn fixture() -> Fixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/wallet.json");
    let raw = fs::read_to_string(path).expect("wallet golden fixture must be readable");
    serde_json::from_str(&raw).expect("wallet golden fixture must be valid JSON")
}

#[test]
fn hd_derivation_matches_golden() {
    let fixture = fixture();
    let mnemonic = parse_mnemonic(&fixture.mnemonic).expect("golden mnemonic must be valid");

    for vector in &fixture.derivations {
        let secret = derive_secret(&mnemonic, &vector.path, "").expect("derive");
        assert_eq!(
            hex::encode(secret.secret_bytes()),
            vector.secret_hex,
            "secret: {}",
            vector.path
        );
        assert_eq!(
            hex::encode(public_key_bytes(&secret)),
            vector.pubkey_hex,
            "pubkey: {}",
            vector.path
        );
    }
}

#[test]
fn bech32_addresses_match_golden() {
    let fixture = fixture();

    for vector in &fixture.addresses {
        let network = AddressNetwork::from_chain_id(vector.chain_id).expect("chain_id");
        let pubkey = hex::decode(&vector.pubkey_hex).expect("pubkey hex");
        let encoded = encode_address(network, &pubkey).expect("encode");
        assert_eq!(
            encoded, vector.address,
            "address for chain {}",
            vector.chain_id
        );

        let (decoded_network, decoded_pubkey) = decode_address(&vector.address).expect("decode");
        assert_eq!(decoded_network, network);
        assert_eq!(decoded_pubkey, pubkey);
    }
}

#[test]
fn invalid_checksum_is_a_typed_error() {
    let fixture = fixture();
    let mut bad = fixture.addresses[0].address.clone();
    let last = bad.len() - 1;
    let replacement = if bad.as_bytes()[last] == b'q' {
        'p'
    } else {
        'q'
    };
    bad.replace_range(last..=last, &replacement.to_string());

    assert!(matches!(
        decode_address(&bad),
        Err(ufc_wallet::error::Error::Bech32Decode(_))
    ));
}
