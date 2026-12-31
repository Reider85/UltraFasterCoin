//! Лимиты VM и reentrancy guard (P1-06/UFC-031, ADR-0007, threat 20).
//! Типизированные ошибки, EIP-150-стиль gas-limited re-entry, checked arithmetic.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::fs;

use serde::Deserialize;
use ufc_core::economics::BLOCK_GAS_LIMIT;
use ufc_core::vm_traits::{
    BlockContext, CallOutcome, CallRequest, ExecutionParams, Executor, Host, HostError, Log,
    VmError, ROUND_PLACEHOLDER,
};
use ufc_vm_wasm::limits::{
    add_storage_bytes, eip150_gas_limit, next_depth, EIP150_GAS_DIVISOR, MAX_CALL_DEPTH,
    MAX_CODE_LEN, MAX_STORAGE_PER_CONTRACT,
};
use ufc_vm_wasm::WasmExecutor;

const CONTRACT: [u8; 32] = [0x11; 32];

#[derive(Debug, Deserialize)]
struct LimitsFixture {
    max_code_len: usize,
    max_storage_per_contract: usize,
    max_call_depth: u32,
    eip150_gas_divisor: u64,
    reentrancy_mode: String,
    errors: ErrorStrings,
}

#[derive(Debug, Deserialize)]
struct ErrorStrings {
    code_too_large: String,
    storage_limit_exceeded: String,
    depth_limit_exceeded: String,
}

fn golden() -> LimitsFixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/vm_limits.json");
    let raw = fs::read_to_string(path).expect("golden vm limits fixture must be readable");
    serde_json::from_str(&raw).expect("golden vm limits fixture must be valid JSON")
}

fn fixture(name: &str) -> Vec<u8> {
    wat::parse_file(format!("tests/fixtures/{name}.wat")).unwrap()
}

fn params(gas_limit: u64, call_depth: u32) -> ExecutionParams {
    ExecutionParams {
        gas_limit,
        entry: "invoke".to_string(),
        static_context: false,
        call_depth,
    }
}

struct LimitsHost<'a> {
    executor: &'a WasmExecutor,
    address: [u8; 32],
    block: BlockContext,
    storage: HashMap<[u8; 32], HashMap<[u8; 32], Vec<u8>>>,
    logs: Vec<Log>,
    codes: HashMap<[u8; 32], Vec<u8>>,
    recursive_input: Option<Vec<u8>>,
    max_depth: u32,
}

impl<'a> LimitsHost<'a> {
    fn new(executor: &'a WasmExecutor) -> Self {
        Self {
            executor,
            address: CONTRACT,
            block: BlockContext {
                chain_id: 3,
                round: ROUND_PLACEHOLDER,
                block_gas_limit: BLOCK_GAS_LIMIT,
                sender: [0xaa; 32],
            },
            storage: HashMap::new(),
            logs: Vec::new(),
            codes: HashMap::new(),
            recursive_input: None,
            max_depth: 0,
        }
    }
}

impl Host for LimitsHost<'_> {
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
        self.max_depth = self.max_depth.max(request.call_depth);
        let code = self
            .codes
            .get(&request.callee)
            .cloned()
            .ok_or(HostError::CodeNotFound(request.callee))?;
        let input = self.recursive_input.clone().unwrap_or(request.input);
        let previous_address = self.address;
        if request.kind != ufc_core::vm_traits::CallKind::DelegateCall {
            self.address = request.callee;
        }
        let log_start = self.logs.len();
        let result = self.executor.execute(
            self,
            &code,
            &input,
            &params(request.gas_limit, request.call_depth),
        );
        self.address = previous_address;
        let inner_logs = self.logs.split_off(log_start);
        match result {
            Ok(outcome) => Ok(CallOutcome {
                status: outcome.status,
                output: outcome.output,
                logs: inner_logs,
                gas_used: outcome.gas_used,
            }),
            Err(VmError::OutOfGas { .. }) => Err(HostError::OutOfGas),
            Err(_) => Ok(CallOutcome {
                status: 0,
                output: Vec::new(),
                logs: Vec::new(),
                gas_used: request.gas_limit,
            }),
        }
    }
}

#[test]
fn limit_constants_and_error_strings_are_golden() {
    let golden = golden();
    assert_eq!(golden.max_code_len, MAX_CODE_LEN);
    assert_eq!(golden.max_code_len, 24 * 1024);
    assert_eq!(golden.max_storage_per_contract, MAX_STORAGE_PER_CONTRACT);
    assert_eq!(golden.max_storage_per_contract, 1024 * 1024);
    assert_eq!(golden.max_call_depth, MAX_CALL_DEPTH);
    assert_eq!(golden.max_call_depth, 1024);
    assert_eq!(golden.eip150_gas_divisor, EIP150_GAS_DIVISOR);
    assert_eq!(golden.reentrancy_mode, "eip150_gas_limited");

    assert_eq!(
        VmError::CodeTooLarge {
            len: MAX_CODE_LEN + 1,
            max: MAX_CODE_LEN,
        }
        .to_string(),
        golden.errors.code_too_large
    );
    assert_eq!(
        VmError::DepthLimitExceeded {
            depth: MAX_CALL_DEPTH,
            max: MAX_CALL_DEPTH,
        }
        .to_string(),
        golden.errors.depth_limit_exceeded
    );
    assert_eq!(
        VmError::StorageLimitExceeded {
            len: MAX_STORAGE_PER_CONTRACT + 1,
            max: MAX_STORAGE_PER_CONTRACT,
        }
        .to_string(),
        golden.errors.storage_limit_exceeded
    );
}

