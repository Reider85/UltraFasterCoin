//! P1-10 (UFC-037): полный цикл single-validator регтеста in-process.
//!
//! genesis → funded account → transfer → create → call → receipt → state root →
//! witness v2 / `verify_block_stateless` → unapply → apply roundtrip.
//! Без сети и без фиктивных данных (ARCHITECT §3.17, ADR-0008, инвариант #29).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use secp256k1::SecretKey;
use ufc_core::{
    consensus_rules::ChainId,
    serialize::{
        encode_transaction, signed_bytes, txid, Allocation, CodePreimageWire, Genesis, Receipt,
        Transaction, FORMAT_VERSION, RECEIPT_STATUS_SUCCESS,
    },
    state::{Blake3Hasher, Block, State, StateHasher, StateOp, EMPTY_HASH},
    tx_types::{account_key, encode_tx_payload, TxPayload},
    vm_traits::ROUND_PLACEHOLDER,
    witness::{build_witness, verify_block_stateless, Witness, WitnessError},
    EXPECTED_GENESIS_HASH,
};
use ufc_node::{
    executor::RegtestExecutor,
    genesis::{build_genesis, hash_of, verify_genesis, GENESIS_PATH},
};
use ufc_wallet::{
    crypto::{public_key_bytes, sign, SIGNATURE_LEN},
    hd::{account_path, derive_secret, generate_mnemonic},
};

const GENESIS_FIXTURE: &str = include_str!("../../../config/genesis.json");

const CONTRACT_WAT: &str = r#"
(module
  (import "ufc" "storage_write" (func $write (param i32 i32 i32)))
  (import "ufc" "emit_log" (func $emit (param i32 i32)))
  (memory (export "memory") 1)
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (local $vlen i32)
    (local.set $vlen (i32.sub (local.get $len) (i32.const 32)))
    (call $write (i32.const 0) (i32.const 32) (local.get $vlen))
    (call $emit (i32.const 32) (local.get $vlen))
    (i32.const 1)))
"#;

struct Account {
    secret: SecretKey,
    pubkey: Vec<u8>,
    key: [u8; 32],
}

fn funded_account(path_index: u32) -> Account {
    let mnemonic = generate_mnemonic();
    let secret =
        derive_secret(&mnemonic, &account_path(0, path_index), "").expect("derive HD secret");
    let pubkey = public_key_bytes(&secret).to_vec();
    let key = account_key(&pubkey);
    Account {
        secret,
        pubkey,
        key,
    }
}

fn fixture_genesis(alice: &Account, amount: u128) -> Genesis {
    Genesis {
        format_version: FORMAT_VERSION,
        chain_id: ChainId::Regtest.as_u16(),
        allocations: vec![Allocation {
            address: alice.pubkey.clone(),
            amount,
        }],
        pre_mint_cap: 1_000_000_000,
        tail_emission_bps: 60,
        epochs_per_year: 365,
        min_relay_fee_base: 1,
    }
}

fn signed_tx(account: &Account, payload: &TxPayload, nonce: u64) -> Transaction {
    let mut tx = Transaction {
        format_version: FORMAT_VERSION,
        chain_id: ChainId::Regtest.as_u16(),
        tx_type: payload.tag(),
        sender_pubkey: account.pubkey.clone(),
        nonce,
        payload: encode_tx_payload(payload),
        signature: Vec::new(),
    };
    let signature = sign(&signed_bytes(&tx), &account.secret).expect("sign canonical bytes");
    assert_eq!(signature.len(), SIGNATURE_LEN);
    tx.signature = signature.to_vec();
    tx
}

fn slot(byte: u8) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = byte;
    key
}

fn genesis_state(genesis: &Genesis) -> State<Blake3Hasher> {
    let mut ops = Vec::new();
    for allocation in &genesis.allocations {
        ops.push(StateOp::Account {
            address: account_key(&allocation.address),
            old: None,
            new: Some(ufc_core::serialize::AccountWire {
                nonce: 0,
                balance: allocation.amount,
                code_hash: EMPTY_HASH,
                storage_root: EMPTY_HASH,
            }),
        });
    }
    let block = Block {
        format_version: FORMAT_VERSION,
        state_root: EMPTY_HASH,
        ops,
        receipts: Vec::new(),
    };
    State::<Blake3Hasher>::empty()
        .apply_block(&block)
        .expect("apply genesis state")
        .state
}

fn preimages(codes: &BTreeMap<[u8; 32], Vec<u8>>) -> Vec<CodePreimageWire> {
    codes
        .iter()
        .map(|(code_hash, code)| CodePreimageWire {
            code_hash: *code_hash,
            code: code.clone(),
        })
        .collect()
}

