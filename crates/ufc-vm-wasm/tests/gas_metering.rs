//! Gas metering (P1-05/UFC-030, ADR-0014): fuel-счётчик инструкций, веса
//! host-функций, OutOfGas с полным revert кадра, детерминизм `gas_used`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::fs;

use proptest::prelude::*;
use serde::Deserialize;
use ufc_core::{
    economics::BLOCK_GAS_LIMIT,
    serialize::RECEIPT_STATUS_SUCCESS,
    vm_traits::{
        BlockContext, CallKind, CallOutcome, CallRequest, ExecutionOutcome, ExecutionParams,
        Executor, Host, HostError, Log, VmError, ROUND_PLACEHOLDER,
    },
};
use ufc_vm_wasm::gas::{fuel_to_gas, gas_to_fuel, FUEL_PER_GAS};
use ufc_vm_wasm::gas_weights::{HostFunction, GAS_WEIGHTS_VERSION, PRECOMPILE_CALL_BASE_WEIGHT};
use ufc_vm_wasm::limits::MAX_CALL_DEPTH;
use ufc_vm_wasm::WasmExecutor;

const CONTRACT: [u8; 32] = [0x11; 32];
const CALLEE: [u8; 32] = [0x22; 32];

#[derive(Debug, Deserialize)]
struct GasFixture {
    version: u32,
    fuel_per_gas: u64,
    weights_version: u16,
    host_weights: Vec<u64>,
    precompile_call_base_weight: u64,
    gas_used: GasUsedFixture,
}

#[derive(Debug, Deserialize)]
struct GasUsedFixture {
    storage_roundtrip: u64,
    emit_log: u64,
}

fn golden() -> GasFixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/gas.json");
    let raw = fs::read_to_string(path).expect("golden gas fixture must be readable");
    serde_json::from_str(&raw).expect("golden gas fixture must be valid JSON")
}

fn code(name: &str) -> Vec<u8> {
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

struct GasHost<'a> {
    executor: &'a WasmExecutor,
    address: [u8; 32],
    block: BlockContext,
    storage: HashMap<[u8; 32], HashMap<[u8; 32], Vec<u8>>>,
    logs: Vec<Log>,
    codes: HashMap<[u8; 32], Vec<u8>>,
    inner_gas_override: Option<u64>,
    inner_gas_used: Vec<u64>,
    depth: usize,
    max_depth: usize,
    max_call_depth: u32,
    recursive_input: Option<Vec<u8>>,
}

impl<'a> GasHost<'a> {
    fn new(executor: &'a WasmExecutor) -> Self {
        let mut codes = HashMap::new();
        codes.insert(CONTRACT, code("storage_roundtrip"));
        codes.insert(CALLEE, code("read_only"));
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
            codes,
            inner_gas_override: None,
            inner_gas_used: Vec::new(),
            depth: 0,
            max_depth: 0,
            max_call_depth: 0,
            recursive_input: None,
        }
    }

    fn run(
        &mut self,
        fixture: &str,
        input: &[u8],
        gas_limit: u64,
    ) -> Result<ExecutionOutcome, VmError> {
        let bytes = code(fixture);
        self.executor
            .execute(self, &bytes, input, &params(gas_limit, 0))
    }
}

impl Host for GasHost<'_> {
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
        self.depth += 1;
        self.max_depth = self.max_depth.max(self.depth);
        self.max_call_depth = self.max_call_depth.max(request.call_depth);
        let gas_limit = self.inner_gas_override.unwrap_or(request.gas_limit);
        let inner_input = self.recursive_input.clone().unwrap_or(request.input);
        let inner_code = match self.codes.get(&request.callee).cloned() {
            Some(inner_code) => inner_code,
            None => {
                self.depth -= 1;
                return Err(HostError::CodeNotFound(request.callee));
            }
        };
        let previous_address = self.address;
        if request.kind != CallKind::DelegateCall {
            self.address = request.callee;
        }
        let log_start = self.logs.len();
        let result = self.executor.execute(
            self,
            &inner_code,
            &inner_input,
            &params(gas_limit, request.call_depth),
        );
        self.address = previous_address;
        self.depth -= 1;
        let inner_logs = self.logs.split_off(log_start);
        match result {
            Ok(outcome) => {
                self.inner_gas_used.push(outcome.gas_used);
                Ok(CallOutcome {
                    status: outcome.status,
                    output: outcome.output,
                    logs: inner_logs,
                    gas_used: outcome.gas_used,
                })
            }
            Err(VmError::OutOfGas { .. }) => Err(HostError::OutOfGas),
            Err(_) => Ok(CallOutcome {
                status: 0,
                output: Vec::new(),
                logs: Vec::new(),
                gas_used: gas_limit,
            }),
        }
    }
}

