//! P1-08 (UFC-033/UFC-034): исполнение всех 6 tx-типов и receipts в регтесте.
//!
//! Реальные примитивы: HD → secp256k1-подпись канонических байт → SMT state →
//! wasmi executor → immutable Receipt. Без сети и фиктивных данных.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use secp256k1::SecretKey;
use ufc_core::consensus_rules::{ChainId, RulesError};
use ufc_core::serialize::{
    decode_receipt, encode_receipt, encode_transaction, receipt_hash, signed_bytes, txid,
    Allocation, Genesis, Receipt, Transaction, FORMAT_VERSION, MAX_CODE_LEN, MAX_PAYLOAD_LEN,
    RECEIPT_STATUS_FAILURE, RECEIPT_STATUS_SUCCESS,
};
use ufc_core::state::{Blake3Hasher, StateHasher, EMPTY_HASH};
use ufc_core::tx_types::{account_key, encode_tx_payload, TxPayload, STAKE_SLOT_KEY};
use ufc_node::executor::{ExecutorError, RegtestExecutor};
use ufc_wallet::crypto::{public_key_bytes, sign, SIGNATURE_LEN};
use ufc_wallet::hd::{account_path, derive_secret, generate_mnemonic};

const EMIT_LOG_WAT: &str = r#"
(module
  (import "ufc" "emit_log" (func $emit (param i32 i32)))
  (memory (export "memory") 1)
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $emit (local.get $ptr) (local.get $len))
    (i32.const 1)))
"#;

const STORAGE_WAT: &str = r#"
(module
  (import "ufc" "storage_write" (func $write (param i32 i32 i32)))
  (import "ufc" "storage_read" (func $read (param i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (local $vlen i32)
    (local.set $vlen (i32.sub (local.get $len) (i32.const 32)))
    (call $write (i32.const 0) (i32.const 32) (local.get $vlen))
    (i32.eq
      (local.get $vlen)
      (call $read (i32.const 0) (i32.const 1024) (i32.const 64)))))
"#;

const TRAP_WAT: &str = r#"
(module
  (memory (export "memory") 1)
  ;; Реальный integer overflow → контролируемый WASM-trap (не OutOfGas).
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (i32.div_s (i32.const -2147483648) (i32.const -1))))
"#;

const REVERT_WAT: &str = r#"
(module
  (import "ufc" "emit_log" (func $emit (param i32 i32)))
  (memory (export "memory") 1)
  ;; Испускает лог и возвращает FAILURE: эффекты откатываются, gas отчитывается.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $emit (i32.const 0) (i32.const 4))
    (i32.const 0)))
"#;

struct Account {
    secret: SecretKey,
    pubkey: Vec<u8>,
    key: [u8; 32],
}

fn funded_account() -> Account {
    let mnemonic = generate_mnemonic();
    let secret = derive_secret(&mnemonic, &account_path(0, 0), "").expect("derive HD secret");
    let pubkey = public_key_bytes(&secret).to_vec();
    let key = account_key(&pubkey);
    Account {
        secret,
        pubkey,
        key,
    }
}

fn regtest(account: &Account, amount: u128) -> RegtestExecutor {
    let genesis = Genesis {
        format_version: FORMAT_VERSION,
        chain_id: ChainId::Regtest.as_u16(),
        allocations: vec![Allocation {
            address: account.pubkey.clone(),
            amount,
        }],
        pre_mint_cap: 1_000_000_000,
        tail_emission_bps: 60,
        epochs_per_year: 365,
        min_relay_fee_base: 1,
    };
    RegtestExecutor::from_genesis(&genesis).expect("from genesis")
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

fn lookup_receipt<'a>(executor: &'a RegtestExecutor, tx: &Transaction) -> &'a Receipt {
    let id = txid(&encode_transaction(tx));
    executor.receipt(&id).expect("receipt stored by txid")
}

