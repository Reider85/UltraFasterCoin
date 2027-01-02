#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Тесты witness v2 и stateless-верификации (UFC-026, UFC-027, ADR-0008).

use proptest::prelude::*;
use serde::Deserialize;
use std::fs;
use ufc_core::error::Error;
use ufc_core::serialize::{
    decode_receipt, encode_receipt, CodePreimageWire, Receipt, FORMAT_VERSION,
    RECEIPT_STATUS_SUCCESS,
};
use ufc_core::state::{
    Account, Blake3Hasher, Block, Key, State, StateError, StateHasher, StateOp, Value, EMPTY_HASH,
};
use ufc_core::witness::{
    build_witness, prove_storage, verify_block_stateless, verify_code_preimages, verify_gas_stub,
    verify_storage_proof, vm_call_executor_stub, StorageKey, Witness, WitnessError,
};

const SENDER: Key = [0x11u8; 32];
const CONTRACT: Key = [0x22u8; 32];
const RECIPIENT: Key = [0x33u8; 32];
const SLOT: Key = [0x44u8; 32];
const OLD_VALUE: Value = [0x55u8; 32];
const NEW_VALUE: Value = [0x66u8; 32];

fn account(nonce: u64, balance: u128, code_hash: Key) -> Account {
    Account {
        nonce,
        balance,
        code_hash,
        storage_root: EMPTY_HASH,
    }
}

struct Scenario<H: StateHasher> {
    pre: State<H>,
    block: Block,
    code: Vec<u8>,
    code_hash: Key,
}

fn scenario<H: StateHasher>() -> Scenario<H> {
    let code = b"\0asm\x01\0\0\0".to_vec();
    let code_hash = H::hash(&code);
    let seed_ops = vec![
        StateOp::Account {
            address: SENDER,
            old: None,
            new: Some(account(1, 1000, EMPTY_HASH)),
        },
        StateOp::Account {
            address: CONTRACT,
            old: None,
            new: Some(account(0, 0, code_hash)),
        },
        StateOp::Storage {
            address: CONTRACT,
            slot: SLOT,
            old: None,
            new: Some(OLD_VALUE),
        },
    ];
    let empty = State::<H>::empty();
    let probe = empty
        .apply_block(&Block {
            format_version: FORMAT_VERSION,
            state_root: EMPTY_HASH,
            ops: seed_ops.clone(),
            receipts: Vec::new(),
        })
        .expect("seed probe");
    let seed = Block {
        format_version: FORMAT_VERSION,
        state_root: probe.state_root,
        ops: seed_ops,
        receipts: Vec::new(),
    };
    let pre = empty.apply_block(&seed).expect("seed apply").state;

    let ops = vec![
        StateOp::Account {
            address: SENDER,
            old: Some(account(1, 1000, EMPTY_HASH)),
            new: Some(account(2, 900, EMPTY_HASH)),
        },
        StateOp::Account {
            address: RECIPIENT,
            old: None,
            new: Some(account(0, 100, EMPTY_HASH)),
        },
        StateOp::Storage {
            address: CONTRACT,
            slot: SLOT,
            old: Some(OLD_VALUE),
            new: Some(NEW_VALUE),
        },
    ];
    let receipts = vec![
        Receipt {
            status: RECEIPT_STATUS_SUCCESS,
            gas_used: 21_000,
            logs: vec![b"transfer".to_vec()],
        },
        Receipt {
            status: RECEIPT_STATUS_SUCCESS,
            gas_used: 50_000,
            logs: vec![vec![0x01, 0x02]],
        },
    ];
    let probe = pre
        .apply_block(&Block {
            format_version: FORMAT_VERSION,
            state_root: EMPTY_HASH,
            ops: ops.clone(),
            receipts: receipts.clone(),
        })
        .expect("block probe");
    let block = Block {
        format_version: FORMAT_VERSION,
        state_root: probe.state_root,
        ops,
        receipts,
    };
    Scenario {
        pre,
        block,
        code,
        code_hash,
    }
}

