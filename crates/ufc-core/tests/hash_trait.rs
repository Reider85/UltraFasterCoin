//! BF-23 / ADR-0008 Amendment 1: все 256-битные consensus-дайджесты идут
//! через `StateHasher`; L1-идентификаторы остаются `Blake3Hasher` даже при
//! альтернативном хэшере дерева состояния rollup-пути.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use ufc_core::serialize::{
    encode_receipt, genesis_hash, receipt_hash, txid, Receipt, FORMAT_VERSION,
};
use ufc_core::state::{Account, Blake3Hasher, Block, State, StateHasher, StateOp, EMPTY_HASH};
use ufc_core::tx_types::account_key;

/// Независимый вектор BLAKE3("abc") (ADR-0006).
const BLAKE3_ABC: [u8; 32] = [
    0x64, 0x37, 0xb3, 0xac, 0x38, 0x46, 0x51, 0x33, 0xff, 0xb6, 0x3b, 0x75, 0x27, 0x3a, 0x8d, 0xb5,
    0x48, 0xc5, 0x58, 0x46, 0x5d, 0x79, 0xdb, 0x03, 0xfd, 0x35, 0x9c, 0x6c, 0xd5, 0xbd, 0x9d, 0x85,
];

#[test]
fn l1_identifiers_go_through_hash_trait_and_stay_blake3() {
    assert_eq!(<Blake3Hasher as StateHasher>::hash(b"abc"), BLAKE3_ABC);
    assert_eq!(txid(b"abc"), BLAKE3_ABC);
    assert_eq!(genesis_hash(b"abc"), BLAKE3_ABC);
    assert_eq!(account_key(b"abc"), BLAKE3_ABC);

    let receipt = Receipt {
        status: 1,
        gas_used: 42,
        logs: vec![vec![0xaa, 0xbb]],
    };
    let canonical = encode_receipt(&receipt).unwrap();
    let expected = <Blake3Hasher as StateHasher>::hash(&canonical);
    assert_eq!(receipt_hash(&receipt).unwrap(), expected);
    assert_eq!(txid(&canonical), expected);
}

/// Имитация Poseidon-амendment для rollup-дерева: альтернативный `StateHasher`
/// меняет корень SMT, но не затрагивает L1-идентификаторы.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct RollupHasher;

impl StateHasher for RollupHasher {
    fn hash(bytes: &[u8]) -> [u8; 32] {
        let mut digest = <Blake3Hasher as StateHasher>::hash(bytes);
        digest[0] ^= 0xff;
        digest
    }
}

#[test]
fn alternative_state_hasher_does_not_change_l1_identifiers() {
    let address = [0x11; 32];
    let account = Account {
        nonce: 1,
        balance: 100,
        code_hash: [0x22; 32],
        storage_root: EMPTY_HASH,
    };
    let block = Block {
        format_version: FORMAT_VERSION,
        state_root: EMPTY_HASH,
        ops: vec![StateOp::Account {
            address,
            old: None,
            new: Some(account),
        }],
        receipts: Vec::new(),
    };

    let l1_root = State::<Blake3Hasher>::empty().root_after(&block).unwrap();
    let rollup_root = State::<RollupHasher>::empty().root_after(&block).unwrap();
    assert_ne!(l1_root, rollup_root);

    let canonical = b"canonical tx bytes";
    let expected = <Blake3Hasher as StateHasher>::hash(canonical);
    assert_eq!(txid(canonical), expected);
    assert_eq!(genesis_hash(canonical), expected);
    assert_eq!(account_key(canonical), expected);
    assert_ne!(RollupHasher::hash(canonical), expected);
}