#[test]
fn code_too_large_fixture_is_typed_error() {
    let executor = WasmExecutor::new();
    let mut host = LimitsHost::new(&executor);
    let code = fixture("code_too_large");
    assert!(code.len() > MAX_CODE_LEN);
    let error = executor
        .execute(&mut host, &code, &[], &params(1_000_000, 0))
        .unwrap_err();
    assert_eq!(
        error,
        VmError::CodeTooLarge {
            len: code.len(),
            max: MAX_CODE_LEN,
        }
    );
}

#[test]
fn storage_limit_fixture_is_typed_error_and_reverts_buffered_writes() {
    let executor = WasmExecutor::new();
    let mut host = LimitsHost::new(&executor);
    let code = fixture("storage_limit");
    let error = executor
        .execute(&mut host, &code, &[], &params(1_000_000, 0))
        .unwrap_err();
    assert!(
        matches!(error, VmError::StorageLimitExceeded { len, max } if len > max),
        "got {error}"
    );
    assert!(
        host.storage.is_empty(),
        "effects of a frame that exceeded storage limit must be rolled back"
    );
}

#[test]
fn depth_limit_is_typed_error_at_boundary() {
    let executor = WasmExecutor::new();
    let mut host = LimitsHost::new(&executor);
    let code = fixture("read_only");
    let error = executor
        .execute(&mut host, &code, &[], &params(1_000_000, MAX_CALL_DEPTH))
        .unwrap_err();
    assert_eq!(
        error,
        VmError::DepthLimitExceeded {
            depth: MAX_CALL_DEPTH,
            max: MAX_CALL_DEPTH,
        }
    );
}

/// BF-17: при нехватке gas непосредственно у границы depth срабатывает
/// упреждающее списание веса `call` (до входа в кадр 1024), поэтому ошибка —
/// `OutOfGas`, а не `DepthLimitExceeded`, и буферизованная запись откатывается.
#[test]
fn out_of_gas_at_depth_limit_boundary_reverts_effects() {
    let executor = WasmExecutor::new();
    let mut host = LimitsHost::new(&executor);
    // storage_write (200) проходит, а упреждающее списание call (700) — нет.
    let gas_limit = 850;
    let error = executor
        .execute(
            &mut host,
            &fixture("write_then_call"),
            &CONTRACT,
            &params(gas_limit, MAX_CALL_DEPTH - 1),
        )
        .unwrap_err();
    assert!(
        matches!(error, VmError::OutOfGas { .. }),
        "gas exhausted at the depth boundary must be OutOfGas, not DepthLimitExceeded: {error}"
    );
    assert!(
        host.max_depth < MAX_CALL_DEPTH,
        "the depth-1024 frame must not be entered"
    );
    assert!(
        host.storage.is_empty(),
        "buffered write of the frame must be reverted"
    );
    assert!(host.logs.is_empty());
}

#[test]
fn reentrant_call_is_gas_limited_without_panicking() {
    let executor = WasmExecutor::new();
    let mut host = LimitsHost::new(&executor);
    host.codes.insert(CONTRACT, fixture("reentrant_call"));
    let mut input = CONTRACT.to_vec();
    input.extend_from_slice(&CONTRACT);
    host.recursive_input = Some(input.clone());

    let error = executor
        .execute(
            &mut host,
            &fixture("reentrant_call"),
            &input,
            &params(50_000, 0),
        )
        .unwrap_err();
    assert!(matches!(&error, VmError::OutOfGas { .. }), "got {error}");
    assert!(
        host.max_depth < MAX_CALL_DEPTH,
        "EIP-150 gas decay must stop re-entry before the depth limit"
    );
    assert!(host.storage.is_empty());
}

#[test]
fn arithmetic_overflow_in_contract_is_controlled_wasm_error() {
    let executor = WasmExecutor::new();
    let mut host = LimitsHost::new(&executor);
    let error = executor
        .execute(
            &mut host,
            &fixture("arith_overflow"),
            &[],
            &params(1_000_000, 0),
        )
        .unwrap_err();
    match error {
        VmError::Invoke { reason, .. } => {
            assert!(
                reason.contains("integer overflow"),
                "i32::MIN / -1 must trap with integer overflow: {reason}"
            );
        }
        other => panic!("WASM overflow trap must be a typed error, not a panic: {other}"),
    }
}

#[test]
fn division_by_zero_in_contract_is_controlled_wasm_error() {
    let executor = WasmExecutor::new();
    let mut host = LimitsHost::new(&executor);
    let error = executor
        .execute(
            &mut host,
            &fixture("arith_div_zero"),
            &[0, 0, 0, 0],
            &params(1_000_000, 0),
        )
        .unwrap_err();
    match error {
        VmError::Invoke { reason, .. } => {
            assert!(
                reason.contains("integer divide by zero"),
                "division by zero must trap with divide-by-zero: {reason}"
            );
        }
        other => panic!("WASM divide-by-zero trap must be a typed error, not a panic: {other}"),
    }
}

#[test]
fn checked_arithmetic_helpers_never_panic() {
    assert!(matches!(
        add_storage_bytes(MAX_STORAGE_PER_CONTRACT, 1),
        Err(VmError::StorageLimitExceeded { .. })
    ));
    assert!(matches!(
        add_storage_bytes(usize::MAX, 1),
        Err(VmError::StorageLimitExceeded { .. })
    ));
    assert!(matches!(
        next_depth(u32::MAX),
        Err(VmError::DepthLimitExceeded { .. })
    ));
    assert_eq!(next_depth(MAX_CALL_DEPTH - 1), Ok(MAX_CALL_DEPTH));
    assert_eq!(
        eip150_gas_limit(u64::MAX),
        u64::MAX - u64::MAX / EIP150_GAS_DIVISOR
    );
    assert_eq!(eip150_gas_limit(100), 99);
}
