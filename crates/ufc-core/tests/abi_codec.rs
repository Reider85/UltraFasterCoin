#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Golden-векторы и property-тесты канонической упаковки аргументов вызова (UFC-032).
//!
//! Изменение кодировки ломает golden-тест — это и есть его назначение.

use proptest::prelude::*;
use serde::Deserialize;
use std::fs;
use ufc_core::abi_codec::{
    decode_abi_call, encode_abi_call, verify_abi_selector, verify_abi_types, AbiCall,
    AbiCodecError, AbiType, AbiValue, MAX_ABI_ITEMS,
};

#[derive(Debug, Deserialize)]
struct Fixture {
    version: u32,
    calls: Vec<CallVector>,
}

#[derive(Debug, Deserialize)]
struct CallVector {
    name: String,
    selector_hex: String,
    hex: String,
}

fn fixture() -> Fixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/abi.json");
    let raw = fs::read_to_string(path).expect("golden fixture must be readable");
    serde_json::from_str(&raw).expect("golden fixture must be valid JSON")
}

type Vector = (&'static str, [u8; 4], Vec<AbiValue>, Vec<AbiType>);

fn vectors() -> Vec<Vector> {
    let mut u256 = [0u8; 32];
    u256[31] = 1;
    let mut i256 = [0u8; 32];
    i256[31] = 0xff;
    let mut address = [0u8; 32];
    address[0] = 0xaa;
    address[31] = 0xbb;
    vec![
        (
            "all_scalars",
            [0xde, 0xad, 0xbe, 0xef],
            vec![
                AbiValue::U256(u256),
                AbiValue::I256(i256),
                AbiValue::Bytes(vec![0xde, 0xad]),
                AbiValue::Bool(true),
                AbiValue::Address(address),
                AbiValue::String("ufc".to_owned()),
            ],
            vec![
                AbiType::U256,
                AbiType::I256,
                AbiType::Bytes,
                AbiType::Bool,
                AbiType::Address,
                AbiType::String,
            ],
        ),
        (
            "nested_array_and_fixed_map",
            [0x01, 0x02, 0x03, 0x04],
            vec![
                AbiValue::Array(vec![AbiValue::Bool(false), AbiValue::Bool(true)]),
                AbiValue::FixedMap(vec![(
                    AbiValue::U256(u256),
                    AbiValue::String("v".to_owned()),
                )]),
            ],
            vec![
                AbiType::Array(Box::new(AbiType::Bool)),
                AbiType::FixedMap(Box::new(AbiType::U256), Box::new(AbiType::String), 1),
            ],
        ),
    ]
}

#[test]
fn golden_abi_calls_are_byte_stable() {
    let fixture = fixture();
    assert_eq!(fixture.version, 1);
    assert!(!fixture.calls.is_empty());

    let vectors = vectors();
    assert_eq!(fixture.calls.len(), vectors.len());

    for (vector, (name, selector, args, types)) in fixture.calls.iter().zip(vectors) {
        assert_eq!(vector.name, name);
        assert_eq!(vector.selector_hex, hex::encode(selector));

        let bytes = hex::decode(&vector.hex).expect("golden hex must be valid");
        let decoded = decode_abi_call(&bytes).expect("golden call must decode");

        assert_eq!(
            encode_abi_call(&decoded.selector, &decoded.args),
            bytes,
            "decode→encode: {}",
            vector.name
        );
        assert_eq!(
            decode_abi_call(&encode_abi_call(&selector, &args)).expect("re-decode"),
            decoded,
            "encode→decode: {}",
            vector.name
        );
        assert_eq!(
            encode_abi_call(&selector, &args),
            bytes,
            "bytes: {}",
            vector.name
        );
        assert_eq!(decoded.selector, selector, "selector: {}", vector.name);
        verify_abi_selector(&decoded, &selector).expect("selector must match");
        verify_abi_types(&decoded, &types).expect("types must match");
    }
}

#[test]
fn malformed_calls_are_typed_rejects() {
    let call = AbiCall {
        selector: [1, 2, 3, 4],
        args: vec![AbiValue::Bool(true)],
    };
    let bytes = encode_abi_call(&call.selector, &call.args);

    let mut bad_version = bytes.clone();
    bad_version[1] = 0xff;
    assert_eq!(
        decode_abi_call(&bad_version),
        Err(AbiCodecError::InvalidVersion {
            found: 0xff01,
            expected: 1
        })
    );

    assert_eq!(
        decode_abi_call(&bytes[..bytes.len() - 1]),
        Err(AbiCodecError::UnexpectedEof {
            field: "abi.bool",
            need: 1,
            got: 0
        })
    );

    let mut bad_tag = bytes.clone();
    let tag_pos = bytes.len() - 2;
    bad_tag[tag_pos] = 0xff;
    assert_eq!(
        decode_abi_call(&bad_tag),
        Err(AbiCodecError::InvalidTag {
            field: "abi.arg.tag",
            tag: 0xff
        })
    );

    let mut bad_bool = bytes;
    bad_bool[tag_pos + 1] = 2;
    assert_eq!(
        decode_abi_call(&bad_bool),
        Err(AbiCodecError::InvalidBool { value: 2 })
    );

    let mut trailing = encode_abi_call(&[0; 4], &[]);
    trailing.push(0);
    assert_eq!(
        decode_abi_call(&trailing),
        Err(AbiCodecError::TrailingBytes { len: 1 })
    );

    let mut huge_count = encode_abi_call(&[0; 4], &[]);
    let count_pos = huge_count.len() - 4;
    huge_count[count_pos..count_pos + 4].copy_from_slice(&(MAX_ABI_ITEMS as u32 + 1).to_le_bytes());
    assert!(matches!(
        decode_abi_call(&huge_count),
        Err(AbiCodecError::LimitExceeded { .. })
    ));

    let types = vec![AbiType::Bytes];
    assert_eq!(
        verify_abi_types(&call, &types),
        Err(AbiCodecError::TypeMismatch {
            field: "abi.arg",
            expected: "bytes",
            found: "bool"
        })
    );
    assert_eq!(
        verify_abi_types(&call, &[]),
        Err(AbiCodecError::ArgumentCountMismatch {
            expected: 0,
            got: 1
        })
    );
    assert!(matches!(
        verify_abi_selector(&call, &[9, 9, 9, 9]),
        Err(AbiCodecError::SelectorMismatch { .. })
    ));
}

fn leaf() -> impl Strategy<Value = AbiValue> {
    prop_oneof![
        prop::collection::vec(any::<u8>(), 32..=32).prop_map(|bytes| {
            let mut value = [0u8; 32];
            value.copy_from_slice(&bytes);
            AbiValue::U256(value)
        }),
        prop::collection::vec(any::<u8>(), 32..=32).prop_map(|bytes| {
            let mut value = [0u8; 32];
            value.copy_from_slice(&bytes);
            AbiValue::I256(value)
        }),
        prop::collection::vec(any::<u8>(), 0..64).prop_map(AbiValue::Bytes),
        any::<bool>().prop_map(AbiValue::Bool),
        prop::collection::vec(any::<u8>(), 32..=32).prop_map(|bytes| {
            let mut value = [0u8; 32];
            value.copy_from_slice(&bytes);
            AbiValue::Address(value)
        }),
        any::<String>().prop_map(AbiValue::String),
    ]
}

fn value() -> impl Strategy<Value = AbiValue> {
    prop_oneof![
        leaf(),
        prop::collection::vec(leaf(), 0..8).prop_map(AbiValue::Array),
        prop::collection::vec((leaf(), leaf()), 0..8).prop_map(AbiValue::FixedMap),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn abi_call_roundtrip(selector in any::<[u8; 4]>(), args in prop::collection::vec(value(), 0..8)) {
        let bytes = encode_abi_call(&selector, &args);
        let decoded = decode_abi_call(&bytes).expect("canonical call must decode");
        prop_assert_eq!(decoded.selector, selector);
        prop_assert_eq!(&decoded.args, &args);
        prop_assert_eq!(encode_abi_call(&decoded.selector, &decoded.args), bytes);
    }
}
