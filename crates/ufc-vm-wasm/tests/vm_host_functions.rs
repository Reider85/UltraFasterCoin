//! Интеграционные тесты VM: host functions, вызовы, static/revert, криптография.
//! ADDR-0007, ROADMAP Этап 1, инварианты #1/#13/#29.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;

use tiny_keccak::{Hasher, Keccak};
use ufc_core::{
    economics::BLOCK_GAS_LIMIT,
    serialize::{MAX_CODE_LEN, RECEIPT_STATUS_FAILURE, RECEIPT_STATUS_SUCCESS},
    vm_traits::{
        BlockContext, CallKind, CallOutcome, CallRequest, ExecutionOutcome, ExecutionParams,
        Executor, Host, HostError, Log, VmError, ROUND_PLACEHOLDER,
    },
};
use ufc_vm_wasm::WasmExecutor;

const CONTRACT: [u8; 32] = [0x11; 32];
const CALLEE: [u8; 32] = [0x22; 32];

fn fixture(name: &str) -> Vec<u8> {
    wat::parse_file(format!("tests/fixtures/{name}.wat")).unwrap()
}

fn params() -> ExecutionParams {
    ExecutionParams {
        gas_limit: 1_000_000,
        entry: "invoke".to_string(),
        static_context: false,
        call_depth: 0,
    }
}

fn key(byte: u8) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = byte;
    key
}

struct TestHost<'a> {
    address: [u8; 32],
    storage: HashMap<[u8; 32], HashMap<[u8; 32], Vec<u8>>>,
    codes: HashMap<[u8; 32], Vec<u8>>,
    block: BlockContext,
    logs: Vec<Log>,
    executor: &'a WasmExecutor,
    last_error: Option<VmError>,
    calls: Vec<(CallKind, [u8; 32])>,
}

impl<'a> TestHost<'a> {
    fn new(executor: &'a WasmExecutor) -> Self {
        let mut codes = HashMap::new();
        codes.insert(CONTRACT, fixture("storage_roundtrip"));
        codes.insert(CALLEE, fixture("read_only"));
        Self {
            address: CONTRACT,
            storage: HashMap::new(),
            codes,
            block: BlockContext {
                chain_id: 3,
                round: ROUND_PLACEHOLDER,
                block_gas_limit: BLOCK_GAS_LIMIT,
                sender: [0xaa; 32],
            },
            logs: Vec::new(),
            executor,
            last_error: None,
            calls: Vec::new(),
        }
    }

    fn run(&mut self, name: &str, input: &[u8]) -> Result<ExecutionOutcome, VmError> {
        let code = fixture(name);
        let executor = self.executor;
        executor.execute(self, &code, input, &params())
    }

    fn run_static(&mut self, name: &str, input: &[u8]) -> Result<ExecutionOutcome, VmError> {
        let code = fixture(name);
        let mut context = params();
        context.static_context = true;
        let executor = self.executor;
        executor.execute(self, &code, input, &context)
    }
}

impl Host for TestHost<'_> {
    fn contract_address(&self) -> [u8; 32] {
        self.address
    }

    fn block_context(&self) -> &BlockContext {
        &self.block
    }

    fn storage_read(&self, key: &[u8; 32]) -> Option<Vec<u8>> {
        self.storage
            .get(&self.address)
            .and_then(|slots| slots.get(key).cloned())
    }

    fn storage_write(&mut self, key: [u8; 32], value: &[u8]) -> Result<(), HostError> {
        self.storage
            .entry(self.address)
            .or_default()
            .insert(key, value.to_vec());
        Ok(())
    }

    fn emit_log(&mut self, log: Log) -> Result<(), HostError> {
        self.logs.push(log);
        Ok(())
    }

    fn code_at(&self, address: &[u8; 32]) -> Option<Vec<u8>> {
        self.codes.get(address).cloned()
    }

    fn call(&mut self, request: CallRequest) -> Result<CallOutcome, HostError> {
        self.calls.push((request.kind, request.callee));
        let code = self
            .codes
            .get(&request.callee)
            .cloned()
            .ok_or(HostError::CodeNotFound(request.callee))?;
        let previous_address = self.address;
        if request.kind != CallKind::DelegateCall {
            self.address = request.callee;
        }
        let mut context = params();
        context.static_context = request.kind == CallKind::StaticCall;
        context.gas_limit = request.gas_limit;
        context.call_depth = request.call_depth;
        let log_start = self.logs.len();
        let executor = self.executor;
        let result = executor.execute(self, &code, &request.input, &context);
        self.address = previous_address;
        let inner_logs = self.logs.split_off(log_start);
        match result {
            Ok(outcome) => Ok(CallOutcome {
                status: outcome.status,
                output: outcome.output,
                logs: inner_logs,
                gas_used: outcome.gas_used,
            }),
            Err(error) => {
                self.last_error = Some(error.clone());
                if matches!(error, VmError::OutOfGas { .. }) {
                    return Err(HostError::OutOfGas);
                }
                Ok(CallOutcome {
                    status: RECEIPT_STATUS_FAILURE,
                    output: Vec::new(),
                    logs: Vec::new(),
                    gas_used: request.gas_limit,
                })
            }
        }
    }
}

