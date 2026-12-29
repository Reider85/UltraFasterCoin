use std::collections::BTreeMap;

use arbitrary::{Arbitrary, Unstructured};
use ufc_core::{
    economics::BLOCK_GAS_LIMIT,
    serialize::MAX_STORAGE_VALUE_LEN,
    vm_traits::{
        BlockContext, CallKind, CallOutcome, CallRequest, ExecutionOutcome, ExecutionParams, Executor,
        Host, HostError, Log, VmError, ROUND_PLACEHOLDER,
    },
};
use ufc_vm_wasm::WasmExecutor;

const FIXTURE_WAT: &[&str] = &[
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/storage_roundtrip.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/emit_log.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/abi_echo.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/call_contract.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/delegatecall.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/staticcall.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/reentrant_call.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/write_then_call.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/write_then_hash.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/revert.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/read_only.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/static_violation.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/storage_limit.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/code_too_large.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/arith_overflow.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/arith_div_zero.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/crypto_hashes.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/secp_verify.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/bls_verify.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/block_context.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/gas_left.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/gas_left_value.wat"),
    include_str!("../../../crates/ufc-vm-wasm/tests/fixtures/precompile_call.wat"),
];

const MAX_SLOTS: usize = 32;
const MAX_LOGS: usize = 16;
const MAX_CALL_DEPTH: u32 = 32;
const ADDRESS: [u8; 32] = [0x11; 32];
const CALLEE: [u8; 32] = [0x22; 32];

pub struct FuzzHost<'a> {
    storage: BTreeMap<([u8; 32], [u8; 32]), [u8; MAX_STORAGE_VALUE_LEN]>,
    logs: Vec<Log>,
    code: &'a [u8],
    executor: &'a WasmExecutor,
    block: BlockContext,
}

impl<'a> FuzzHost<'a> {
    pub fn new(code: &'a [u8], executor: &'a WasmExecutor) -> Self {
        Self {
            storage: BTreeMap::new(),
            logs: Vec::new(),
            code,
            executor,
            block: BlockContext {
                chain_id: 3,
                round: ROUND_PLACEHOLDER,
                block_gas_limit: BLOCK_GAS_LIMIT,
                sender: [0xaa; 32],
            },
        }
    }

    pub fn storage_len(&self) -> usize {
        self.storage.len()
    }

    pub fn logs_len(&self) -> usize {
        self.logs.len()
    }

    fn bounded_value(value: &[u8]) -> Result<[u8; MAX_STORAGE_VALUE_LEN], HostError> {
        if value.len() > MAX_STORAGE_VALUE_LEN {
            return Err(HostError::Other("storage value exceeds 32 bytes".to_string()));
        }
        let mut out = [0u8; MAX_STORAGE_VALUE_LEN];
        out[..value.len()].copy_from_slice(value);
        Ok(out)
    }
}

impl Host for FuzzHost<'_> {
    fn contract_address(&self) -> [u8; 32] {
        ADDRESS
    }

    fn block_context(&self) -> &BlockContext {
        &self.block
    }

    fn storage_read(&self, key: &[u8; 32]) -> Option<Vec<u8>> {
        self.storage
            .get(&(ADDRESS, *key))
            .map(|value| value.to_vec())
    }

    fn storage_write(&mut self, key: [u8; 32], value: &[u8]) -> Result<(), HostError> {
        if self.storage.len() >= MAX_SLOTS && !self.storage.contains_key(&(ADDRESS, key)) {
            return Err(HostError::Other("fuzz storage slot limit".to_string()));
        }
        let bounded = Self::bounded_value(value)?;
        self.storage.insert((ADDRESS, key), bounded);
        Ok(())
    }

    fn emit_log(&mut self, log: Log) -> Result<(), HostError> {
        if self.logs.len() >= MAX_LOGS {
            return Err(HostError::Other("fuzz log limit".to_string()));
        }
        self.logs.push(log);
        Ok(())
    }

    fn code_at(&self, address: &[u8; 32]) -> Option<Vec<u8>> {
        if *address == CALLEE || *address == ADDRESS {
            Some(self.code.to_vec())
        } else {
            None
        }
    }

    fn call(&mut self, request: CallRequest) -> Result<CallOutcome, HostError> {
        if request.call_depth >= MAX_CALL_DEPTH {
            return Err(HostError::OutOfGas);
        }
        if request.callee != CALLEE && request.callee != ADDRESS {
            return Err(HostError::CodeNotFound(request.callee));
        }
        let context = ExecutionParams {
            gas_limit: request.gas_limit,
            entry: "invoke".to_string(),
            static_context: request.kind == CallKind::StaticCall,
            call_depth: request.call_depth,
        };
        let code = self.code;
        let result = self.executor.execute(self, code, &request.input, &context);
        match result {
            Ok(outcome) => Ok(CallOutcome {
                status: outcome.status,
                output: outcome.output,
                logs: outcome.logs,
                gas_used: outcome.gas_used,
            }),
            Err(VmError::OutOfGas { .. }) => Err(HostError::OutOfGas),
            Err(_) => Ok(CallOutcome {
                status: ufc_core::serialize::RECEIPT_STATUS_FAILURE,
                output: Vec::new(),
                logs: Vec::new(),
                gas_used: request.gas_limit,
            }),
        }
    }
}

