#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Property- и golden-тесты SMT/состояния (UFC-025, ADR-0008).

use proptest::prelude::*;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use ufc_core::serialize::{
    decode_node, encode_account, encode_node, AccountWire, NodeWire, SerializeError,
    FORMAT_VERSION, MAX_NODE_VALUE_LEN,
};
use ufc_core::state::{
    Account, Blake3Hasher, Block, Key, State, StateError, StateOp, Value, EMPTY_HASH,
};

type TestState = State<Blake3Hasher>;

#[derive(Clone, Debug)]
enum Change {
    Account(Key, Option<Account>),
    Storage(Key, Key, Option<Value>),
}

fn arb_key() -> impl Strategy<Value = Key> {
    prop::array::uniform32(any::<u8>())
}

fn arb_value() -> impl Strategy<Value = Value> {
    prop::array::uniform32(any::<u8>())
}

fn arb_account() -> impl Strategy<Value = Account> {
    (any::<u64>(), any::<u128>(), arb_key(), arb_key()).prop_map(
        |(nonce, balance, code_hash, storage_root)| AccountWire {
            nonce,
            balance,
            code_hash,
            storage_root,
        },
    )
}

fn arb_change() -> impl Strategy<Value = Change> {
    prop_oneof![
        (arb_key(), prop::option::of(arb_account()))
            .prop_map(|(address, account)| Change::Account(address, account)),
        (arb_key(), arb_key(), prop::option::of(arb_value()))
            .prop_map(|(address, slot, value)| Change::Storage(address, slot, value)),
    ]
}

/// Строит блок с последовательно вычисленными `old`-значениями: каждый op
/// видит состояние после всех предыдущих ops в этом же блоке (BF-01/BF-18).
fn block_from(pre: &TestState, changes: &[Change]) -> Block {
    let mut cursor = pre.clone();
    let mut ops: Vec<StateOp> = Vec::with_capacity(changes.len());
    for change in changes {
        let op = match change {
            Change::Account(address, new) => StateOp::Account {
                address: *address,
                old: cursor.account(address),
                new: new.clone(),
            },
            Change::Storage(address, slot, new) => StateOp::Storage {
                address: *address,
                slot: *slot,
                old: cursor.storage(address, slot),
                new: *new,
            },
        };
        let probe = cursor
            .apply_block(&Block {
                format_version: FORMAT_VERSION,
                state_root: EMPTY_HASH,
                ops: vec![op.clone()],
                receipts: Vec::new(),
            })
            .expect("probe apply must succeed");
        cursor = probe.state;
        ops.push(op);
    }
    let probe = pre
        .apply_block(&Block {
            format_version: FORMAT_VERSION,
            state_root: EMPTY_HASH,
            ops: ops.clone(),
            receipts: Vec::new(),
        })
        .expect("probe apply must succeed");
    Block {
        format_version: FORMAT_VERSION,
        state_root: probe.state_root,
        ops,
        receipts: Vec::new(),
    }
}

/// Генератор ops на малом пуле ключей, чтобы гарантировать повторные обращения
/// к одному и тому же аккаунту/слоту внутри блока (BF-18).
fn arb_change_from_keys(addresses: [Key; 2], slots: [Key; 2]) -> impl Strategy<Value = Change> {
    (
        prop::sample::select(addresses.to_vec()),
        prop::sample::select(slots.to_vec()),
        any::<u8>(),
        arb_account(),
        arb_value(),
    )
        .prop_map(move |(address, slot, tag, account, value)| match tag % 6 {
            0 | 1 => Change::Account(address, Some(account)),
            2 => Change::Account(address, None),
            3 | 4 => Change::Storage(address, slot, Some(value)),
            _ => Change::Storage(address, slot, None),
        })
}

fn arb_repeated_changes() -> impl Strategy<Value = Vec<Change>> {
    (
        prop::array::uniform2(arb_key()),
        prop::array::uniform2(arb_key()),
    )
        .prop_flat_map(|(addresses, slots)| {
            prop::collection::vec(arb_change_from_keys(addresses, slots), 2..=5)
        })
}