#[test]
fn golden_parameters_and_fixed_gas_numbers() {
    let golden = golden();
    assert_eq!(golden.version, 1);
    assert_eq!(golden.fuel_per_gas, FUEL_PER_GAS);
    assert_eq!(golden.weights_version, GAS_WEIGHTS_VERSION);
    assert_eq!(
        golden.precompile_call_base_weight,
        PRECOMPILE_CALL_BASE_WEIGHT
    );
    assert_eq!(
        golden.host_weights,
        HostFunction::ALL.map(|function| function.weight())
    );

    let executor = WasmExecutor::new();
    let mut host = GasHost::new(&executor);
    let mut input = vec![0x42; 32];
    input.extend_from_slice(b"deadbeef");
    let outcome = host.run("storage_roundtrip", &input, 1_000_000).unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(outcome.gas_used, golden.gas_used.storage_roundtrip);

    let mut host = GasHost::new(&executor);
    let outcome = host.run("emit_log", b"ufc-event", 1_000_000).unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(outcome.gas_used, golden.gas_used.emit_log);
}

#[test]
fn fuel_conversion_is_bounded_and_identity_for_current_constant() {
    assert_eq!(FUEL_PER_GAS, 1);
    assert_eq!(gas_to_fuel(42), Some(42));
    assert_eq!(fuel_to_gas(42), 42);
    assert_eq!(gas_to_fuel(u64::MAX), Some(u64::MAX));
}

#[test]
fn gas_left_reports_real_remaining_gas() {
    let executor = WasmExecutor::new();
    let limit = 1_000_000;
    let mut host = GasHost::new(&executor);
    let outcome = host.run("gas_left_value", b"", limit).unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(outcome.logs.len(), 1);
    assert_eq!(outcome.logs[0].data.len(), 4);
    let remaining = i32::from_le_bytes(outcome.logs[0].data.clone().try_into().unwrap());
    assert!(remaining > 0);
    assert!(remaining < i32::try_from(limit).unwrap());
    assert!(outcome.gas_used > 0);
    assert!(outcome.gas_used < limit);
    // gas_left фиксируется до списания веса emit_log, который списывается
    // позже; разница — ровно вес emit_log.
    assert_eq!(
        u64::try_from(remaining).unwrap(),
        limit - outcome.gas_used + HostFunction::EmitLog.weight()
    );
}

#[test]
fn out_of_gas_from_instruction_counting_reverts_effects() {
    let executor = WasmExecutor::new();
    let mut host = GasHost::new(&executor);
    let error = host.run("emit_log", b"never-committed", 1).unwrap_err();
    match error {
        VmError::OutOfGas { limit: 1, used } => assert!(used <= 1),
        other => panic!("got {other}"),
    }
    assert!(host.logs.is_empty());
    assert!(host.storage.is_empty());
}

#[test]
fn out_of_gas_inside_host_function_reverts_buffered_effects() {
    let executor = WasmExecutor::new();
    for gas_limit in [200, 220, 240, 260, 300, 350] {
        let mut host = GasHost::new(&executor);
        match host.run("write_then_hash", b"", gas_limit) {
            Err(VmError::OutOfGas { limit, used }) => {
                assert_eq!(limit, gas_limit);
                assert!(used <= limit);
                assert!(
                    host.storage.is_empty(),
                    "storage must not be committed at {gas_limit}"
                );
                assert!(host.logs.is_empty());
                return;
            }
            Err(other) => panic!("unexpected error at {gas_limit}: {other}"),
            Ok(_) => continue,
        }
    }
    panic!("no gas limit in the probe range triggered OutOfGas inside host function");
}

