//! Интеграционные тесты JSON ABI (UFC-032): ABI JSON → канонические байты →
//! fixture-контракт → декод результата; golden WIT и честные типизированные отказы.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde::Deserialize;
use std::fs;
use ufc_core::{
    abi_codec::AbiValue,
    serialize::RECEIPT_STATUS_SUCCESS,
    vm_traits::{
        BlockContext, CallOutcome, CallRequest, ExecutionParams, Executor, Host, HostError, Log,
        BLOCK_GAS_LIMIT_PLACEHOLDER, ROUND_PLACEHOLDER,
    },
};
use ufc_vm_wasm::{
    json_abi::{
        decode_call, encode_call, event_id, function, function_selector, validate_document,
        AbiDocument, AbiError, AbiTypeSpec,
    },
    wit::generate_wit,
    WasmExecutor,
};

#[derive(Debug, Deserialize)]
struct Fixture {
    version: u32,
    abi: AbiDocument,
    call: CallVector,
    expected: Expected,
}

#[derive(Debug, Deserialize)]
struct CallVector {
    function: String,
    hex: String,
}

#[derive(Debug, Deserialize)]
struct Expected {
    selector_hex: String,
    event_id_hex: String,
}

fn fixture() -> Fixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/abi.json");
    let raw = fs::read_to_string(path).expect("golden fixture must be readable");
    serde_json::from_str(&raw).expect("golden fixture must be valid JSON")
}

fn fixture_code(name: &str) -> Vec<u8> {
    wat::parse_file(format!("tests/fixtures/{name}.wat")).expect("fixture must compile")
}

fn transfer_args() -> Vec<AbiValue> {
    let mut amount = [0u8; 32];
    amount[31] = 7;
    vec![
        AbiValue::Address([0xaa; 32]),
        AbiValue::U256(amount),
        AbiValue::String("ufc".to_owned()),
    ]
}

struct AbiHost {
    logs: Vec<Log>,
    block: BlockContext,
}

impl Host for AbiHost {
    fn contract_address(&self) -> [u8; 32] {
        [0x11; 32]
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

    fn call(&mut self, request: CallRequest) -> Result<CallOutcome, HostError> {
        Err(HostError::CodeNotFound(request.callee))
    }
}

#[test]
fn abi_json_packs_canonical_bytes() {
    let fixture = fixture();
    assert_eq!(fixture.version, 1);
    validate_document(&fixture.abi).unwrap();

    let function = function(&fixture.abi, &fixture.call.function).unwrap();
    let args = transfer_args();
    let packed = encode_call(function, &args).unwrap();

    assert_eq!(hex::encode(&packed), fixture.call.hex);
    assert_eq!(
        hex::encode(function_selector(function)),
        fixture.expected.selector_hex
    );
    assert_eq!(
        hex::encode(event_id(&fixture.abi.events[0])),
        fixture.expected.event_id_hex
    );
    assert_eq!(decode_call(function, &packed).unwrap(), args);
}

#[test]
fn abi_call_roundtrips_through_fixture_contract() {
    let fixture = fixture();
    let function = function(&fixture.abi, &fixture.call.function).unwrap();
    let bytes = hex::decode(&fixture.call.hex).unwrap();
    let args = decode_call(function, &bytes).unwrap();

    let mut host = AbiHost {
        logs: Vec::new(),
        block: BlockContext {
            chain_id: 3,
            round: ROUND_PLACEHOLDER,
            block_gas_limit: BLOCK_GAS_LIMIT_PLACEHOLDER,
            sender: [0xaa; 32],
        },
    };
    let params = ExecutionParams {
        gas_limit: 1_000_000,
        entry: "invoke".to_owned(),
        static_context: false,
        call_depth: 0,
    };
    let executor = WasmExecutor::new();
    let code = fixture_code("abi_echo");
    let outcome = executor.execute(&mut host, &code, &bytes, &params).unwrap();
    assert_eq!(outcome.status, RECEIPT_STATUS_SUCCESS);
    assert_eq!(host.logs.len(), 1);
    assert_eq!(host.logs[0].data, bytes);
    assert_eq!(decode_call(function, &host.logs[0].data).unwrap(), args);
}

#[test]
fn wit_generation_is_byte_stable() {
    let fixture = fixture();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/abi.wit");
    let golden = fs::read_to_string(path)
        .expect("golden WIT must be readable")
        .replace("\r\n", "\n");
    assert_eq!(generate_wit(&fixture.abi).unwrap(), golden);
}

#[test]
fn malformed_abi_is_typed_reject() {
    let mut invalid = fixture();

    invalid.abi.version = 99;
    assert_eq!(
        validate_document(&invalid.abi),
        Err(AbiError::InvalidVersion {
            found: 99,
            expected: 1
        })
    );
    invalid.abi.version = 1;

    invalid.abi.functions[1].name = "transfer".to_owned();
    assert!(matches!(
        validate_document(&invalid.abi),
        Err(AbiError::DuplicateName { .. })
    ));

    let mut oversized = fixture();
    oversized.abi.functions[0].inputs[0].ty = AbiTypeSpec::FixedMap {
        key: Box::new(AbiTypeSpec::Bool),
        value: Box::new(AbiTypeSpec::Bool),
        len: u32::MAX,
    };
    assert!(matches!(
        validate_document(&oversized.abi),
        Err(AbiError::LimitExceeded { .. })
    ));

    let valid = fixture();
    assert!(matches!(
        function(&valid.abi, "unknown"),
        Err(AbiError::UnknownFunction { .. })
    ));

    let function = function(&valid.abi, &valid.call.function).unwrap();
    assert!(matches!(
        encode_call(function, &[]),
        Err(AbiError::Codec(_))
    ));
}