fn witness_for<H: StateHasher>(scenario: &Scenario<H>) -> Witness {
    build_witness::<H>(
        &scenario.pre,
        &scenario.block,
        &[CodePreimageWire {
            code_hash: scenario.code_hash,
            code: scenario.code.clone(),
        }],
    )
    .expect("witness")
}

#[derive(Debug, Clone, Copy)]
struct TestHasher;

impl StateHasher for TestHasher {
    fn hash(bytes: &[u8]) -> Key {
        let mut out = [0xa5u8; 32];
        for (index, byte) in bytes.iter().enumerate() {
            let slot = index % 32;
            out[slot] = out[slot]
                .rotate_left(1)
                .wrapping_add(byte.wrapping_mul(31))
                .wrapping_add(0x9e);
        }
        out
    }
}

#[test]
fn light_client_verifies_transfer_and_contract_call() {
    let scenario = scenario::<Blake3Hasher>();
    let witness = witness_for(&scenario);
    let result =
        verify_block_stateless::<Blake3Hasher>(&scenario.block, &witness, scenario.pre.root())
            .expect("stateless verify");
    assert_eq!(result.state_root, scenario.block.state_root);
    assert_eq!(result.receipts, scenario.block.receipts);

    let values = verify_storage_proof::<Blake3Hasher>(
        scenario.pre.root(),
        &witness.storage,
        &[StorageKey {
            address: CONTRACT,
            slot: SLOT,
        }],
    )
    .expect("storage proof");
    assert_eq!(
        values.get(&StorageKey {
            address: CONTRACT,
            slot: SLOT,
        }),
        Some(&Some(OLD_VALUE))
    );

    let preimages = verify_code_preimages::<Blake3Hasher>(&witness).expect("code preimages");
    assert_eq!(
        preimages.get(&scenario.code_hash),
        Some(&scenario.code.as_slice())
    );
}

#[test]
fn missing_proof_nodes_are_typed_rejects() {
    let scenario = scenario::<Blake3Hasher>();
    let witness = witness_for(&scenario);
    let mut wire = witness.to_wire();
    wire.storage.account_nodes.clear();
    let broken = Witness::from_wire(wire).expect("wire valid");
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&scenario.block, &broken, scenario.pre.root()),
        Err(WitnessError::MissingNode { .. })
    ));

    let witness = witness_for(&scenario);
    let mut wire = witness.to_wire();
    wire.storage.storage_nodes.clear();
    let broken = Witness::from_wire(wire).expect("wire valid");
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&scenario.block, &broken, scenario.pre.root()),
        Err(WitnessError::MissingNode { .. })
    ));
}

#[test]
fn foreign_or_missing_code_is_typed_reject() {
    let scenario = scenario::<Blake3Hasher>();
    let witness = witness_for(&scenario);
    let mut witness = witness;
    witness.code_preimages[0].code = b"foreign code".to_vec();
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&scenario.block, &witness, scenario.pre.root()),
        Err(WitnessError::CodeHashMismatch { .. })
    ));

    let witness = witness_for(&scenario);
    let mut witness = witness;
    witness.code_preimages.clear();
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&scenario.block, &witness, scenario.pre.root()),
        Err(WitnessError::MissingCodePreimage { .. })
    ));
}

fn block_with_ops<H: StateHasher>(pre: &State<H>, ops: Vec<StateOp>) -> Block {
    let state_root = pre
        .apply_block(&Block {
            format_version: FORMAT_VERSION,
            state_root: EMPTY_HASH,
            ops: ops.clone(),
            receipts: Vec::new(),
        })
        .expect("block probe")
        .state_root;
    Block {
        format_version: FORMAT_VERSION,
        state_root,
        ops,
        receipts: Vec::new(),
    }
}

fn preimage<H: StateHasher>(code: &[u8]) -> CodePreimageWire {
    CodePreimageWire {
        code_hash: H::hash(code),
        code: code.to_vec(),
    }
}