#[test]
fn nested_call_forwards_and_charges_gas() {
    let executor = WasmExecutor::new();
    let mut host = GasHost::new(&executor);
    let mut input = CALLEE.to_vec();
    input.extend_from_slice(b"read");
    let outcome = host.run("call_contract", &input, 1_000_000).unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(host.inner_gas_used.len(), 1);
    assert!(host.inner_gas_used[0] > 0);
    assert!(outcome.gas_used > host.inner_gas_used[0]);
}

/// BF-19: `nested_limit` резервируется авансом, а неиспользованная часть
/// возвращается вызывающему кадру после возврата из вложенного вызова.
#[test]
fn nested_call_reserves_limit_and_refunds_unused_gas() {
    let executor = WasmExecutor::new();
    let gas_limit = 100_000;
    let mut input = CALLEE.to_vec();
    input.extend_from_slice(&[0x42; 32]);
    input.extend_from_slice(b"read");

    let mut cheap = GasHost::new(&executor);
    let cheap_outcome = cheap.run("call_contract", &input, gas_limit).unwrap();
    assert_eq!(cheap_outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(cheap.inner_gas_used.len(), 1);

    // Outer-код и лимит те же → остаток перед вызовом и EIP-150-лимит те же.
    // Разница полного gas_used обязана равняться разнице gas вложенных кадров:
    // неиспользованный резерв возвращается, а не сгорает целиком.
    let mut expensive = GasHost::new(&executor);
    expensive.codes.insert(CALLEE, code("storage_roundtrip"));
    let expensive_outcome = expensive.run("call_contract", &input, gas_limit).unwrap();
    assert_eq!(expensive_outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(expensive.inner_gas_used.len(), 1);
    assert!(expensive.inner_gas_used[0] > cheap.inner_gas_used[0]);
    assert_eq!(
        expensive_outcome.gas_used - cheap_outcome.gas_used,
        expensive.inner_gas_used[0] - cheap.inner_gas_used[0],
    );
}

#[test]
fn out_of_gas_inside_nested_call_reverts_outer_frame() {
    let executor = WasmExecutor::new();
    let mut host = GasHost::new(&executor);
    host.inner_gas_override = Some(1);
    let error = host.run("write_then_call", &CALLEE, 1_000_000).unwrap_err();
    assert!(matches!(error, VmError::OutOfGas { .. }), "got {error}");
    assert!(
        host.storage.is_empty(),
        "outer buffered write must be reverted"
    );
    assert!(host.logs.is_empty());
}

/// BF-19: при OutOfGas внутри вложенного кадра зарезервированный gas не
/// возвращается — вызывающий кадр отчитывает полный лимит (EIP-150).
#[test]
fn nested_out_of_gas_burns_reserved_gas() {
    let executor = WasmExecutor::new();
    let gas_limit = 1_000_000;
    let mut host = GasHost::new(&executor);
    host.inner_gas_override = Some(1);
    let failure = executor
        .execute_with_failure(
            &mut host,
            &code("write_then_call"),
            &CALLEE,
            &params(gas_limit, 0),
        )
        .expect_err("nested OutOfGas");
    assert!(
        matches!(failure.error, VmError::OutOfGas { limit, .. } if limit == gas_limit),
        "got {}",
        failure.error
    );
    assert_eq!(failure.gas_used, gas_limit);
    assert!(host.storage.is_empty());
    assert!(host.logs.is_empty());
}

#[test]
fn recursive_calls_exhaust_gas_without_panicking() {
    let executor = WasmExecutor::new();
    let mut host = GasHost::new(&executor);
    host.codes.insert(CONTRACT, code("call_contract"));
    let mut input = CONTRACT.to_vec();
    input.extend_from_slice(&CONTRACT);
    host.recursive_input = Some(input.clone());
    let error = host.run("call_contract", &input, 8_000).unwrap_err();
    assert!(matches!(&error, VmError::OutOfGas { .. }), "got {error}");
    assert!(
        host.max_depth < usize::try_from(MAX_CALL_DEPTH).unwrap_or(usize::MAX),
        "gas must run out before the depth limit"
    );
}

/// BF-17: gas исчерпывается в кадре непосредственно у границы depth
/// (`MAX_CALL_DEPTH - 1`): упреждающее списание веса `call` даёт `OutOfGas`,
/// а не `DepthLimitExceeded`, и откатывает буферизованную запись (P1-05, треб. 6).
#[test]
fn out_of_gas_at_depth_limit_boundary_reverts_effects() {
    let executor = WasmExecutor::new();
    let mut input = CONTRACT.to_vec();
    input.extend_from_slice(&CONTRACT);

    // Бюджет подобран так, чтобы внешний кадр (глубина MAX_CALL_DEPTH - 2)
    // успел сделать EIP-150-вызов в кадр MAX_CALL_DEPTH - 1, а в нём не
    // хватило gas на упреждающее списание веса `call` до входа в глубину 1024.
    for gas_limit in (1_700..=2_100).step_by(10) {
        let mut host = GasHost::new(&executor);
        host.codes.insert(CONTRACT, code("call_contract"));
        host.recursive_input = Some(input.clone());
        let result = executor.execute(
            &mut host,
            &code("write_then_call"),
            &input,
            &params(gas_limit, MAX_CALL_DEPTH - 2),
        );
        match result {
            Err(VmError::OutOfGas { limit, used }) if host.max_call_depth == MAX_CALL_DEPTH - 1 => {
                assert_eq!(limit, gas_limit);
                assert!(used <= limit);
                assert!(
                    host.storage.is_empty(),
                    "buffered write of the outer frame must be reverted"
                );
                assert!(host.logs.is_empty());
                return;
            }
            Err(VmError::OutOfGas { .. }) => continue,
            Err(other) => panic!("unexpected error at {gas_limit}: {other}"),
            Ok(_) => continue,
        }
    }
    panic!("no gas limit in the probe range triggered OutOfGas at the depth boundary");
}

#[test]
fn execute_with_failure_reports_gas_for_non_oog_errors() {
    // BF-11: trap, revert и static-write deny обязаны отчитывать реальный расход.
    let executor = WasmExecutor::new();
    let gas_limit = 1_000_000;
    let cases = [
        ("arith_overflow", false, "invoke"),
        ("revert", false, "contract reverted"),
        ("static_violation", true, "storage write denied"),
    ];
    for (fixture, static_context, expected) in cases {
        let mut host = GasHost::new(&executor);
        let bytes = code(fixture);
        let mut p = params(gas_limit, 0);
        p.static_context = static_context;
        let failure = executor
            .execute_with_failure(&mut host, &bytes, &[0u8; 32], &p)
            .expect_err("non-OOG failure");
        assert!(
            failure.error.to_string().contains(expected),
            "{fixture}: unexpected error {}",
            failure.error
        );
        assert!(
            failure.gas_used > 0 && failure.gas_used < gas_limit,
            "{fixture}: gas_used {} out of (0, {gas_limit})",
            failure.gas_used
        );
        let error = executor
            .execute(&mut host, &bytes, &[0u8; 32], &p)
            .expect_err("same error via execute");
        assert_eq!(error, failure.error);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn gas_used_is_deterministic(input in proptest::collection::vec(any::<u8>(), 0..64),
                                 gas_limit in 100_000u64..2_000_000u64) {
        let executor = WasmExecutor::new();
        let mut first = GasHost::new(&executor);
        let first_outcome = first.run("storage_roundtrip", &input, gas_limit);
        let mut second = GasHost::new(&executor);
        let second_outcome = second.run("storage_roundtrip", &input, gas_limit);
        prop_assert_eq!(&first_outcome, &second_outcome);
        if let Ok(outcome) = first_outcome {
            prop_assert!(outcome.gas_used > 0);
            prop_assert!(outcome.gas_used <= gas_limit);
        }
    }
}