#[test]
fn unapply_restores_original_value_after_repeated_ops() {
    let address = [0xAAu8; 32];
    let slot = [0xBBu8; 32];
    let (a, b, c) = ([0x01u8; 32], [0x02u8; 32], [0x03u8; 32]);
    let account = |balance| AccountWire {
        nonce: 1,
        balance,
        code_hash: EMPTY_HASH,
        storage_root: EMPTY_HASH,
    };
    let changes = vec![
        Change::Storage(address, slot, Some(a)),
        Change::Storage(address, slot, Some(b)),
        Change::Storage(address, slot, Some(c)),
        Change::Account(address, Some(account(10))),
        Change::Account(address, Some(account(20))),
        Change::Account(address, None),
    ];
    let pre = TestState::empty();
    let block = block_from(&pre, &changes);
    let post = pre.apply_block(&block).expect("apply");

    let restored = post.state.unapply_block(&block).expect("unapply");
    assert_eq!(restored, pre);
    assert_eq!(restored.root(), pre.root());
    assert_eq!(restored.storage(&address, &slot), None);
    assert_eq!(restored.account(&address), None);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn apply_unapply_restores_pre_state(
        seed in prop::collection::vec(arb_change(), 0..=6),
        changes in prop::collection::vec(arb_change(), 0..=8),
    ) {
        let empty = TestState::empty();
        let pre = empty
            .apply_block(&block_from(&empty, &seed))
            .expect("seed apply")
            .state;
        let block = block_from(&pre, &changes);
        let result = pre.apply_block(&block).expect("apply");

        prop_assert_eq!(result.state_root, block.state_root);
        prop_assert_eq!(pre.root_after(&block).expect("root_after"), block.state_root);

        let restored = result.state.unapply_block(&block).expect("unapply");
        prop_assert_eq!(restored.root(), pre.root());
        prop_assert_eq!(restored, pre);
    }

    #[test]
    fn apply_unapply_restores_pre_state_with_repeated_keys(
        seed in prop::collection::vec(arb_change(), 0..=4),
        changes in arb_repeated_changes(),
    ) {
        let empty = TestState::empty();
        let pre = empty
            .apply_block(&block_from(&empty, &seed))
            .expect("seed apply")
            .state;
        let block = block_from(&pre, &changes);
        let result = pre.apply_block(&block).expect("apply");

        prop_assert_eq!(result.state_root, block.state_root);
        prop_assert_eq!(pre.root_after(&block).expect("root_after"), block.state_root);

        let restored = result.state.unapply_block(&block).expect("unapply");
        prop_assert_eq!(restored.root(), pre.root());
        prop_assert_eq!(restored, pre);
    }

    #[test]
    fn root_depends_only_on_final_pairs(
        keys in prop::collection::vec(arb_key(), 0..=7),
        values in prop::collection::vec(arb_value(), 0..=7),
    ) {
        let unique: Vec<Key> = keys.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
        let count = unique.len().min(values.len());
        let address = [0x55u8; 32];
        let forward: Vec<Change> = unique[..count]
            .iter()
            .zip(values[..count].iter())
            .map(|(slot, value)| Change::Storage(address, *slot, Some(*value)))
            .collect();
        let reverse: Vec<Change> = forward.iter().rev().cloned().collect();

        let empty = TestState::empty();
        let first = empty
            .apply_block(&block_from(&empty, &forward))
            .expect("forward apply")
            .state_root;
        let second = empty
            .apply_block(&block_from(&empty, &reverse))
            .expect("reverse apply")
            .state_root;
        prop_assert_eq!(first, second);
    }

    #[test]
    fn subtree_root_is_account_storage_root(
        address in arb_key(),
        slot in arb_key(),
        value in arb_value(),
    ) {
        let empty = TestState::empty();
        let account = AccountWire {
            nonce: 1,
            balance: 100,
            code_hash: [0x01u8; 32],
            storage_root: EMPTY_HASH,
        };
        let seed = vec![Change::Account(address, Some(account))];
        let pre = empty
            .apply_block(&block_from(&empty, &seed))
            .expect("seed apply")
            .state;
        let write = vec![Change::Storage(address, slot, Some(value))];
        let post = pre
            .apply_block(&block_from(&pre, &write))
            .expect("storage apply")
            .state;
        let account_after = post.account(&address).expect("account survives");
        prop_assert_ne!(account_after.storage_root, EMPTY_HASH);
        prop_assert_eq!(post.storage(&address, &slot), Some(value));
        let mut expected_tree = ufc_core::state::Smt::<Blake3Hasher>::empty();
        expected_tree.set(slot, value);
        prop_assert_eq!(account_after.storage_root, expected_tree.root());
    }
}