#[test]
fn create_contract_requires_code_preimage() {
    // BF-04: контракт, созданный самим блоком, не входит в verified.accounts
    // (пре-стейт), но его код обязан быть в witness для stateless-проверки.
    let code = b"\0asm\x01\0\0\0".to_vec();
    let code_hash = Blake3Hasher::hash(&code);
    let pre = State::<Blake3Hasher>::empty();
    let block = block_with_ops(
        &pre,
        vec![StateOp::Account {
            address: CONTRACT,
            old: None,
            new: Some(account(0, 0, code_hash)),
        }],
    );

    let witness = build_witness::<Blake3Hasher>(&pre, &block, &[]).expect("witness");
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&block, &witness, pre.root()),
        Err(WitnessError::MissingCodePreimage { hash }) if hash == code_hash
    ));

    // Преимаж другого (сам по себе валидного) кода не покрывает новый code_hash.
    let foreign = preimage::<Blake3Hasher>(b"other code");
    let witness = build_witness::<Blake3Hasher>(&pre, &block, &[foreign]).expect("witness");
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&block, &witness, pre.root()),
        Err(WitnessError::MissingCodePreimage { hash }) if hash == code_hash
    ));

    let witness = build_witness::<Blake3Hasher>(&pre, &block, &[preimage::<Blake3Hasher>(&code)])
        .expect("witness");
    let result =
        verify_block_stateless::<Blake3Hasher>(&block, &witness, pre.root()).expect("verify");
    assert_eq!(result.state_root, block.state_root);
}

#[test]
fn code_update_requires_new_code_preimage() {
    let old_code = b"\0asm\x01\0\0\0".to_vec();
    let new_code = b"\0asm\x01\0\0\0\x00".to_vec();
    let old_hash = Blake3Hasher::hash(&old_code);
    let new_hash = Blake3Hasher::hash(&new_code);
    let empty = State::<Blake3Hasher>::empty();
    let pre = empty
        .apply_block(&block_with_ops(
            &empty,
            vec![StateOp::Account {
                address: CONTRACT,
                old: None,
                new: Some(account(0, 0, old_hash)),
            }],
        ))
        .expect("seed")
        .state;
    let block = block_with_ops(
        &pre,
        vec![StateOp::Account {
            address: CONTRACT,
            old: Some(account(0, 0, old_hash)),
            new: Some(account(0, 0, new_hash)),
        }],
    );

    // Преимаж старого кода покрывает пре-стейт, но не новый code_hash из `new`.
    let witness =
        build_witness::<Blake3Hasher>(&pre, &block, &[preimage::<Blake3Hasher>(&old_code)])
            .expect("witness");
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&block, &witness, pre.root()),
        Err(WitnessError::MissingCodePreimage { hash }) if hash == new_hash
    ));

    let witness = build_witness::<Blake3Hasher>(
        &pre,
        &block,
        &[
            preimage::<Blake3Hasher>(&old_code),
            preimage::<Blake3Hasher>(&new_code),
        ],
    )
    .expect("witness");
    let result =
        verify_block_stateless::<Blake3Hasher>(&block, &witness, pre.root()).expect("verify");
    assert_eq!(result.state_root, block.state_root);
}

#[test]
fn eoa_creation_needs_no_code_preimage() {
    let pre = State::<Blake3Hasher>::empty();
    let block = block_with_ops(
        &pre,
        vec![StateOp::Account {
            address: RECIPIENT,
            old: None,
            new: Some(account(0, 100, EMPTY_HASH)),
        }],
    );
    let witness = build_witness::<Blake3Hasher>(&pre, &block, &[]).expect("witness");
    let result =
        verify_block_stateless::<Blake3Hasher>(&block, &witness, pre.root()).expect("verify");
    assert_eq!(result.state_root, block.state_root);
}