#[test]
fn stage1_regtest_full_cycle_and_stateless_verify() {
    let genesis = verify_genesis(GENESIS_FIXTURE).expect("verify config/genesis.json");
    assert_eq!(hash_of(&genesis), EXPECTED_GENESIS_HASH);
    assert_eq!(build_genesis(GENESIS_FIXTURE).unwrap(), genesis);
    assert_eq!(
        std::env::var("UFC_GENESIS_PATH").unwrap_or_else(|_| GENESIS_PATH.to_string()),
        GENESIS_PATH
    );

    let alice = funded_account(0);
    let bob = funded_account(1);
    let genesis = fixture_genesis(&alice, 10_000);
    let mut executor = RegtestExecutor::from_genesis(&genesis).expect("from genesis");
    let initial_root = executor.root();
    assert_eq!(initial_root, genesis_state(&genesis).root());

    let transfer = signed_tx(
        &alice,
        &TxPayload::Transfer {
            to: bob.key,
            amount: 3_000,
        },
        0,
    );
    let transfer_receipt = executor
        .apply_transaction(&transfer)
        .expect("apply transfer");
    assert_eq!(transfer_receipt.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(executor.account(&alice.key).unwrap().balance, 7_000);
    assert_eq!(executor.account(&bob.key).unwrap().balance, 3_000);
    assert_eq!(executor.account(&alice.key).unwrap().nonce, 1);

    let code = wat::parse_str(CONTRACT_WAT).expect("compile contract WAT");
    let create = signed_tx(&alice, &TxPayload::Create { code: code.clone() }, 1);
    let create_receipt = executor.apply_transaction(&create).expect("apply create");
    assert_eq!(create_receipt.status, RECEIPT_STATUS_SUCCESS);
    let code_hash = Blake3Hasher::hash(&code);
    let mut material = alice.key.to_vec();
    material.extend_from_slice(&1u64.to_le_bytes());
    let contract = account_key(&material);
    assert_eq!(executor.account(&contract).unwrap().code_hash, code_hash);
    assert_eq!(executor.code(&code_hash), Some(code.as_slice()));

    let contract_slot = slot(0x07);
    let log_data = b"stage1-regtest-log".to_vec();
    let mut call_input = contract_slot.to_vec();
    call_input.extend_from_slice(&log_data);
    let call = signed_tx(
        &alice,
        &TxPayload::Call {
            contract,
            input: call_input,
            gas_limit: 1_000_000,
        },
        2,
    );
    let call_receipt: Receipt = executor.apply_transaction(&call).expect("apply call");
    assert_eq!(call_receipt.status, RECEIPT_STATUS_SUCCESS);
    assert!(call_receipt.gas_used > 0);
    assert_eq!(call_receipt.logs, vec![log_data.clone()]);
    let mut expected_storage = [0u8; 32];
    expected_storage[..log_data.len()].copy_from_slice(&log_data);
    assert_eq!(
        executor.storage(&contract, &contract_slot),
        Some(expected_storage)
    );
    let lookup = txid(&encode_transaction(&call));
    assert_eq!(executor.receipt(&lookup), Some(&call_receipt));

    let mut pre_state = genesis_state(&genesis);
    let mut pre_call_state = pre_state.clone();
    let mut codes: BTreeMap<[u8; 32], Vec<u8>> = BTreeMap::new();
    let blocks = executor.blocks().to_vec();
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[0].0, txid(&encode_transaction(&transfer)));
    assert_eq!(blocks[1].0, txid(&encode_transaction(&create)));
    assert_eq!(blocks[2].0, lookup);

    for (index, (_, block)) in blocks.iter().enumerate() {
        if index == 1 {
            // BF-04: контракт, созданный блоком, требует преимаж кода в том же witness.
            let create_witness =
                build_witness::<Blake3Hasher>(&pre_state, block, &[]).expect("empty preimages");
            assert!(matches!(
                verify_block_stateless::<Blake3Hasher>(block, &create_witness, pre_state.root()),
                Err(WitnessError::MissingCodePreimage { hash }) if hash == code_hash
            ));
            codes.insert(code_hash, code.clone());
        }
        if index == 2 {
            pre_call_state = pre_state.clone();
        }
        let pre_root = pre_state.root();
        let preimages = preimages(&codes);
        let witness =
            build_witness::<Blake3Hasher>(&pre_state, block, &preimages).expect("build witness v2");
        assert_eq!(Witness::decode(&witness.encode()).unwrap(), witness);
        let result = verify_block_stateless::<Blake3Hasher>(block, &witness, pre_root)
            .expect("verify_block_stateless");
        assert_eq!(result.state_root, block.state_root);
        assert_eq!(result.receipts, block.receipts);
        let applied = pre_state.apply_block(block).expect("apply block");
        assert_eq!(applied.state_root, block.state_root);
        pre_state = applied.state;
    }
    assert_eq!(pre_state.root(), executor.root());

    let call_block = &blocks[2].1;
    let call_pre_root = pre_call_state.root();
    let missing_code_witness =
        build_witness::<Blake3Hasher>(&pre_call_state, call_block, &[]).expect("empty preimages");
    assert!(matches!(
        verify_block_stateless::<Blake3Hasher>(call_block, &missing_code_witness, call_pre_root),
        Err(WitnessError::MissingCodePreimage { hash }) if hash == code_hash
    ));

    let final_root = executor.root();
    let reverted = pre_state
        .unapply_block(call_block)
        .expect("unapply last block");
    let reapplied = reverted
        .apply_block(call_block)
        .expect("reapply last block");
    assert_eq!(reapplied.state_root, final_root);

    executor.unapply_last().expect("executor unapply_last");
    assert_eq!(executor.root(), call_pre_root);
    assert_eq!(executor.receipt(&lookup), None);
    let replayed = executor.apply_transaction(&call).expect("reapply call tx");
    assert_eq!(replayed, call_receipt);
    assert_eq!(executor.root(), final_root);
    assert_eq!(executor.receipt(&lookup), Some(&call_receipt));
    assert_eq!(
        executor.storage(&contract, &contract_slot),
        Some(expected_storage)
    );
    assert_eq!(
        executor.account(&alice.key).unwrap().nonce,
        3,
        "ROUND_PLACEHOLDER={ROUND_PLACEHOLDER}, nonce monotonic"
    );
}