#[test]
fn storage_roundtrip_commits_effects() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    let storage_key = key(0x42);
    let mut input = storage_key.to_vec();
    input.extend_from_slice(b"deadbeef");
    let outcome = host.run("storage_roundtrip", &input).unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(host.storage[&CONTRACT][&storage_key], b"deadbeef");
}

#[test]
fn emit_log_reaches_receipt() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    let outcome = host.run("emit_log", b"ufc-event").unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(outcome.logs.len(), 1);
    assert_eq!(outcome.logs[0].address, CONTRACT);
    assert_eq!(outcome.logs[0].data, b"ufc-event");
    assert_eq!(host.logs.len(), 1);
}

#[test]
fn call_uses_callee_storage_and_delegatecall_keeps_caller_context() {
    let executor = WasmExecutor::new();

    let mut host = TestHost::new(&executor);
    host.codes.insert(CALLEE, fixture("storage_roundtrip"));
    let storage_key = key(0x01);
    let mut input = CALLEE.to_vec();
    input.extend_from_slice(&storage_key);
    input.extend_from_slice(b"called");
    host.run("call_contract", &input).unwrap();
    assert_eq!(host.calls, vec![(CallKind::Call, CALLEE)]);
    assert_eq!(host.storage[&CALLEE][&storage_key], b"called");
    assert!(!host.storage.contains_key(&CONTRACT));

    let mut host = TestHost::new(&executor);
    host.codes.insert(CALLEE, fixture("storage_roundtrip"));
    let mut input = CALLEE.to_vec();
    input.extend_from_slice(&storage_key);
    input.extend_from_slice(b"delegated");
    host.run("delegatecall", &input).unwrap();
    assert_eq!(host.calls, vec![(CallKind::DelegateCall, CALLEE)]);
    assert_eq!(host.storage[&CONTRACT][&storage_key], b"delegated");
    assert!(!host.storage.contains_key(&CALLEE));
}

#[test]
fn staticcall_is_read_only() {
    let executor = WasmExecutor::new();

    let mut host = TestHost::new(&executor);
    let mut input = CALLEE.to_vec();
    input.extend_from_slice(b"read");
    host.run("staticcall", &input).unwrap();
    assert_eq!(host.calls, vec![(CallKind::StaticCall, CALLEE)]);

    let mut host = TestHost::new(&executor);
    host.codes.insert(CALLEE, fixture("static_violation"));
    let error = host.run("staticcall", &input).unwrap_err();
    assert_eq!(error, VmError::ContractRevert);
    assert_eq!(
        host.last_error,
        Some(VmError::Host(HostError::StaticWriteDenied))
    );

    let mut host = TestHost::new(&executor);
    assert_eq!(
        host.run_static("static_violation", &input).unwrap_err(),
        VmError::Host(HostError::StaticWriteDenied)
    );
}

#[test]
fn revert_rolls_back_storage_effects() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    let storage_key = key(0x07);
    let mut input = storage_key.to_vec();
    input.extend_from_slice(b"rollback");
    assert_eq!(
        host.run("revert", &input).unwrap_err(),
        VmError::ContractRevert
    );
    assert!(!host.storage.contains_key(&CONTRACT));
}

#[test]
fn blake3_and_keccak_host_functions_are_deterministic() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    let input = b"ufc-vm deterministic hashing input";
    let outcome = host.run("crypto_hashes", input).unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(outcome.logs.len(), 2);

    let expected_blake3 = blake3::hash(input);
    assert_eq!(outcome.logs[0].data.as_slice(), expected_blake3.as_bytes());

    let mut hasher = Keccak::v256();
    hasher.update(input);
    let mut expected_keccak = [0u8; 32];
    hasher.finalize(&mut expected_keccak);
    assert_eq!(outcome.logs[1].data.as_slice(), &expected_keccak);
}