#[test]
fn forged_account_old_values_are_typed_rejects() {
    let scenario = scenario::<Blake3Hasher>();
    let witness = witness_for(&scenario);
    let pre_root = scenario.pre.root();

    // Подмена `old` не влияет на apply_block (применяется только `new`), поэтому
    // до BF-03 блок с валидным state_root проходил stateless-верификацию.
    let mut wrong_value = scenario.block.clone();
    if let StateOp::Account { old, .. } = &mut wrong_value.ops[0] {
        *old = Some(account(9, 9_999, EMPTY_HASH));
    } else {
        panic!("scenario op 0 is account");
    }
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&wrong_value, &witness, pre_root),
        Err(WitnessError::OldValueMismatch {
            domain: "account",
            ..
        })
    ));

    // Существующий в pre-state аккаунт объявлен отсутствующим (`old == None`).
    let mut missing_claim = scenario.block.clone();
    if let StateOp::Account { old, .. } = &mut missing_claim.ops[0] {
        *old = None;
    } else {
        panic!("scenario op 0 is account");
    }
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&missing_claim, &witness, pre_root),
        Err(WitnessError::OldValueMismatch {
            domain: "account",
            ..
        })
    ));

    // Отсутствующий в pre-state аккаунт (RECIPIENT) объявлен существующим.
    let mut existing_claim = scenario.block.clone();
    if let StateOp::Account { old, .. } = &mut existing_claim.ops[1] {
        *old = Some(account(0, 0, EMPTY_HASH));
    } else {
        panic!("scenario op 1 is account");
    }
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&existing_claim, &witness, pre_root),
        Err(WitnessError::OldValueMismatch {
            domain: "account",
            ..
        })
    ));
}

#[test]
fn forged_storage_old_values_are_typed_rejects() {
    let scenario = scenario::<Blake3Hasher>();
    let witness = witness_for(&scenario);
    let pre_root = scenario.pre.root();

    // Существующий слот объявлен пустым.
    let mut missing_claim = scenario.block.clone();
    if let StateOp::Storage { old, .. } = &mut missing_claim.ops[2] {
        *old = None;
    } else {
        panic!("scenario op 2 is storage");
    }
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&missing_claim, &witness, pre_root),
        Err(WitnessError::OldValueMismatch {
            domain: "storage",
            ..
        })
    ));

    // Существующий слот объявлен с неверным значением.
    let mut wrong_value = scenario.block.clone();
    if let StateOp::Storage { old, .. } = &mut wrong_value.ops[2] {
        *old = Some(NEW_VALUE);
    } else {
        panic!("scenario op 2 is storage");
    }
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&wrong_value, &witness, pre_root),
        Err(WitnessError::OldValueMismatch {
            domain: "storage",
            ..
        })
    ));

    // Пустой слот объявлен существующим.
    let fresh_slot = [0x99u8; 32];
    let mut existing_claim = scenario.block.clone();
    existing_claim.ops.push(StateOp::Storage {
        address: CONTRACT,
        slot: fresh_slot,
        old: Some(OLD_VALUE),
        new: Some(NEW_VALUE),
    });
    let fresh_witness = build_witness::<Blake3Hasher>(
        &scenario.pre,
        &existing_claim,
        &[CodePreimageWire {
            code_hash: scenario.code_hash,
            code: scenario.code.clone(),
        }],
    )
    .expect("fresh witness");
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&existing_claim, &fresh_witness, pre_root),
        Err(WitnessError::OldValueMismatch {
            domain: "storage",
            ..
        })
    ));
}

#[test]
fn full_state_apply_rejects_forged_old_values() {
    let scenario = scenario::<Blake3Hasher>();

    let mut account_op = scenario.block.clone();
    if let StateOp::Account { old, .. } = &mut account_op.ops[0] {
        *old = None;
    } else {
        panic!("scenario op 0 is account");
    }
    assert!(matches!(
        scenario.pre.apply_block(&account_op),
        Err(StateError::OldValueMismatch {
            domain: "account",
            ..
        })
    ));

    let mut storage_op = scenario.block.clone();
    if let StateOp::Storage { old, .. } = &mut storage_op.ops[2] {
        *old = None;
    } else {
        panic!("scenario op 2 is storage");
    }
    assert!(matches!(
        scenario.pre.apply_block(&storage_op),
        Err(StateError::OldValueMismatch {
            domain: "storage",
            ..
        })
    ));
}

