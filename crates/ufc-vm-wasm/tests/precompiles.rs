//! Golden-векторы и WASM-вызовы прекомпайлов (ADR-0015, UFC-029).
//! Изменение формата входа/выхода или адреса прекомпайла ломает golden-тест.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use serde::Deserialize;
use ufc_core::{
    serialize::RECEIPT_STATUS_SUCCESS,
    vm_traits::{
        BlockContext, CallRequest, ExecutionParams, Executor, Host, HostError, Log,
        BLOCK_GAS_LIMIT_PLACEHOLDER, ROUND_PLACEHOLDER,
    },
};
use ufc_vm_wasm::precompiles::{
    call, gas_weight, PrecompileError, PRECOMPILE_GAS_WEIGHTS, PRECOMPILE_IDS,
};
use ufc_vm_wasm::WasmExecutor;

#[derive(Debug, Deserialize)]
struct Fixture {
    version: u32,
    vectors: Vec<Vector>,
    gas_weights: Vec<u64>,
}

#[derive(Debug, Deserialize)]
struct Vector {
    name: String,
    id: u8,
    input: String,
    output: Option<String>,
    error: Option<String>,
}

fn fixture() -> Fixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/precompiles.json");
    let raw = fs::read_to_string(path).expect("golden fixture must be readable");
    serde_json::from_str(&raw).expect("golden fixture must be valid JSON")
}

fn vector<'a>(fixture: &'a Fixture, name: &str) -> &'a Vector {
    fixture
        .vectors
        .iter()
        .find(|vector| vector.name == name)
        .unwrap_or_else(|| panic!("missing golden vector: {name}"))
}

#[test]
fn golden_precompiles_are_byte_stable() {
    let fixture = fixture();
    assert_eq!(fixture.version, 1);
    assert!(!fixture.vectors.is_empty());

    for vector in &fixture.vectors {
        let input = hex::decode(&vector.input).expect("golden input hex must be valid");
        let result = call(vector.id, &input);
        match (&vector.output, &vector.error) {
            (Some(expected), None) => {
                let output = result.unwrap_or_else(|error| panic!("{}: {error}", vector.name));
                assert_eq!(hex::encode(output), *expected, "output: {}", vector.name);
            }
            (None, Some(expected)) => {
                let error = result
                    .err()
                    .unwrap_or_else(|| panic!("{}: expected error", vector.name));
                assert_eq!(error.to_string(), *expected, "error: {}", vector.name);
            }
            _ => panic!("{}: exactly one of output/error is required", vector.name),
        }
    }
}

#[test]
fn gas_weights_are_versioned_and_cover_all_ids() {
    let fixture = fixture();
    assert_eq!(fixture.gas_weights, PRECOMPILE_GAS_WEIGHTS);
    for (index, id) in PRECOMPILE_IDS.iter().enumerate() {
        assert_eq!(gas_weight(*id), Ok(PRECOMPILE_GAS_WEIGHTS[index]));
    }
    assert_eq!(gas_weight(0), Err(PrecompileError::UnknownId(0)));
    assert_eq!(gas_weight(7), Err(PrecompileError::UnknownId(7)));
}

struct PrecompileHost {
    address: [u8; 32],
    block: BlockContext,
    logs: Vec<Log>,
}

impl PrecompileHost {
    fn new() -> Self {
        Self {
            address: [0x11; 32],
            block: BlockContext {
                chain_id: 3,
                round: ROUND_PLACEHOLDER,
                block_gas_limit: BLOCK_GAS_LIMIT_PLACEHOLDER,
                sender: [0xaa; 32],
            },
            logs: Vec::new(),
        }
    }
}

impl Host for PrecompileHost {
    fn contract_address(&self) -> [u8; 32] {
        self.address
    }

    fn block_context(&self) -> &BlockContext {
        &self.block
    }

    fn storage_read(&self, _key: &[u8; 32]) -> Option<Vec<u8>> {
        None
    }

    fn storage_write(&mut self, _key: [u8; 32], _value: &[u8]) -> Result<(), HostError> {
        Ok(())
    }

    fn emit_log(&mut self, log: Log) -> Result<(), HostError> {
        self.logs.push(log);
        Ok(())
    }

    fn code_at(&self, _address: &[u8; 32]) -> Option<Vec<u8>> {
        None
    }

    fn call(
        &mut self,
        request: CallRequest,
    ) -> Result<ufc_core::vm_traits::CallOutcome, HostError> {
        Err(HostError::CodeNotFound(request.callee))
    }
}

fn params() -> ExecutionParams {
    ExecutionParams {
        gas_limit: 1_000_000,
        entry: "invoke".to_string(),
        static_context: false,
        call_depth: 0,
    }
}

fn run_from_wasm(fixture: &Fixture, name: &str) -> Result<Vec<u8>, ufc_core::vm_traits::VmError> {
    let vector = vector(fixture, name);
    let mut input = vec![vector.id];
    input.extend_from_slice(&hex::decode(&vector.input).expect("golden input hex must be valid"));
    let code = wat::parse_file("tests/fixtures/precompile_call.wat").expect("fixture must exist");
    let mut host = PrecompileHost::new();
    let executor = WasmExecutor::new();
    let outcome = executor.execute(&mut host, &code, &input, &params())?;
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(outcome.logs.len(), 1);
    Ok(outcome.logs[0].data.clone())
}

#[test]
fn all_six_precompiles_are_callable_from_wasm_contracts() {
    let fixture = fixture();
    let names = [
        "ecrecover_valid_v27",
        "sha256_abc",
        "keccak_empty",
        "blake3_abc",
        "bls_aggregate_valid",
        "bls_aggregate_verify_valid",
        "modexp_2_pow_10_mod_1000",
    ];
    for name in names {
        let vector = vector(&fixture, name);
        let expected = hex::decode(vector.output.as_ref().expect("valid vector")).unwrap();
        assert_eq!(run_from_wasm(&fixture, name).unwrap(), expected, "{name}");
    }
}

#[test]
fn invalid_precompile_id_from_wasm_is_typed_reject() {
    use ufc_core::vm_traits::VmError;

    let code = wat::parse_file("tests/fixtures/precompile_call.wat").expect("fixture must exist");
    let mut host = PrecompileHost::new();
    let error = WasmExecutor::new()
        .execute(&mut host, &code, &[7u8, 0u8], &params())
        .unwrap_err();
    assert_eq!(
        error,
        VmError::InvalidInput {
            function: "precompile_call",
            reason: "unknown precompile id",
        }
    );
}