#[test]
fn secp256k1_verify_host_function_accepts_valid_and_rejects_tampered() {
    use secp256k1::{Message, PublicKey, Secp256k1, SecretKey};

    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    let digest = *blake3::hash(b"canonical tx bytes").as_bytes();
    let secp = Secp256k1::new();
    let secret = SecretKey::from_slice(&[7u8; 32]).unwrap();
    let (recovery_id, compact) = secp
        .sign_ecdsa_recoverable(&Message::from_digest(digest), &secret)
        .serialize_compact();
    let mut input = digest.to_vec();
    input.push(i32::from(recovery_id) as u8);
    input.extend_from_slice(&compact);
    input.extend_from_slice(&PublicKey::from_secret_key(&secp, &secret).serialize());
    assert_eq!(input.len(), 130);

    host.run("secp_verify", &input).unwrap();

    let mut tampered = input.clone();
    tampered[0] ^= 0x01;
    assert_eq!(
        host.run("secp_verify", &tampered).unwrap_err(),
        VmError::ContractRevert
    );
}

#[test]
fn bls_verify_rejects_invalid_signature_without_panic() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    host.run("bls_verify", &[0u8; 176]).unwrap();
}

#[test]
fn block_context_exposes_chain_id_round_limit_and_sender() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    let outcome = host.run("block_context", b"").unwrap();
    assert_eq!(outcome.logs.len(), 1);
    let bytes = &outcome.logs[0].data;
    assert_eq!(bytes.len(), 50);
    assert_eq!(u16::from_le_bytes([bytes[0], bytes[1]]), 3);
    assert_eq!(
        u64::from_le_bytes(bytes[2..10].try_into().unwrap()),
        ROUND_PLACEHOLDER
    );
    assert_eq!(
        u64::from_le_bytes(bytes[10..18].try_into().unwrap()),
        BLOCK_GAS_LIMIT
    );
    assert_eq!(&bytes[18..50], &[0xaa; 32]);
}

#[test]
fn gas_left_is_no_longer_a_stub() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    let outcome = host.run("gas_left", b"").unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert!(outcome.gas_used > 0);
    assert!(outcome.gas_used < params().gas_limit);
}

#[test]
fn invalid_bytecode_missing_exports_and_limits_are_typed_errors() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);

    let invalid = executor
        .execute(&mut host, b"\0asm\x01\0\0\0\xff", &[], &params())
        .unwrap_err();
    assert!(matches!(invalid, VmError::InvalidBytecode(_)));

    // BF-20: отсутствие экспорта контракта — MissingExport, а не MissingImport.
    let no_entry = wat::parse_str("(module (memory (export \"memory\") 1))").unwrap();
    let no_entry_err = executor
        .execute(&mut host, &no_entry, &[], &params())
        .unwrap_err();
    assert_eq!(
        no_entry_err,
        VmError::MissingExport {
            name: "invoke".to_string(),
        }
    );
    assert_eq!(no_entry_err.to_string(), "missing export: invoke");

    let no_memory =
        wat::parse_str("(module (func (export \"invoke\") (result i32) (i32.const 1)))").unwrap();
    let no_memory_err = executor
        .execute(&mut host, &no_memory, &[], &params())
        .unwrap_err();
    assert_eq!(
        no_memory_err,
        VmError::MissingExport {
            name: "memory".to_string(),
        }
    );
    assert_eq!(no_memory_err.to_string(), "missing export: memory");

    let too_big = vec![0u8; MAX_CODE_LEN + 1];
    assert_eq!(
        executor
            .execute(&mut host, &too_big, &[], &params())
            .unwrap_err(),
        VmError::CodeTooLarge {
            len: MAX_CODE_LEN + 1,
            max: MAX_CODE_LEN,
        }
    );
}

#[test]
fn floating_point_bytecode_is_rejected_by_determinism_policy() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    let floats = wat::parse_str(
        "(module (memory (export \"memory\") 1) \
         (func (export \"invoke\") (result i32) (i32.const 1) (drop (f32.const 1.0))))",
    )
    .unwrap();
    assert!(matches!(
        executor.execute(&mut host, &floats, &[], &params()),
        Err(VmError::InvalidBytecode(_))
    ));
}

#[test]
fn simd_relaxed_simd_and_memory64_are_rejected_by_determinism_policy() {
    let executor = WasmExecutor::new();
    let mut host = TestHost::new(&executor);
    for name in [
        "simd_rejected",
        "relaxed_simd_rejected",
        "memory64_rejected",
    ] {
        let code = fixture(name);
        assert!(
            matches!(
                executor.execute(&mut host, &code, &[], &params()),
                Err(VmError::InvalidBytecode(_))
            ),
            "{name} must be rejected by wasmi validation"
        );
    }
}