#[test]
fn wrong_pre_root_is_typed_reject() {
    let scenario = scenario::<Blake3Hasher>();
    let witness = witness_for(&scenario);
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(&scenario.block, &witness, [0x77u8; 32]),
        Err(WitnessError::MissingNode { .. }) | Err(WitnessError::RootMismatch { .. })
    ));
}

#[test]
fn corrupted_witness_bytes_are_typed_errors() {
    let scenario = scenario::<Blake3Hasher>();
    let bytes = witness_for(&scenario).encode();

    let mut version = bytes.clone();
    version[1] = 0x07;
    assert!(matches!(
        Witness::decode(&version),
        Err(WitnessError::Encoding(
            ufc_core::serialize::SerializeError::InvalidVersion { .. }
        ))
    ));

    let mut count = bytes.clone();
    count[2..6].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        Witness::decode(&count),
        Err(WitnessError::Encoding(
            ufc_core::serialize::SerializeError::LimitExceeded { .. }
        ))
    ));

    assert!(matches!(
        Witness::decode(&bytes[..bytes.len() - 1]),
        Err(WitnessError::Encoding(
            ufc_core::serialize::SerializeError::UnexpectedEof { .. }
        )) | Err(WitnessError::Encoding(
            ufc_core::serialize::SerializeError::TrailingBytes { .. }
        ))
    ));

    let mut trailing = bytes.clone();
    trailing.push(0xff);
    assert!(matches!(
        Witness::decode(&trailing),
        Err(WitnessError::Encoding(
            ufc_core::serialize::SerializeError::TrailingBytes { .. }
        ))
    ));
}

#[test]
fn multi_proof_shares_common_prefixes() {
    let slots: Vec<Key> = (0u8..8)
        .map(|index| {
            let mut slot = [0u8; 32];
            slot[0] = 0xf0;
            slot[1] = index;
            slot
        })
        .collect();
    let code_hash = Blake3Hasher::hash(b"code");
    let mut ops = vec![StateOp::Account {
        address: CONTRACT,
        old: None,
        new: Some(account(0, 0, code_hash)),
    }];
    for slot in &slots {
        ops.push(StateOp::Storage {
            address: CONTRACT,
            slot: *slot,
            old: None,
            new: Some([0x77u8; 32]),
        });
    }
    let empty = State::<Blake3Hasher>::empty();
    let probe = empty
        .apply_block(&Block {
            format_version: FORMAT_VERSION,
            state_root: EMPTY_HASH,
            ops: ops.clone(),
            receipts: Vec::new(),
        })
        .expect("probe");
    let state = probe.state;

    let separate: usize = slots
        .iter()
        .map(|slot| {
            prove_storage::<Blake3Hasher>(
                &state,
                &[StorageKey {
                    address: CONTRACT,
                    slot: *slot,
                }],
            )
            .expect("single proof")
            .node_count()
        })
        .sum();
    let combined = prove_storage::<Blake3Hasher>(
        &state,
        &slots
            .iter()
            .map(|slot| StorageKey {
                address: CONTRACT,
                slot: *slot,
            })
            .collect::<Vec<_>>(),
    )
    .expect("combined proof");
    assert!(
        combined.node_count() < separate,
        "compact: {} < {}",
        combined.node_count(),
        separate
    );
}

#[test]
fn stateless_verify_uses_state_hasher_trait_only() {
    let scenario = scenario::<TestHasher>();
    let witness = witness_for(&scenario);
    let result =
        verify_block_stateless::<TestHasher>(&scenario.block, &witness, scenario.pre.root())
            .expect("alternate hasher verify");
    assert_eq!(result.state_root, scenario.block.state_root);
}

