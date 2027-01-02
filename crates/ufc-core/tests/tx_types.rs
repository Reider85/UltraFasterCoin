//! UFC-033/UFC-034: golden-векторы Stage 1 tx-типов и receipts (инварианты #2, #11, #13).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use proptest::prelude::*;
use serde::Deserialize;
use ufc_core::consensus_rules::{check_replay, check_tx_shape, ChainId, RulesError};
use ufc_core::serialize::{
    decode_receipt, encode_receipt, encode_transaction, receipt_hash, txid, Transaction,
    FORMAT_VERSION, MAX_CODE_LEN, MAX_PAYLOAD_LEN, TX_TYPE_BLOB, TX_TYPE_CALL, TX_TYPE_CREATE,
    TX_TYPE_STAKE_DEPOSIT, TX_TYPE_STAKE_WITHDRAW, TX_TYPE_TRANSFER,
};
use ufc_core::tx_types::{decode_tx_payload, encode_tx_payload, TxPayload, MIN_STAKE_BASE_UNITS};

#[derive(Debug, Deserialize)]
struct PayloadFixture {
    version: u32,
    payloads: Vec<PayloadVector>,
}

#[derive(Debug, Deserialize)]
struct PayloadVector {
    name: String,
    tx_type: u8,
    payload_hex: String,
    txid_hex: String,
}

#[derive(Debug, Deserialize)]
struct ReceiptFixture {
    version: u32,
    receipts: Vec<ReceiptVector>,
}

#[derive(Debug, Deserialize)]
struct ReceiptVector {
    name: String,
    hex: String,
    hash_hex: String,
}

fn load<T: serde::de::DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/tests/golden/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = fs::read_to_string(path).expect("golden fixture must be readable");
    serde_json::from_str(&raw).expect("golden fixture must be valid JSON")
}

fn envelope(tx_type: u8, payload: Vec<u8>) -> Transaction {
    Transaction {
        format_version: FORMAT_VERSION,
        chain_id: ChainId::Regtest.as_u16(),
        tx_type,
        sender_pubkey: vec![0x02; 33],
        nonce: 7,
        payload,
        signature: vec![0x00; 65],
    }
}

#[test]
fn golden_tx_payloads_are_byte_stable() {
    let fixture: PayloadFixture = load("tx_types.json");
    assert_eq!(fixture.version, 1);
    assert_eq!(fixture.payloads.len(), 6);

    for vector in &fixture.payloads {
        let bytes = hex::decode(&vector.payload_hex).expect("golden payload hex");
        let payload = decode_tx_payload(vector.tx_type, &bytes).expect("golden payload decodes");
        assert_eq!(payload.tag(), vector.tx_type, "tag: {}", vector.name);
        assert_eq!(
            encode_tx_payload(&payload),
            bytes,
            "roundtrip: {}",
            vector.name
        );

        let tx = envelope(vector.tx_type, bytes.clone());
        assert_eq!(
            hex::encode(txid(&encode_transaction(&tx))),
            vector.txid_hex,
            "txid: {}",
            vector.name
        );
        assert_eq!(
            check_tx_shape(&tx).expect("golden tx shape"),
            payload,
            "shape: {}",
            vector.name
        );
    }
}

#[test]
fn all_six_tx_types_have_distinct_tags() {
    let tags = [
        TX_TYPE_TRANSFER,
        TX_TYPE_CREATE,
        TX_TYPE_CALL,
        TX_TYPE_BLOB,
        TX_TYPE_STAKE_DEPOSIT,
        TX_TYPE_STAKE_WITHDRAW,
    ];
    let mut unique = tags.to_vec();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 6);
}

#[test]
fn payload_type_mismatch_and_unknown_tag_are_typed_errors() {
    let transfer = encode_tx_payload(&TxPayload::Transfer {
        to: [0x11; 32],
        amount: 100,
    });
    assert_eq!(
        decode_tx_payload(TX_TYPE_CREATE, &transfer),
        Err(ufc_core::serialize::SerializeError::PayloadTypeMismatch {
            envelope: TX_TYPE_CREATE,
            payload: TX_TYPE_TRANSFER,
        })
    );
    assert!(matches!(
        decode_tx_payload(0xfe, &transfer),
        Err(ufc_core::serialize::SerializeError::PayloadTypeMismatch { .. })
    ));

    let mut unknown = Vec::new();
    unknown.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    unknown.push(0xfe);
    assert_eq!(
        decode_tx_payload(0xfe, &unknown),
        Err(ufc_core::serialize::SerializeError::InvalidTxType { tag: 0xfe })
    );
}

#[test]
fn malformed_payloads_are_rejected_without_panic() {
    let transfer = encode_tx_payload(&TxPayload::Transfer {
        to: [0x11; 32],
        amount: 100,
    });
    assert!(decode_tx_payload(TX_TYPE_TRANSFER, &transfer[..10]).is_err());
    let mut trailing = transfer.clone();
    trailing.push(0);
    assert_eq!(
        decode_tx_payload(TX_TYPE_TRANSFER, &trailing),
        Err(ufc_core::serialize::SerializeError::TrailingBytes { len: 1 })
    );
    let mut wrong_version = transfer.clone();
    wrong_version[0] = 0;
    assert_eq!(
        decode_tx_payload(TX_TYPE_TRANSFER, &wrong_version),
        Err(ufc_core::serialize::SerializeError::InvalidVersion {
            found: 0,
            expected: FORMAT_VERSION,
        })
    );
}