pub fn fixture(id: u8) -> Vec<u8> {
    let wat = FIXTURE_WAT[usize::from(id) % FIXTURE_WAT.len()];
    wat::parse_str(wat).unwrap_or_default()
}

pub fn with_execution<R>(
    fixture_id: u8,
    gas_limit: u64,
    input: &[u8],
    static_context: bool,
    call_depth: u32,
    f: impl FnOnce(Result<ExecutionOutcome, VmError>, &FuzzHost<'_>) -> R,
) -> R {
    let executor = WasmExecutor::new();
    let code = fixture(fixture_id);
    let mut host = FuzzHost::new(&code, &executor);
    let params = ExecutionParams {
        gas_limit,
        entry: "invoke".to_string(),
        static_context,
        call_depth,
    };
    let result = executor.execute(&mut host, &code, input, &params);
    if let Ok(outcome) = &result {
        assert!(outcome.gas_used <= gas_limit);
    }
    assert!(host.storage_len() <= MAX_SLOTS);
    assert!(host.logs_len() <= MAX_LOGS);
    f(result, &host)
}

#[derive(Arbitrary, Debug)]
struct HostInput {
    fixture_id: u8,
    gas_limit: u64,
    static_context: bool,
    call_depth: u32,
    data: Vec<u8>,
}

#[derive(Arbitrary, Debug)]
struct GasInput {
    fixture_id: u8,
    gas_limit: u64,
    call_depth: u32,
    data: Vec<u8>,
}

pub fn run_vm_host_functions(data: &[u8]) {
    let Ok(input) = HostInput::arbitrary(&mut Unstructured::new(data)) else {
        return;
    };
    with_execution(
        input.fixture_id,
        input.gas_limit,
        &input.data,
        input.static_context,
        input.call_depth,
        |result, _host| match result {
            Ok(_) => {}
            Err(VmError::OutOfGas { limit, used }) => assert!(used <= limit),
            Err(_) => {}
        },
    );
}

pub fn run_gas_metering(data: &[u8]) {
    let Ok(input) = GasInput::arbitrary(&mut Unstructured::new(data)) else {
        return;
    };
    with_execution(
        input.fixture_id,
        input.gas_limit,
        &input.data,
        false,
        input.call_depth,
        |result, host| {
            if let Err(VmError::OutOfGas { limit, used }) = result {
                assert!(used <= limit);
                assert_eq!(host.storage_len(), 0, "OutOfGas must revert storage");
                assert_eq!(host.logs_len(), 0, "OutOfGas must revert logs");
            }
        },
    );
}

pub fn run_abi_codec(data: &[u8]) {
    use ufc_core::abi_codec::{
        decode_abi_call, encode_abi_call, verify_abi_selector, verify_abi_types, AbiType, AbiValue,
    };
    if let Ok(call) = decode_abi_call(data) {
        assert_eq!(encode_abi_call(&call.selector, &call.args), data);
        let _ = verify_abi_selector(&call, &call.selector);
        let _ = verify_abi_types(&call, &vec![AbiType::Bytes; call.args.len().min(16)]);
    }
    let selector = [data.first().copied().unwrap_or(0); 4];
    let synthetic = encode_abi_call(
        &selector,
        &[AbiValue::Bytes(data.iter().copied().take(4096).collect())],
    );
    let decoded = decode_abi_call(&synthetic).expect("synthetic canonical call decodes");
    assert_eq!(encode_abi_call(&decoded.selector, &decoded.args), synthetic);
}

#[cfg(test)]
mod smoke {
    use std::time::{Duration, Instant};

    fn run_smoke(name: &str, target: fn(&[u8])) {
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut iterations = 0u64;
        while Instant::now() < deadline {
            let mut bytes = [0u8; 192];
            for chunk in bytes.chunks_mut(8) {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                chunk.copy_from_slice(&state.to_le_bytes());
            }
            let len = usize::try_from(state % (bytes.len() as u64)).unwrap_or(0) + 1;
            target(&bytes[..len]);
            iterations += 1;
        }
        assert!(iterations > 0, "{name} must execute at least one input");
    }

    #[test]
    fn smoke_vm_host_functions_60s() {
        run_smoke("vm_host_functions", super::run_vm_host_functions);
    }

    #[test]
    fn smoke_gas_metering_60s() {
        run_smoke("gas_metering", super::run_gas_metering);
    }

    #[test]
    fn smoke_abi_codec_60s() {
        run_smoke("abi_codec", super::run_abi_codec);
    }
}