#[test]
fn unimplemented_paths_are_honest_stubs() {
    assert!(matches!(
        vm_call_executor_stub(),
        Err(Error::NotImplemented {
            issue: "UFC-028",
            ..
        })
    ));
    assert!(matches!(
        verify_gas_stub(),
        Err(Error::NotImplemented {
            issue: "UFC-030",
            ..
        })
    ));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn stateless_verify_matches_full_state(
        first in prop::array::uniform32(any::<u8>()),
        second in prop::array::uniform32(any::<u8>()),
        amount in 1u128..1000,
    ) {
        let code_hash = Blake3Hasher::hash(b"code");
        let seed_ops = vec![
            StateOp::Account {
                address: SENDER,
                old: None,
                new: Some(account(1, 1000, EMPTY_HASH)),
            },
            StateOp::Account {
                address: CONTRACT,
                old: None,
                new: Some(account(0, 0, code_hash)),
            },
            StateOp::Storage {
                address: CONTRACT,
                slot: SLOT,
                old: None,
                new: Some(first),
            },
        ];
        let empty = State::<Blake3Hasher>::empty();
        let seed_root = empty
            .apply_block(&Block {
                format_version: FORMAT_VERSION,
                state_root: EMPTY_HASH,
                ops: seed_ops.clone(),
                receipts: Vec::new(),
            })
            .expect("seed probe")
            .state_root;
        let pre = empty
            .apply_block(&Block {
                format_version: FORMAT_VERSION,
                state_root: seed_root,
                ops: seed_ops,
                receipts: Vec::new(),
            })
            .expect("seed apply")
            .state;

        let ops = vec![
            StateOp::Account {
                address: SENDER,
                old: Some(account(1, 1000, EMPTY_HASH)),
                new: Some(account(2, 1000 - amount, EMPTY_HASH)),
            },
            StateOp::Account {
                address: RECIPIENT,
                old: None,
                new: Some(account(0, amount, EMPTY_HASH)),
            },
            StateOp::Storage {
                address: CONTRACT,
                slot: SLOT,
                old: Some(first),
                new: Some(second),
            },
        ];
        let probe = pre
            .apply_block(&Block {
                format_version: FORMAT_VERSION,
                state_root: EMPTY_HASH,
                ops: ops.clone(),
                receipts: Vec::new(),
            })
            .expect("block probe");
        let block = Block {
            format_version: FORMAT_VERSION,
            state_root: probe.state_root,
            ops,
            receipts: Vec::new(),
        };
        let witness = build_witness::<Blake3Hasher>(
            &pre,
            &block,
            &[CodePreimageWire {
                code_hash,
                code: b"code".to_vec(),
            }],
        )
        .expect("witness");
        let result =
            verify_block_stateless::<Blake3Hasher>(&block, &witness, pre.root()).expect("verify");
        prop_assert_eq!(result.state_root, block.state_root);
    }
}

#[derive(Debug, Deserialize)]
struct Fixture {
    version: u32,
    witnesses: Vec<WitnessVector>,
    receipts: Vec<ReceiptVector>,
}

#[derive(Debug, Deserialize)]
struct WitnessVector {
    name: String,
    hex: String,
    hash_hex: String,
}

#[derive(Debug, Deserialize)]
struct ReceiptVector {
    name: String,
    hex: String,
}

fn fixture() -> Fixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/witness_v2.json");
    let raw = fs::read_to_string(path).expect("golden fixture readable");
    serde_json::from_str(&raw).expect("golden fixture valid")
}

#[test]
fn witness_v2_golden_vectors_are_byte_stable() {
    let fixture = fixture();
    assert_eq!(fixture.version, 1);
    assert!(!fixture.witnesses.is_empty());
    assert!(!fixture.receipts.is_empty());

    for vector in &fixture.witnesses {
        let bytes = hex::decode(&vector.hex).expect("golden hex valid");
        let witness = Witness::decode(&bytes).expect("golden witness decodes");
        assert_eq!(witness.encode(), bytes, "decode→encode: {}", vector.name);
        assert_eq!(
            hex::encode(witness.hash::<Blake3Hasher>()),
            vector.hash_hex,
            "witness hash: {}",
            vector.name
        );
    }
    for vector in &fixture.receipts {
        let bytes = hex::decode(&vector.hex).expect("golden receipt hex valid");
        let receipt = decode_receipt(&bytes).expect("golden receipt decodes");
        assert_eq!(
            encode_receipt(&receipt).expect("encode receipt"),
            bytes,
            "receipt decode→encode: {}",
            vector.name
        );
    }
}