#[test]
fn transfer_happy_path_and_invalid_paths() {
    let account = funded_account();
    let mut executor = regtest(&account, 10_000);
    let root_before = executor.root();
    let to = [0xbb; 32];

    let tx = signed_tx(&account, &TxPayload::Transfer { to, amount: 1_500 }, 0);
    let receipt = executor.apply_transaction(&tx).expect("transfer");
    assert_eq!(receipt.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(&receipt, lookup_receipt(&executor, &tx));
    assert_ne!(executor.root(), root_before);
    assert_eq!(executor.account(&account.key).unwrap().balance, 8_500);
    assert_eq!(executor.account(&account.key).unwrap().nonce, 1);
    assert_eq!(executor.account(&to).unwrap().balance, 1_500);

    let mut broken_sig = tx.clone();
    broken_sig.nonce = 1;
    broken_sig.signature[0] ^= 0xff;
    assert!(matches!(
        executor.apply_transaction(&broken_sig),
        Err(ExecutorError::Signature(_))
    ));

    let replay = signed_tx(&account, &TxPayload::Transfer { to, amount: 100 }, 0);
    assert!(matches!(
        executor.apply_transaction(&replay),
        Err(ExecutorError::Rules(RulesError::NonceNotMonotonic {
            expected: 1,
            got: 0
        }))
    ));

    let too_much = signed_tx(&account, &TxPayload::Transfer { to, amount: 9_999 }, 1);
    assert!(matches!(
        executor.apply_transaction(&too_much),
        Err(ExecutorError::Rules(RulesError::InsufficientBalance { .. }))
    ));

    executor.unapply_last().expect("unapply transfer");
    assert_eq!(executor.root(), root_before);
    assert_eq!(executor.account(&account.key).unwrap().nonce, 0);
    assert_eq!(executor.account(&to), None);
}

#[test]
fn create_deploys_code_and_rejects_oversize() {
    let account = funded_account();
    let mut executor = regtest(&account, 100_000);
    let code = wat::parse_str(EMIT_LOG_WAT).expect("parse wat");
    let deploy = signed_tx(&account, &TxPayload::Create { code: code.clone() }, 0);
    let receipt = executor.apply_transaction(&deploy).expect("create");
    assert_eq!(receipt.status, RECEIPT_STATUS_SUCCESS);

    let mut material = account.key.to_vec();
    material.extend_from_slice(&0u64.to_le_bytes());
    let contract = account_key(&material);
    let deployed = executor.account(&contract).expect("contract account");
    assert_eq!(deployed.code_hash, Blake3Hasher::hash(&code));
    assert_eq!(deployed.storage_root, EMPTY_HASH);
    assert_eq!(executor.code(&deployed.code_hash), Some(code.as_slice()));
    assert_eq!(executor.account(&account.key).unwrap().nonce, 1);

    let oversize = signed_tx(
        &account,
        &TxPayload::Create {
            code: vec![0u8; MAX_CODE_LEN + 1],
        },
        1,
    );
    assert!(matches!(
        executor.apply_transaction(&oversize),
        Err(ExecutorError::Rules(RulesError::Payload(_)))
    ));
}

#[test]
fn call_executes_vm_with_gas_logs_and_storage() {
    let account = funded_account();
    let mut executor = regtest(&account, 100_000);

    let emit_code = wat::parse_str(EMIT_LOG_WAT).expect("parse emit wat");
    let deploy = signed_tx(
        &account,
        &TxPayload::Create {
            code: emit_code.clone(),
        },
        0,
    );
    executor.apply_transaction(&deploy).expect("deploy emit");
    let mut material = account.key.to_vec();
    material.extend_from_slice(&0u64.to_le_bytes());
    let emit_contract = account_key(&material);

    let call = signed_tx(
        &account,
        &TxPayload::Call {
            contract: emit_contract,
            input: b"ufc-event".to_vec(),
            gas_limit: 1_000_000,
        },
        1,
    );
    let receipt = executor.apply_transaction(&call).expect("call emit");
    assert_eq!(receipt.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(receipt.logs, vec![b"ufc-event".to_vec()]);
    assert!(receipt.gas_used > 0);
    assert_eq!(executor.account(&account.key).unwrap().nonce, 2);

    let storage_code = wat::parse_str(STORAGE_WAT).expect("parse storage wat");
    let deploy_storage = signed_tx(&account, &TxPayload::Create { code: storage_code }, 2);
    executor
        .apply_transaction(&deploy_storage)
        .expect("deploy storage");
    let mut material = account.key.to_vec();
    material.extend_from_slice(&2u64.to_le_bytes());
    let storage_contract = account_key(&material);

    let mut input = vec![0x11u8; 32];
    input.extend_from_slice(b"value");
    let mut expected = [0u8; 32];
    expected[..5].copy_from_slice(b"value");
    let call_storage = signed_tx(
        &account,
        &TxPayload::Call {
            contract: storage_contract,
            input,
            gas_limit: 1_000_000,
        },
        3,
    );
    let storage_receipt = executor
        .apply_transaction(&call_storage)
        .expect("call storage");
    assert_eq!(storage_receipt.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(
        executor.storage(&storage_contract, &[0x11; 32]),
        Some(expected)
    );

    let out_of_gas = signed_tx(
        &account,
        &TxPayload::Call {
            contract: emit_contract,
            input: b"never-emitted".to_vec(),
            gas_limit: 1,
        },
        4,
    );
    let failed = executor
        .apply_transaction(&out_of_gas)
        .expect("failed receipt");
    assert_eq!(failed.status, RECEIPT_STATUS_FAILURE);
    assert!(failed.logs.is_empty());
    // При лимите 1 wasmi прерывает до списания топлива за блок инструкций,
    // поэтому OOG-расход может быть 0; не-OOG провалы проверяются отдельно
    // ниже в `failed_vm_calls_report_actual_gas_used` (BF-11).
    assert!(failed.gas_used <= 1, "OOG gas_used={}", failed.gas_used);
    assert_eq!(executor.account(&account.key).unwrap().nonce, 5);
}

#[test]
fn failed_vm_calls_report_actual_gas_used() {
    // BF-11: trap и revert (не OutOfGas) обязаны отчитывать реальный расход gas.
    let account = funded_account();
    let mut executor = regtest(&account, 100_000);
    let gas_limit = 1_000_000;

    let mut contracts = Vec::new();
    for (nonce, wat) in [TRAP_WAT, REVERT_WAT].into_iter().enumerate() {
        let code = wat::parse_str(wat).expect("parse wat");
        let deploy = signed_tx(
            &account,
            &TxPayload::Create { code: code.clone() },
            nonce as u64,
        );
        executor.apply_transaction(&deploy).expect("deploy");
        let mut material = account.key.to_vec();
        material.extend_from_slice(&(nonce as u64).to_le_bytes());
        contracts.push(account_key(&material));
    }

    let cases = [("trap", contracts[0]), ("revert", contracts[1])];
    for (nonce, (label, contract)) in cases.into_iter().enumerate() {
        let tx = signed_tx(
            &account,
            &TxPayload::Call {
                contract,
                input: b"input".to_vec(),
                gas_limit,
            },
            2 + nonce as u64,
        );
        let receipt = executor
            .apply_transaction(&tx)
            .expect("failed call receipt");
        assert_eq!(receipt.status, RECEIPT_STATUS_FAILURE, "{label}");
        assert!(receipt.logs.is_empty(), "{label}");
        assert!(receipt.gas_used > 0, "{label}: gas_used must be > 0");
        assert!(
            receipt.gas_used < gas_limit,
            "{label}: gas_used must be < limit"
        );
        assert_eq!(
            executor.receipt(&txid(&encode_transaction(&tx))),
            Some(&receipt)
        );

        // Расход детерминирован: unapply + повторное применение дают тот же receipt.
        executor.unapply_last().expect("unapply failed call");
        let replayed = executor
            .apply_transaction(&tx)
            .expect("reapply failed call");
        assert_eq!(replayed, receipt, "{label}: receipt not deterministic");
    }
    assert_eq!(executor.storage(&contracts[1], &[0u8; 32]), None);
}

#[test]
fn blob_validates_size_and_stores_payload() {
    let account = funded_account();
    let mut executor = regtest(&account, 10_000);
    let data = b"rollup-batch-data".to_vec();
    let tx = signed_tx(&account, &TxPayload::Blob { data: data.clone() }, 0);
    let receipt = executor.apply_transaction(&tx).expect("blob");
    assert_eq!(receipt.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(executor.blobs(), std::slice::from_ref(&data));
    assert_eq!(executor.account(&account.key).unwrap().nonce, 1);

    let oversize = signed_tx(
        &account,
        &TxPayload::Blob {
            data: vec![0u8; MAX_PAYLOAD_LEN + 1],
        },
        1,
    );
    assert!(matches!(
        executor.apply_transaction(&oversize),
        Err(ExecutorError::Rules(RulesError::Payload(_)))
    ));
}

#[test]
fn stake_deposit_and_withdraw_maintain_locked_registry() {
    let account = funded_account();
    let mut executor = regtest(&account, 10_000);
    let validator = account.key;

    let deposit = signed_tx(
        &account,
        &TxPayload::StakeDeposit {
            validator,
            amount: 2_000,
        },
        0,
    );
    let receipt = executor.apply_transaction(&deposit).expect("stake deposit");
    assert_eq!(receipt.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(executor.account(&account.key).unwrap().balance, 8_000);
    assert_eq!(executor.account(&account.key).unwrap().nonce, 1);
    let mut locked = [0u8; 32];
    locked[..16].copy_from_slice(&2_000u128.to_le_bytes());
    assert_eq!(executor.storage(&validator, &STAKE_SLOT_KEY), Some(locked));

    let withdraw = signed_tx(
        &account,
        &TxPayload::StakeWithdraw {
            validator,
            amount: 500,
        },
        1,
    );
    executor
        .apply_transaction(&withdraw)
        .expect("stake withdraw");
    assert_eq!(executor.account(&account.key).unwrap().balance, 8_500);
    let mut expected = [0u8; 32];
    expected[..16].copy_from_slice(&1_500u128.to_le_bytes());
    assert_eq!(
        executor.storage(&validator, &STAKE_SLOT_KEY),
        Some(expected)
    );

    let below_min = signed_tx(
        &account,
        &TxPayload::StakeDeposit {
            validator,
            amount: 999,
        },
        2,
    );
    assert!(matches!(
        executor.apply_transaction(&below_min),
        Err(ExecutorError::Rules(RulesError::StakeBelowMinimum { .. }))
    ));

    let over_balance = signed_tx(
        &account,
        &TxPayload::StakeDeposit {
            validator,
            amount: 9_999,
        },
        2,
    );
    assert!(matches!(
        executor.apply_transaction(&over_balance),
        Err(ExecutorError::Rules(RulesError::InsufficientBalance { .. }))
    ));

    let over_locked = signed_tx(
        &account,
        &TxPayload::StakeWithdraw {
            validator,
            amount: 1_501,
        },
        2,
    );
    assert!(matches!(
        executor.apply_transaction(&over_locked),
        Err(ExecutorError::Rules(RulesError::StakeExceedsLocked { .. }))
    ));
}

#[test]
fn stake_withdraw_rejects_non_owner() {
    let owner = funded_account();
    let attacker = funded_account();
    let genesis = Genesis {
        format_version: FORMAT_VERSION,
        chain_id: ChainId::Regtest.as_u16(),
        allocations: vec![
            Allocation {
                address: owner.pubkey.clone(),
                amount: 10_000,
            },
            Allocation {
                address: attacker.pubkey.clone(),
                amount: 5_000,
            },
        ],
        pre_mint_cap: 1_000_000_000,
        tail_emission_bps: 60,
        epochs_per_year: 365,
        min_relay_fee_base: 1,
    };
    let mut executor = RegtestExecutor::from_genesis(&genesis).expect("from genesis");

    let deposit = signed_tx(
        &owner,
        &TxPayload::StakeDeposit {
            validator: owner.key,
            amount: 2_000,
        },
        0,
    );
    executor.apply_transaction(&deposit).expect("owner deposit");
    let mut locked = [0u8; 32];
    locked[..16].copy_from_slice(&2_000u128.to_le_bytes());
    let root_before = executor.root();

    let steal = signed_tx(
        &attacker,
        &TxPayload::StakeWithdraw {
            validator: owner.key,
            amount: 500,
        },
        0,
    );
    assert!(matches!(
        executor.apply_transaction(&steal),
        Err(ExecutorError::Rules(RulesError::StakeOwnerMismatch {
            sender,
            validator,
        })) if sender == attacker.key && validator == owner.key
    ));
    assert_eq!(executor.root(), root_before);
    assert_eq!(executor.storage(&owner.key, &STAKE_SLOT_KEY), Some(locked));
    assert_eq!(executor.account(&owner.key).unwrap().balance, 8_000);
    assert_eq!(executor.account(&owner.key).unwrap().nonce, 1);
    assert_eq!(executor.account(&attacker.key).unwrap().balance, 5_000);
    assert_eq!(executor.account(&attacker.key).unwrap().nonce, 0);
    assert_eq!(executor.receipt(&txid(&encode_transaction(&steal))), None);

    let attacker_deposit = signed_tx(
        &attacker,
        &TxPayload::StakeDeposit {
            validator: attacker.key,
            amount: 1_000,
        },
        0,
    );
    executor
        .apply_transaction(&attacker_deposit)
        .expect("attacker self deposit");
    let attacker_withdraw = signed_tx(
        &attacker,
        &TxPayload::StakeWithdraw {
            validator: attacker.key,
            amount: 400,
        },
        1,
    );
    executor
        .apply_transaction(&attacker_withdraw)
        .expect("attacker self withdraw");
    assert_eq!(executor.account(&attacker.key).unwrap().balance, 4_400);
}

#[test]
fn stake_ops_unapply_restore_pre_state_root() {
    let account = funded_account();
    let mut executor = regtest(&account, 10_000);
    let genesis_root = executor.root();

    let deposit = signed_tx(
        &account,
        &TxPayload::StakeDeposit {
            validator: account.key,
            amount: 2_000,
        },
        0,
    );
    executor.apply_transaction(&deposit).expect("deposit");
    let full_withdraw = signed_tx(
        &account,
        &TxPayload::StakeWithdraw {
            validator: account.key,
            amount: 2_000,
        },
        1,
    );
    executor
        .apply_transaction(&full_withdraw)
        .expect("full withdraw");
    assert_eq!(executor.storage(&account.key, &STAKE_SLOT_KEY), None);

    executor.unapply_last().expect("unapply withdraw");
    assert_eq!(
        executor.storage(&account.key, &STAKE_SLOT_KEY),
        Some({
            let mut locked = [0u8; 32];
            locked[..16].copy_from_slice(&2_000u128.to_le_bytes());
            locked
        })
    );
    executor.unapply_last().expect("unapply deposit");
    assert_eq!(executor.root(), genesis_root);
    assert_eq!(executor.storage(&account.key, &STAKE_SLOT_KEY), None);
    assert_eq!(executor.account(&account.key).unwrap().balance, 10_000);
    assert_eq!(executor.account(&account.key).unwrap().nonce, 0);
}

#[test]
fn receipt_is_immutable_and_roundtrips_canonically() {
    let account = funded_account();
    let mut executor = regtest(&account, 1_000);
    let tx = signed_tx(
        &account,
        &TxPayload::Transfer {
            to: [0xdd; 32],
            amount: 42,
        },
        0,
    );
    let receipt = executor.apply_transaction(&tx).expect("transfer");
    let bytes = encode_receipt(&receipt).expect("encode receipt");
    let decoded = decode_receipt(&bytes).expect("decode receipt");
    assert_eq!(&decoded, &receipt);
    assert_eq!(
        receipt_hash(&decoded).expect("receipt hash"),
        receipt_hash(&receipt).expect("receipt hash")
    );
}

#[test]
fn unapply_last_reverts_blob_and_code_registries() {
    let account = funded_account();
    let mut executor = regtest(&account, 10_000);
    let genesis_root = executor.root();

    let code = wat::parse_str(EMIT_LOG_WAT).expect("parse wat");
    let code_hash = Blake3Hasher::hash(&code);
    let create = signed_tx(&account, &TxPayload::Create { code: code.clone() }, 0);
    let create_receipt = executor.apply_transaction(&create).expect("create");
    assert_eq!(executor.code(&code_hash), Some(code.as_slice()));

    let data = b"rollup-batch-data".to_vec();
    let blob = signed_tx(&account, &TxPayload::Blob { data: data.clone() }, 1);
    let blob_receipt = executor.apply_transaction(&blob).expect("blob");
    assert_eq!(executor.blobs(), std::slice::from_ref(&data));

    executor.unapply_last().expect("unapply blob");
    assert!(executor.blobs().is_empty());
    assert_eq!(executor.code(&code_hash), Some(code.as_slice()));
    assert_eq!(executor.receipt(&txid(&encode_transaction(&blob))), None);
    assert_eq!(executor.account(&account.key).unwrap().nonce, 1);

    executor.unapply_last().expect("unapply create");
    assert_eq!(executor.root(), genesis_root);
    assert_eq!(executor.code(&code_hash), None);
    assert_eq!(executor.receipt(&txid(&encode_transaction(&create))), None);
    assert_eq!(executor.account(&account.key).unwrap().nonce, 0);

    assert_eq!(
        executor.apply_transaction(&create).expect("reapply create"),
        create_receipt
    );
    assert_eq!(executor.code(&code_hash), Some(code.as_slice()));
    assert_eq!(
        executor.apply_transaction(&blob).expect("reapply blob"),
        blob_receipt
    );
    assert_eq!(executor.blobs(), std::slice::from_ref(&data));
    assert_eq!(
        executor.receipt(&txid(&encode_transaction(&blob))),
        Some(&blob_receipt)
    );
}

#[test]
fn unapply_last_restores_previous_code_preimage_on_duplicate_deploy() {
    let account = funded_account();
    let mut executor = regtest(&account, 10_000);
    let genesis_root = executor.root();

    let code = wat::parse_str(EMIT_LOG_WAT).expect("parse wat");
    let code_hash = Blake3Hasher::hash(&code);
    let first = signed_tx(&account, &TxPayload::Create { code: code.clone() }, 0);
    let second = signed_tx(&account, &TxPayload::Create { code: code.clone() }, 1);
    executor.apply_transaction(&first).expect("first create");
    executor.apply_transaction(&second).expect("second create");
    assert_eq!(executor.code(&code_hash), Some(code.as_slice()));
    assert_eq!(executor.blocks().len(), 2);

    executor.unapply_last().expect("unapply second create");
    assert_eq!(executor.code(&code_hash), Some(code.as_slice()));
    assert_eq!(executor.account(&account.key).unwrap().nonce, 1);
    assert_eq!(executor.receipt(&txid(&encode_transaction(&second))), None);

    executor.unapply_last().expect("unapply first create");
    assert_eq!(executor.root(), genesis_root);
    assert_eq!(executor.code(&code_hash), None);
}