#[derive(Debug, Deserialize)]
struct Fixture {
    version: u32,
    empty_root_hex: String,
    nodes: Vec<NodeVector>,
}

#[derive(Debug, Deserialize)]
struct NodeVector {
    name: String,
    key_hex: Option<String>,
    value_hex: Option<String>,
    left_hex: Option<String>,
    right_hex: Option<String>,
    encoded_hex: String,
}

fn array32(hex_value: &str) -> [u8; 32] {
    let bytes = hex::decode(hex_value).expect("32-byte hex");
    let array: [u8; 32] = bytes.try_into().expect("exact 32 bytes");
    array
}

#[test]
fn smt_golden_vectors_are_byte_stable() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/smt.json");
    let raw = fs::read_to_string(path).expect("golden fixture readable");
    let fixture: Fixture = serde_json::from_str(&raw).expect("golden fixture valid");

    assert_eq!(fixture.version, 1);
    assert_eq!(fixture.empty_root_hex, hex::encode(EMPTY_HASH));

    for vector in &fixture.nodes {
        let expected = hex::decode(&vector.encoded_hex).expect("encoded hex valid");
        let node = match vector.name.as_str() {
            "leaf" => NodeWire::Leaf {
                key: array32(vector.key_hex.as_ref().expect("key hex")),
                value: hex::decode(vector.value_hex.as_ref().expect("value hex"))
                    .expect("value hex valid"),
            },
            "branch" => NodeWire::Branch {
                left: array32(vector.left_hex.as_ref().expect("left hex")),
                right: array32(vector.right_hex.as_ref().expect("right hex")),
            },
            other => panic!("unknown golden node: {other}"),
        };
        assert_eq!(encode_node(&node), expected, "encode: {}", vector.name);
        assert_eq!(
            decode_node(&expected).expect("decode"),
            node,
            "decode: {}",
            vector.name
        );
    }
}

#[test]
fn account_sized_leaf_roundtrips_and_oversize_is_rejected() {
    let account = AccountWire {
        nonce: 7,
        balance: 1000,
        code_hash: [0x01u8; 32],
        storage_root: [0x02u8; 32],
    };
    let node = NodeWire::Leaf {
        key: [0x11u8; 32],
        value: encode_account(&account),
    };
    let encoded = encode_node(&node);
    assert_eq!(decode_node(&encoded).expect("account leaf decodes"), node);

    let oversized = NodeWire::Leaf {
        key: [0x11u8; 32],
        value: vec![0x22u8; MAX_NODE_VALUE_LEN + 1],
    };
    assert!(matches!(
        decode_node(&encode_node(&oversized)),
        Err(SerializeError::LimitExceeded {
            field: "node.value",
            ..
        })
    ));
}

#[test]
fn broken_node_is_rejected_without_panic() {
    let leaf = NodeWire::Leaf {
        key: [0x11u8; 32],
        value: vec![0x22u8; 32],
    };
    let mut bytes = encode_node(&leaf);
    bytes[2] = 0x07;
    assert!(matches!(
        decode_node(&bytes),
        Err(SerializeError::InvalidTag {
            field: "node.tag",
            tag: 7
        })
    ));
    assert!(decode_node(&bytes[..bytes.len() - 1]).is_err());
}

#[test]
fn unapply_rejects_wrong_root() {
    let block = Block {
        format_version: FORMAT_VERSION,
        state_root: [0xffu8; 32],
        ops: Vec::new(),
        receipts: Vec::new(),
    };
    assert_eq!(
        TestState::empty().unapply_block(&block),
        Err(StateError::RootMismatch {
            expected: [0xffu8; 32],
            actual: EMPTY_HASH,
        })
    );
}
