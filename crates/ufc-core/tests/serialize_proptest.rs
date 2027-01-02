#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Property-тесты канонической сериализации (UFC-007): roundtrip,
//! каноничность, детерминированный reject битых входов без паник.

use proptest::prelude::*;
use ufc_core::serialize::{
    decode_genesis, decode_transaction, encode_genesis, encode_transaction, Genesis,
    SerializeError, Transaction, FORMAT_VERSION, MAX_ALLOCATIONS, MAX_PUBKEY_LEN,
};

fn arb_u128() -> impl Strategy<Value = u128> {
    (any::<u64>(), any::<u64>()).prop_map(|(hi, lo)| (u128::from(hi) << 64) | u128::from(lo))
}

fn arb_transaction() -> impl Strategy<Value = Transaction> {
    (
        prop::collection::vec(any::<u8>(), 0..=32),
        any::<u16>(),
        any::<u8>(),
        any::<u64>(),
        prop::collection::vec(any::<u8>(), 0..=64),
        prop::collection::vec(any::<u8>(), 0..=64),
    )
        .prop_map(
            |(pubkey, chain_id, tx_type, nonce, payload, signature)| Transaction {
                format_version: FORMAT_VERSION,
                chain_id,
                tx_type,
                sender_pubkey: pubkey,
                nonce,
                payload,
                signature,
            },
        )
}

fn arb_genesis() -> impl Strategy<Value = Genesis> {
    (
        any::<u16>(),
        prop::collection::vec(
            (prop::collection::vec(any::<u8>(), 0..=16), arb_u128()),
            0..=8,
        ),
        arb_u128(),
        any::<u16>(),
        any::<u64>(),
        arb_u128(),
    )
        .prop_map(
            |(
                chain_id,
                allocations,
                pre_mint_cap,
                tail_emission_bps,
                epochs_per_year,
                min_relay_fee_base,
            )| Genesis {
                format_version: FORMAT_VERSION,
                chain_id,
                allocations: allocations
                    .into_iter()
                    .map(|(address, amount)| ufc_core::serialize::Allocation { address, amount })
                    .collect(),
                pre_mint_cap,
                tail_emission_bps,
                epochs_per_year,
                min_relay_fee_base,
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn transaction_roundtrip(tx in arb_transaction()) {
        let bytes = encode_transaction(&tx);
        let decoded = decode_transaction(&bytes).expect("own encoding must decode");
        prop_assert_eq!(&decoded, &tx);
        let reencoded = encode_transaction(&decoded);
        prop_assert_eq!(reencoded, bytes);
    }

    #[test]
    fn genesis_roundtrip(genesis in arb_genesis()) {
        let bytes = encode_genesis(&genesis);
        let decoded = decode_genesis(&bytes).expect("own encoding must decode");
        prop_assert_eq!(&decoded, &genesis);
        let reencoded = encode_genesis(&decoded);
        prop_assert_eq!(reencoded, bytes);
    }

    #[test]
    fn arbitrary_bytes_are_canonical(raw in prop::collection::vec(any::<u8>(), 0..=128)) {
        if let Ok(tx) = decode_transaction(&raw) {
            let reencoded = encode_transaction(&tx);
            prop_assert_eq!(reencoded, raw.clone());
        }
        if let Ok(genesis) = decode_genesis(&raw) {
            let reencoded = encode_genesis(&genesis);
            prop_assert_eq!(reencoded, raw);
        }
    }

    #[test]
    fn invalid_version_is_rejected(tx in arb_transaction(), bad in any::<u16>().prop_filter("v1", |v| *v != 1)) {
        let mut bytes = encode_transaction(&tx);
        bytes[0..2].copy_from_slice(&bad.to_le_bytes());
        let rejected = matches!(decode_transaction(&bytes), Err(SerializeError::InvalidVersion { .. }));
        prop_assert!(rejected);
    }

    #[test]
    fn truncated_transaction_is_rejected(tx in arb_transaction(), cut in 0usize..24) {
        let bytes = encode_transaction(&tx);
        prop_assert!(bytes.len() > cut);
        prop_assert!(decode_transaction(&bytes[..cut]).is_err());
    }

    #[test]
    fn arbitrary_input_never_panics(raw in prop::collection::vec(any::<u8>(), 0..=256)) {
        let _ = decode_transaction(&raw);
        let _ = decode_genesis(&raw);
    }
}

#[test]
fn oversize_lengths_are_rejected_before_allocation() {
    let mut tx_bytes = vec![1, 0, 2, 0, 0];
    tx_bytes.extend_from_slice(&(MAX_PUBKEY_LEN as u32 + 1).to_le_bytes());
    assert!(matches!(
        decode_transaction(&tx_bytes),
        Err(SerializeError::LimitExceeded {
            field: "sender_pubkey",
            ..
        })
    ));

    let mut genesis_bytes = vec![1, 0, 2, 0];
    genesis_bytes.extend_from_slice(&(MAX_ALLOCATIONS as u32 + 1).to_le_bytes());
    assert!(matches!(
        decode_genesis(&genesis_bytes),
        Err(SerializeError::LimitExceeded {
            field: "allocations.len",
            ..
        })
    ));
}