#[test]
fn payload_size_limits_are_checked_before_allocation() {
    let too_big_code = TxPayload::Create {
        code: vec![0u8; MAX_CODE_LEN + 1],
    };
    assert!(matches!(
        decode_tx_payload(TX_TYPE_CREATE, &encode_tx_payload(&too_big_code)),
        Err(ufc_core::serialize::SerializeError::LimitExceeded { .. })
    ));
    let too_big_blob = TxPayload::Blob {
        data: vec![0u8; MAX_PAYLOAD_LEN + 1],
    };
    assert!(matches!(
        decode_tx_payload(TX_TYPE_BLOB, &encode_tx_payload(&too_big_blob)),
        Err(ufc_core::serialize::SerializeError::LimitExceeded { .. })
    ));
}

#[test]
fn shape_validation_rejects_zero_amount_below_min_stake_and_bad_chain() {
    let zero = envelope(
        TX_TYPE_TRANSFER,
        encode_tx_payload(&TxPayload::Transfer {
            to: [0x11; 32],
            amount: 0,
        }),
    );
    assert_eq!(
        check_tx_shape(&zero),
        Err(RulesError::ZeroAmount {
            tx_type: TX_TYPE_TRANSFER
        })
    );

    let small_stake = envelope(
        TX_TYPE_STAKE_DEPOSIT,
        encode_tx_payload(&TxPayload::StakeDeposit {
            validator: [0x33; 32],
            amount: MIN_STAKE_BASE_UNITS - 1,
        }),
    );
    assert_eq!(
        check_tx_shape(&small_stake),
        Err(RulesError::StakeBelowMinimum {
            amount: MIN_STAKE_BASE_UNITS - 1,
            min: MIN_STAKE_BASE_UNITS,
        })
    );

    let mut bad_chain = envelope(
        TX_TYPE_TRANSFER,
        encode_tx_payload(&TxPayload::Transfer {
            to: [0x11; 32],
            amount: 10,
        }),
    );
    bad_chain.chain_id = 99;
    assert_eq!(
        check_tx_shape(&bad_chain),
        Err(RulesError::InvalidChainId { chain_id: 99 })
    );
    assert_eq!(
        check_replay(&bad_chain, 7),
        Err(RulesError::InvalidChainId { chain_id: 99 })
    );
}

#[test]
fn signed_bytes_exclude_the_signature_field() {
    let tx = envelope(
        TX_TYPE_TRANSFER,
        encode_tx_payload(&TxPayload::Transfer {
            to: [0x11; 32],
            amount: 10,
        }),
    );
    let mut unsigned = tx.clone();
    unsigned.signature.clear();
    assert_eq!(
        ufc_core::serialize::signed_bytes(&tx),
        encode_transaction(&unsigned)
    );
    assert_ne!(
        ufc_core::serialize::signed_bytes(&tx),
        encode_transaction(&tx)
    );
}

#[test]
fn golden_receipts_are_byte_stable_and_immutable() {
    let fixture: ReceiptFixture = load("receipts.json");
    assert_eq!(fixture.version, 1);
    assert_eq!(fixture.receipts.len(), 3);

    for vector in &fixture.receipts {
        let bytes = hex::decode(&vector.hex).expect("golden receipt hex");
        let receipt = decode_receipt(&bytes).expect("golden receipt decodes");
        assert_eq!(
            encode_receipt(&receipt).expect("encode receipt"),
            bytes,
            "roundtrip: {}",
            vector.name
        );
        assert_eq!(
            hex::encode(receipt_hash(&receipt).expect("receipt hash")),
            vector.hash_hex,
            "hash: {}",
            vector.name
        );
        let clone = receipt.clone();
        assert_eq!(
            receipt_hash(&receipt).expect("receipt hash"),
            receipt_hash(&clone).expect("receipt hash")
        );
    }

    let mut mutated = decode_receipt(&hex::decode(&fixture.receipts[0].hex).unwrap()).unwrap();
    mutated.gas_used += 1;
    assert_ne!(
        hex::encode(receipt_hash(&mutated).expect("receipt hash")),
        fixture.receipts[0].hash_hex
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn payload_roundtrip_is_canonical(
        to in proptest::array::uniform32(any::<u8>()),
        amount in any::<u128>(),
        data in proptest::collection::vec(any::<u8>(), 0..64),
    ) {
        let cases = [
            TxPayload::Transfer { to, amount },
            TxPayload::Create { code: data.clone() },
            TxPayload::Blob { data: data.clone() },
            TxPayload::StakeDeposit { validator: to, amount },
            TxPayload::StakeWithdraw { validator: to, amount },
            TxPayload::Call { contract: to, input: data, gas_limit: amount as u64 },
        ];
        for payload in cases {
            let bytes = encode_tx_payload(&payload);
            let decoded = decode_tx_payload(payload.tag(), &bytes).expect("roundtrip");
            prop_assert_eq!(decoded, payload);
        }
    }
}
