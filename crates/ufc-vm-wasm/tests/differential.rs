//! Differential testing: wasmi (`ufc-vm-wasm`) против wasmtime (test-only).
//!
//! ARCHITECT §3.17, ADR-0007, P1-10 (UFC-037). Одна и та же последовательность
//! вызовов исполняется на обоих движках; status, storage-эффекты и логи обязаны
//! совпадать. `gas_used` МОЖЕТ расходиться (разные таблицы стоимости
//! инструкций), поэтому сравнение gas отключено константой
//! [`COMPARE_GAS_USED`], а проверяется только upper bound `gas_used <= gas_limit`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use ufc_core::{
    abi_codec::{encode_abi_call, AbiValue},
    economics::BLOCK_GAS_LIMIT,
    serialize::{MAX_CODE_LEN, RECEIPT_STATUS_FAILURE, RECEIPT_STATUS_SUCCESS},
    vm_traits::{
        BlockContext, CallKind, CallOutcome, CallRequest, ExecutionOutcome, ExecutionParams,
        Executor, Host, HostError, Log, VmError, ROUND_PLACEHOLDER,
    },
};
use ufc_vm_wasm::{
    abi::MAX_HOST_BUFFER,
    gas::{fuel_to_gas, gas_to_fuel},
    gas_weights::{HostFunction, PRECOMPILE_CALL_BASE_WEIGHT},
    host::{
        ABSENT, BLOCK_CONTEXT_LEN, BLS_DST, BLS_PUBKEY_LEN, BLS_SIGNATURE_LEN, HOST_MODULE,
        STATUS_FAIL, STATUS_OK,
    },
    limits, precompiles, WasmExecutor,
};
use wasmtime::{Caller, Config, Engine, Extern, Linker, Memory, Module, OptLevel, Store, Trap};

/// Разные движки имеют разные таблицы стоимости инструкций: `gas_used`
/// сравнению не подлежит (P1-10), сравниваются status/эффекты/логи.
const COMPARE_GAS_USED: bool = false;

const CONTRACT: [u8; 32] = [0x11; 32];
const CALLEE: [u8; 32] = [0x22; 32];
const DELEGATE_CALLEE: [u8; 32] = [0x33; 32];
const INPUT_PTR: u32 = 0;

struct HostCtx {
    host: *mut (dyn Host + 'static),
    writes: Vec<([u8; 32], Vec<u8>)>,
    logs: Vec<Log>,
    static_ctx: bool,
    gas_limit: u64,
    error: Option<VmError>,
    call_depth: u32,
    storage_used: usize,
}

impl HostCtx {
    fn new(host: &mut dyn Host, static_ctx: bool, gas_limit: u64, call_depth: u32) -> Self {
        let ptr = host as *mut dyn Host;
        let host = unsafe { std::mem::transmute::<*mut dyn Host, *mut (dyn Host + 'static)>(ptr) };
        Self {
            host,
            writes: Vec::new(),
            logs: Vec::new(),
            static_ctx,
            gas_limit,
            error: None,
            call_depth,
            storage_used: 0,
        }
    }

    fn host_ref(&self) -> &(dyn Host + 'static) {
        unsafe { &*self.host }
    }

    fn host_mut(&mut self) -> &mut (dyn Host + 'static) {
        unsafe { &mut *self.host }
    }

    fn buffer_write(&mut self, key: [u8; 32], value: Vec<u8>) -> Result<(), VmError> {
        let next = limits::add_storage_bytes(self.storage_used, value.len())?;
        self.writes.push((key, value));
        self.storage_used = next;
        Ok(())
    }

    fn read_slot(&self, key: &[u8; 32]) -> Option<Vec<u8>> {
        self.writes
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .or_else(|| self.host_ref().storage_read(key))
    }

    fn commit(self) -> Result<Vec<Log>, VmError> {
        let host = unsafe { &mut *self.host };
        for (key, value) in &self.writes {
            host.storage_write(*key, value)?;
        }
        for log in &self.logs {
            host.emit_log(log.clone())?;
        }
        Ok(self.logs)
    }
}

fn trap<T>(caller: &mut Caller<'_, HostCtx>, error: VmError) -> Result<T, wasmtime::Error> {
    caller.data_mut().error = Some(error.clone());
    Err(wasmtime::Error::new(error))
}

fn trap_err(caller: &mut Caller<'_, HostCtx>, error: VmError) -> wasmtime::Error {
    trap::<()>(caller, error).unwrap_err()
}

fn host_memory(caller: &mut Caller<'_, HostCtx>) -> Result<Memory, VmError> {
    caller
        .get_export("memory")
        .and_then(Extern::into_memory)
        .ok_or_else(|| VmError::MissingExport {
            name: "memory".to_string(),
        })
}

fn read_bytes(caller: &mut Caller<'_, HostCtx>, ptr: u32, len: u32) -> Result<Vec<u8>, VmError> {
    let len_usize = usize::try_from(len).map_err(|_| VmError::MemoryBounds { ptr, len })?;
    if len_usize > MAX_HOST_BUFFER {
        return Err(VmError::LimitExceeded {
            field: "host_buffer",
            len: len_usize,
            max: MAX_HOST_BUFFER,
        });
    }
    let memory = host_memory(caller)?;
    let mut bytes = vec![0u8; len_usize];
    memory
        .read(
            &*caller,
            usize::try_from(ptr).unwrap_or(usize::MAX),
            &mut bytes,
        )
        .map_err(|_| VmError::MemoryBounds { ptr, len })?;
    Ok(bytes)
}

fn write_bytes(caller: &mut Caller<'_, HostCtx>, ptr: u32, bytes: &[u8]) -> Result<(), VmError> {
    if bytes.len() > MAX_HOST_BUFFER {
        return Err(VmError::LimitExceeded {
            field: "host_buffer",
            len: bytes.len(),
            max: MAX_HOST_BUFFER,
        });
    }
    let memory = host_memory(caller)?;
    memory
        .write(
            &mut *caller,
            usize::try_from(ptr).unwrap_or(usize::MAX),
            bytes,
        )
        .map_err(|_| VmError::MemoryBounds {
            ptr,
            len: u32::try_from(bytes.len()).unwrap_or(u32::MAX),
        })
}

fn read_key(
    caller: &mut Caller<'_, HostCtx>,
    ptr: u32,
    function: &'static str,
) -> Result<[u8; 32], VmError> {
    let bytes = read_bytes(caller, ptr, 32)?;
    if bytes.len() != 32 {
        return Err(VmError::InvalidInput {
            function,
            reason: "expected 32-byte key",
        });
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&bytes);
    Ok(key)
}

fn charge(caller: &mut Caller<'_, HostCtx>, gas: u64) -> Result<(), wasmtime::Error> {
    let Some(fuel) = gas_to_fuel(gas) else {
        return trap_out_of_gas(caller);
    };
    let remaining = caller
        .get_fuel()
        .map_err(|e| wasmtime::Error::msg(e.to_string()))?;
    if fuel > remaining {
        let limit = caller.data().gas_limit;
        let used = limit.saturating_sub(fuel_to_gas(remaining));
        caller
            .set_fuel(0)
            .map_err(|e| wasmtime::Error::msg(e.to_string()))?;
        return trap(
            caller,
            VmError::OutOfGas {
                limit,
                used: used.min(limit),
            },
        );
    }
    caller
        .set_fuel(remaining - fuel)
        .map_err(|e| wasmtime::Error::msg(e.to_string()))
}

fn trap_out_of_gas<T>(caller: &mut Caller<'_, HostCtx>) -> Result<T, wasmtime::Error> {
    let limit = caller.data().gas_limit;
    caller
        .set_fuel(0)
        .map_err(|e| wasmtime::Error::msg(e.to_string()))?;
    trap(caller, VmError::OutOfGas { limit, used: limit })
}

fn remaining_gas(caller: &Caller<'_, HostCtx>) -> Result<u64, wasmtime::Error> {
    caller
        .get_fuel()
        .map(fuel_to_gas)
        .map_err(|e| wasmtime::Error::msg(e.to_string()))
}

fn remaining_gas_i32(caller: &Caller<'_, HostCtx>) -> Result<i32, wasmtime::Error> {
    Ok(i32::try_from(remaining_gas(caller)?).unwrap_or(i32::MAX))
}

fn do_call(
    caller: &mut Caller<'_, HostCtx>,
    kind: CallKind,
    callee_ptr: u32,
    input_ptr: u32,
    input_len: u32,
    out_ptr: u32,
    out_cap: u32,
) -> Result<i32, wasmtime::Error> {
    charge(caller, HostFunction::Call.weight())?;
    let callee = match read_key(caller, callee_ptr, "call") {
        Ok(key) => key,
        Err(err) => return trap(caller, err),
    };
    let input = match read_bytes(caller, input_ptr, input_len) {
        Ok(bytes) => bytes,
        Err(err) => return trap(caller, err),
    };
    let gas_limit = limits::eip150_gas_limit(remaining_gas(caller)?);
    let call_depth = match limits::next_depth(caller.data().call_depth) {
        Ok(depth) => depth,
        Err(err) => return trap(caller, err),
    };
    let outcome = {
        let ctx = caller.data_mut();
        match ctx.host_mut().call(CallRequest {
            kind,
            callee,
            input,
            gas_limit,
            call_depth,
        }) {
            Ok(outcome) => outcome,
            Err(HostError::OutOfGas) => return trap_out_of_gas(caller),
            Err(err) => return trap(caller, VmError::Host(err)),
        }
    };
    charge(caller, outcome.gas_used)?;
    let cap = usize::try_from(out_cap).unwrap_or(usize::MAX);
    if outcome.output.len() > cap {
        return trap(
            caller,
            VmError::LimitExceeded {
                field: "call_output",
                len: outcome.output.len(),
                max: cap,
            },
        );
    }
    if let Err(err) = write_bytes(caller, out_ptr, &outcome.output) {
        return trap(caller, err);
    }
    if !outcome.logs.is_empty() {
        caller.data_mut().logs.extend(outcome.logs);
    }
    Ok(if outcome.status == RECEIPT_STATUS_SUCCESS {
        STATUS_OK
    } else {
        STATUS_FAIL
    })
}

fn register(linker: &mut Linker<HostCtx>) -> Result<(), VmError> {
    let err = |e: wasmtime::Error| VmError::Instantiation(e.to_string());

    linker
        .func_wrap(
            HOST_MODULE,
            "secp256k1_verify",
            |mut caller: Caller<'_, HostCtx>,
             hash_ptr: u32,
             sig_ptr: u32,
             pubkey_ptr: u32|
             -> Result<i32, wasmtime::Error> {
                charge(&mut caller, HostFunction::Secp256k1Verify.weight())?;
                let hash = read_key(&mut caller, hash_ptr, "secp256k1_verify")
                    .map_err(|e| trap_err(&mut caller, e))?;
                let sig =
                    read_bytes(&mut caller, sig_ptr, 65).map_err(|e| trap_err(&mut caller, e))?;
                let pubkey = read_bytes(&mut caller, pubkey_ptr, 33)
                    .map_err(|e| trap_err(&mut caller, e))?;
                use secp256k1::{
                    ecdsa::{RecoverableSignature, RecoveryId},
                    Message, PublicKey, Secp256k1,
                };
                let parsed = (|| -> Result<bool, VmError> {
                    let recovery = RecoveryId::try_from(i32::from(sig[0])).map_err(|_| {
                        VmError::InvalidInput {
                            function: "secp256k1_verify",
                            reason: "bad recovery id",
                        }
                    })?;
                    let signature = RecoverableSignature::from_compact(&sig[1..], recovery)
                        .map_err(|_| VmError::InvalidInput {
                            function: "secp256k1_verify",
                            reason: "bad signature",
                        })?;
                    let pk = PublicKey::from_slice(&pubkey).map_err(|_| VmError::InvalidInput {
                        function: "secp256k1_verify",
                        reason: "bad public key",
                    })?;
                    let secp = Secp256k1::verification_only();
                    Ok(secp
                        .verify_ecdsa(&Message::from_digest(hash), &signature.to_standard(), &pk)
                        .is_ok())
                })();
                match parsed {
                    Ok(true) => Ok(STATUS_OK),
                    Ok(false) => Ok(STATUS_FAIL),
                    Err(e) => trap(&mut caller, e),
                }
            },
        )
        .map_err(err)?;

    linker
        .func_wrap(
            HOST_MODULE,
            "bls_verify",
            |mut caller: Caller<'_, HostCtx>,
             msg_ptr: u32,
             msg_len: u32,
             sig_ptr: u32,
             pubkey_ptr: u32|
             -> Result<i32, wasmtime::Error> {
                charge(&mut caller, HostFunction::BlsVerify.weight())?;
                let msg = read_bytes(&mut caller, msg_ptr, msg_len)
                    .map_err(|e| trap_err(&mut caller, e))?;
                let sig = read_bytes(&mut caller, sig_ptr, BLS_SIGNATURE_LEN)
                    .map_err(|e| trap_err(&mut caller, e))?;
                let pubkey = read_bytes(&mut caller, pubkey_ptr, BLS_PUBKEY_LEN)
                    .map_err(|e| trap_err(&mut caller, e))?;
                use blst::{
                    min_pk::{PublicKey, Signature},
                    BLST_ERROR,
                };
                let valid = Signature::from_bytes(&sig)
                    .ok()
                    .zip(PublicKey::from_bytes(&pubkey).ok())
                    .map(|(signature, pk)| {
                        signature.verify(true, &msg, BLS_DST, &[], &pk, true)
                            == BLST_ERROR::BLST_SUCCESS
                    })
                    .unwrap_or(false);
                Ok(if valid { STATUS_OK } else { STATUS_FAIL })
            },
        )
        .map_err(err)?;

    linker
        .func_wrap(
            HOST_MODULE,
            "blake3",
            |mut caller: Caller<'_, HostCtx>,
             ptr: u32,
             len: u32,
             out_ptr: u32|
             -> Result<(), wasmtime::Error> {
                charge(&mut caller, HostFunction::Blake3.weight())?;
                let bytes =
                    read_bytes(&mut caller, ptr, len).map_err(|e| trap_err(&mut caller, e))?;
                let digest = blake3::hash(&bytes);
                write_bytes(&mut caller, out_ptr, digest.as_bytes())
                    .map_err(|e| trap_err(&mut caller, e))
            },
        )
        .map_err(err)?;

    linker
        .func_wrap(
            HOST_MODULE,
            "keccak",
            |mut caller: Caller<'_, HostCtx>,
             ptr: u32,
             len: u32,
             out_ptr: u32|
             -> Result<(), wasmtime::Error> {
                charge(&mut caller, HostFunction::Keccak.weight())?;
                let bytes =
                    read_bytes(&mut caller, ptr, len).map_err(|e| trap_err(&mut caller, e))?;
                use tiny_keccak::{Hasher, Keccak};
                let mut hasher = Keccak::v256();
                hasher.update(&bytes);
                let mut digest = [0u8; 32];
                hasher.finalize(&mut digest);
                write_bytes(&mut caller, out_ptr, &digest).map_err(|e| trap_err(&mut caller, e))
            },
        )
        .map_err(err)?;

    linker
        .func_wrap(
            HOST_MODULE,
            "storage_read",
            |mut caller: Caller<'_, HostCtx>,
             key_ptr: u32,
             out_ptr: u32,
             out_cap: u32|
             -> Result<i32, wasmtime::Error> {
                charge(&mut caller, HostFunction::StorageRead.weight())?;
                let key = read_key(&mut caller, key_ptr, "storage_read")
                    .map_err(|e| trap_err(&mut caller, e))?;
                let value = match caller.data().read_slot(&key) {
                    Some(value) => value,
                    None => return Ok(ABSENT),
                };
                let cap = usize::try_from(out_cap).unwrap_or(usize::MAX);
                if value.len() > cap {
                    return trap(
                        &mut caller,
                        VmError::LimitExceeded {
                            field: "storage_read_output",
                            len: value.len(),
                            max: cap,
                        },
                    );
                }
                write_bytes(&mut caller, out_ptr, &value).map_err(|e| trap_err(&mut caller, e))?;
                Ok(i32::try_from(value.len()).unwrap_or(i32::MAX))
            },
        )
        .map_err(err)?;

    linker
        .func_wrap(
            HOST_MODULE,
            "storage_write",
            |mut caller: Caller<'_, HostCtx>,
             key_ptr: u32,
             val_ptr: u32,
             val_len: u32|
             -> Result<(), wasmtime::Error> {
                charge(&mut caller, HostFunction::StorageWrite.weight())?;
                let key = read_key(&mut caller, key_ptr, "storage_write")
                    .map_err(|e| trap_err(&mut caller, e))?;
                let value = read_bytes(&mut caller, val_ptr, val_len)
                    .map_err(|e| trap_err(&mut caller, e))?;
                let ctx = caller.data_mut();
                if ctx.static_ctx {
                    return trap(&mut caller, VmError::Host(HostError::StaticWriteDenied));
                }
                if let Err(e) = ctx.buffer_write(key, value) {
                    return trap(&mut caller, e);
                }
                Ok(())
            },
        )
        .map_err(err)?;

    for (name, kind) in [
        ("call", CallKind::Call),
        ("delegatecall", CallKind::DelegateCall),
        ("staticcall", CallKind::StaticCall),
    ] {
        linker
            .func_wrap(
                HOST_MODULE,
                name,
                move |mut caller: Caller<'_, HostCtx>,
                      callee_ptr: u32,
                      input_ptr: u32,
                      input_len: u32,
                      out_ptr: u32,
                      out_cap: u32|
                      -> Result<i32, wasmtime::Error> {
                    do_call(
                        &mut caller,
                        kind,
                        callee_ptr,
                        input_ptr,
                        input_len,
                        out_ptr,
                        out_cap,
                    )
                },
            )
            .map_err(err)?;
    }

    linker
        .func_wrap(
            HOST_MODULE,
            "block_context",
            |mut caller: Caller<'_, HostCtx>, out_ptr: u32| -> Result<(), wasmtime::Error> {
                charge(&mut caller, HostFunction::BlockContext.weight())?;
                let context = caller.data().host_ref().block_context().clone();
                let mut bytes = Vec::with_capacity(BLOCK_CONTEXT_LEN as usize);
                bytes.extend_from_slice(&context.chain_id.to_le_bytes());
                bytes.extend_from_slice(&context.round.to_le_bytes());
                bytes.extend_from_slice(&context.block_gas_limit.to_le_bytes());
                bytes.extend_from_slice(&context.sender);
                write_bytes(&mut caller, out_ptr, &bytes).map_err(|e| trap_err(&mut caller, e))
            },
        )
        .map_err(err)?;

    linker
        .func_wrap(
            HOST_MODULE,
            "gas_left",
            |mut caller: Caller<'_, HostCtx>| -> Result<i32, wasmtime::Error> {
                charge(&mut caller, HostFunction::GasLeft.weight())?;
                remaining_gas_i32(&caller)
            },
        )
        .map_err(err)?;

    linker
        .func_wrap(
            HOST_MODULE,
            "emit_log",
            |mut caller: Caller<'_, HostCtx>, ptr: u32, len: u32| -> Result<(), wasmtime::Error> {
                charge(&mut caller, HostFunction::EmitLog.weight())?;
                let data =
                    read_bytes(&mut caller, ptr, len).map_err(|e| trap_err(&mut caller, e))?;
                let log = {
                    let ctx = caller.data_mut();
                    if ctx.static_ctx {
                        return trap(&mut caller, VmError::Host(HostError::StaticLogDenied));
                    }
                    Log {
                        address: ctx.host_ref().contract_address(),
                        data,
                    }
                };
                caller.data_mut().logs.push(log);
                Ok(())
            },
        )
        .map_err(err)?;

    linker
        .func_wrap(
            HOST_MODULE,
            "precompile_call",
            |mut caller: Caller<'_, HostCtx>,
             id: i32,
             input_ptr: u32,
             input_len: u32,
             out_ptr: u32,
             out_cap: u32|
             -> Result<i32, wasmtime::Error> {
                let id = match u8::try_from(id) {
                    Ok(id) => id,
                    Err(_) => {
                        return trap(
                            &mut caller,
                            VmError::InvalidInput {
                                function: "precompile_call",
                                reason: "invalid precompile id",
                            },
                        )
                    }
                };
                let weight = match precompiles::gas_weight(id) {
                    Ok(weight) => weight.saturating_add(PRECOMPILE_CALL_BASE_WEIGHT),
                    Err(e) => return trap(&mut caller, e.into_vm_error()),
                };
                charge(&mut caller, weight)?;
                let input = read_bytes(&mut caller, input_ptr, input_len)
                    .map_err(|e| trap_err(&mut caller, e))?;
                let output = match precompiles::call(id, &input) {
                    Ok(bytes) => bytes,
                    Err(e) => return trap(&mut caller, e.into_vm_error()),
                };
                let cap = usize::try_from(out_cap).unwrap_or(usize::MAX);
                if output.len() > cap {
                    return trap(
                        &mut caller,
                        VmError::LimitExceeded {
                            field: "precompile_output",
                            len: output.len(),
                            max: cap,
                        },
                    );
                }
                write_bytes(&mut caller, out_ptr, &output).map_err(|e| trap_err(&mut caller, e))?;
                Ok(i32::try_from(output.len()).unwrap_or(i32::MAX))
            },
        )
        .map_err(err)?;

    Ok(())
}

#[derive(Debug, Clone)]
struct WasmtimeExecutor {
    engine: Engine,
    subset_engine: wasmi::Engine,
}

impl WasmtimeExecutor {
    fn new() -> Self {
        let mut config = Config::new();
        config
            .consume_fuel(true)
            .cranelift_opt_level(OptLevel::None)
            .wasm_multi_memory(false)
            .wasm_tail_call(false)
            .wasm_simd(false)
            .wasm_relaxed_simd(false)
            .wasm_memory64(false);
        let mut subset_config = wasmi::Config::default();
        subset_config
            .floats(false)
            .allow_start_fn(false)
            .consume_fuel(true)
            .wasm_multi_memory(false)
            .wasm_tail_call(false)
            .wasm_reference_types(false);
        Self {
            engine: Engine::new(&config).unwrap(),
            subset_engine: wasmi::Engine::new(&subset_config),
        }
    }
}

impl Executor for WasmtimeExecutor {
    fn execute(
        &self,
        host: &mut dyn Host,
        code: &[u8],
        input: &[u8],
        params: &ExecutionParams,
    ) -> Result<ExecutionOutcome, VmError> {
        if code.len() > MAX_CODE_LEN {
            return Err(VmError::CodeTooLarge {
                len: code.len(),
                max: MAX_CODE_LEN,
            });
        }
        if params.call_depth >= limits::MAX_CALL_DEPTH {
            return Err(VmError::DepthLimitExceeded {
                depth: params.call_depth,
                max: limits::MAX_CALL_DEPTH,
            });
        }
        if input.len() > MAX_HOST_BUFFER {
            return Err(VmError::LimitExceeded {
                field: "input",
                len: input.len(),
                max: MAX_HOST_BUFFER,
            });
        }
        if params.entry != "invoke" {
            return Err(VmError::NotImplemented {
                feature: "custom entry function",
                issue: "UFC-028",
            });
        }

        wasmi::Module::new(&self.subset_engine, code)
            .map_err(|e| VmError::InvalidBytecode(e.to_string()))?;
        let module =
            Module::new(&self.engine, code).map_err(|e| VmError::InvalidBytecode(e.to_string()))?;
        let mut linker = Linker::<HostCtx>::new(&self.engine);
        register(&mut linker)?;
        let mut store = Store::new(
            &self.engine,
            HostCtx::new(
                host,
                params.static_context,
                params.gas_limit,
                params.call_depth,
            ),
        );
        let initial_fuel = gas_to_fuel(params.gas_limit).ok_or(VmError::OutOfGas {
            limit: params.gas_limit,
            used: params.gas_limit,
        })?;
        store.set_fuel(initial_fuel).map_err(|e| VmError::Invoke {
            function: "set_fuel".to_string(),
            reason: e.to_string(),
        })?;
        let instance = linker.instantiate(&mut store, &module).map_err(|e| {
            if e.downcast_ref::<Trap>() == Some(&Trap::OutOfFuel) {
                VmError::OutOfGas {
                    limit: params.gas_limit,
                    used: params.gas_limit,
                }
            } else {
                VmError::Instantiation(e.to_string())
            }
        })?;
        let memory =
            instance
                .get_memory(&mut store, "memory")
                .ok_or_else(|| VmError::MissingExport {
                    name: "memory".to_string(),
                })?;
        let entry = instance
            .get_export(&mut store, "invoke")
            .and_then(Extern::into_func)
            .ok_or_else(|| VmError::MissingExport {
                name: "invoke".to_string(),
            })?
            .typed::<(i32, i32), i32>(&mut store)
            .map_err(|e| VmError::Instantiation(e.to_string()))?;
        memory
            .write(&mut store, INPUT_PTR as usize, input)
            .map_err(|_| VmError::MemoryBounds {
                ptr: INPUT_PTR,
                len: u32::try_from(input.len()).unwrap_or(u32::MAX),
            })?;
        let call_result = entry.call(
            &mut store,
            (
                INPUT_PTR as i32,
                i32::try_from(input.len()).unwrap_or(i32::MAX),
            ),
        );
        let gas_used = params
            .gas_limit
            .saturating_sub(fuel_to_gas(store.get_fuel().unwrap_or(0)));
        let context = store.into_data();
        if let Some(error) = context.error {
            return Err(error);
        }
        let status = call_result.map_err(|error| {
            if error.downcast_ref::<Trap>() == Some(&Trap::OutOfFuel) {
                VmError::OutOfGas {
                    limit: params.gas_limit,
                    used: gas_used,
                }
            } else {
                VmError::Invoke {
                    function: params.entry.clone(),
                    reason: error.to_string(),
                }
            }
        })?;
        match status {
            s if s == i32::from(RECEIPT_STATUS_SUCCESS) => {
                let logs = context.commit()?;
                Ok(ExecutionOutcome {
                    status: RECEIPT_STATUS_SUCCESS,
                    output: Vec::new(),
                    logs,
                    gas_used,
                })
            }
            s if s == i32::from(RECEIPT_STATUS_FAILURE) => Err(VmError::ContractRevert),
            other => Err(VmError::InvalidInput {
                function: "invoke",
                reason: if other > 0 {
                    "unknown positive status"
                } else {
                    "unknown negative status"
                },
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EffectSnapshot {
    status: u8,
    error_class: &'static str,
    storage: BTreeMap<([u8; 32], [u8; 32]), Vec<u8>>,
    logs: Vec<([u8; 32], Vec<u8>)>,
}

fn error_class(error: &VmError) -> &'static str {
    match error {
        VmError::InvalidBytecode(_) => "InvalidBytecode",
        VmError::MissingImport { .. } => "MissingImport",
        VmError::MissingExport { .. } => "MissingExport",
        VmError::Instantiation(_) => "Instantiation",
        VmError::Invoke { .. } => "Invoke",
        VmError::ContractRevert => "ContractRevert",
        VmError::InvalidInput { .. } => "InvalidInput",
        VmError::MemoryBounds { .. } => "MemoryBounds",
        VmError::LimitExceeded { .. } => "LimitExceeded",
        VmError::CodeTooLarge { .. } => "CodeTooLarge",
        VmError::StorageLimitExceeded { .. } => "StorageLimitExceeded",
        VmError::DepthLimitExceeded { .. } => "DepthLimitExceeded",
        VmError::OutOfGas { .. } => "OutOfGas",
        VmError::Host(_) => "Host",
        VmError::NotImplemented { .. } => "NotImplemented",
    }
}

struct DiffHost<'a, E: Executor + ?Sized> {
    address: [u8; 32],
    storage: BTreeMap<([u8; 32], [u8; 32]), Vec<u8>>,
    codes: BTreeMap<[u8; 32], Vec<u8>>,
    block: BlockContext,
    logs: Vec<Log>,
    executor: &'a E,
}

impl<'a, E: Executor + ?Sized> DiffHost<'a, E> {
    fn new(executor: &'a E) -> Self {
        let mut codes = BTreeMap::new();
        codes.insert(CONTRACT, fixture("storage_roundtrip"));
        codes.insert(CALLEE, fixture("read_only"));
        codes.insert(DELEGATE_CALLEE, fixture("storage_roundtrip"));
        Self {
            address: CONTRACT,
            storage: BTreeMap::new(),
            codes,
            block: BlockContext {
                chain_id: 3,
                round: ROUND_PLACEHOLDER,
                block_gas_limit: BLOCK_GAS_LIMIT,
                sender: [0xaa; 32],
            },
            logs: Vec::new(),
            executor,
        }
    }

    fn params(gas_limit: u64, static_context: bool) -> ExecutionParams {
        ExecutionParams {
            gas_limit,
            entry: "invoke".to_string(),
            static_context,
            call_depth: 0,
        }
    }

    fn run(
        &mut self,
        code: &[u8],
        input: &[u8],
        gas_limit: u64,
        static_context: bool,
    ) -> (Result<ExecutionOutcome, VmError>, EffectSnapshot) {
        let result =
            self.executor
                .execute(self, code, input, &Self::params(gas_limit, static_context));
        let snapshot = self.snapshot(&result);
        (result, snapshot)
    }

    fn snapshot(&self, result: &Result<ExecutionOutcome, VmError>) -> EffectSnapshot {
        EffectSnapshot {
            status: match result {
                Ok(outcome) => outcome.status,
                Err(_) => RECEIPT_STATUS_FAILURE,
            },
            error_class: match result {
                Ok(_) => "",
                Err(error) => error_class(error),
            },
            storage: self.storage.clone(),
            logs: self
                .logs
                .iter()
                .map(|log| (log.address, log.data.clone()))
                .collect(),
        }
    }
}

impl<E: Executor + ?Sized> Host for DiffHost<'_, E> {
    fn contract_address(&self) -> [u8; 32] {
        self.address
    }

    fn block_context(&self) -> &BlockContext {
        &self.block
    }

    fn storage_read(&self, key: &[u8; 32]) -> Option<Vec<u8>> {
        self.storage.get(&(self.address, *key)).cloned()
    }

    fn storage_write(&mut self, key: [u8; 32], value: &[u8]) -> Result<(), HostError> {
        self.storage.insert((self.address, key), value.to_vec());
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
        let code = self
            .codes
            .get(&request.callee)
            .cloned()
            .ok_or(HostError::CodeNotFound(request.callee))?;
        let previous_address = self.address;
        if request.kind != CallKind::DelegateCall {
            self.address = request.callee;
        }
        let mut context = Self::params(request.gas_limit, false);
        context.static_context = request.kind == CallKind::StaticCall;
        context.call_depth = request.call_depth;
        let log_start = self.logs.len();
        let result = self.executor.execute(self, &code, &request.input, &context);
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
            Err(error) => {
                let _ = error;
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

fn fixture(name: &str) -> Vec<u8> {
    wat::parse_file(format!("tests/fixtures/{name}.wat")).unwrap()
}

fn key(byte: u8) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = byte;
    key
}

fn precompile_input(id: u8) -> Vec<u8> {
    let golden: serde_json::Value =
        serde_json::from_str(include_str!("golden/precompiles.json")).unwrap();
    let cases = golden["vectors"].as_array().unwrap();
    let case = cases
        .iter()
        .find(|entry| entry["id"].as_u64() == Some(u64::from(id)))
        .unwrap();
    let mut input = vec![id];
    input.extend_from_slice(&hex::decode(case["input"].as_str().unwrap()).unwrap());
    input
}

struct Case {
    label: &'static str,
    code: Vec<u8>,
    input: Vec<u8>,
    gas_limit: u64,
    static_context: bool,
}

fn push_fixture(cases: &mut Vec<Case>, label: &'static str, name: &str, input: Vec<u8>) {
    cases.push(Case {
        label,
        code: fixture(name),
        input,
        gas_limit: 1_000_000,
        static_context: false,
    });
}

fn corpus() -> Vec<Case> {
    let mut cases = Vec::new();

    let mut storage_input = key(0x42).to_vec();
    storage_input.extend_from_slice(b"deadbeef");
    push_fixture(
        &mut cases,
        "storage_roundtrip",
        "storage_roundtrip",
        storage_input,
    );
    push_fixture(
        &mut cases,
        "emit_log",
        "emit_log",
        b"differential-log".to_vec(),
    );
    push_fixture(
        &mut cases,
        "abi_echo",
        "abi_echo",
        encode_abi_call(
            &[0xde, 0xad, 0xbe, 0xef],
            &[
                AbiValue::U256([1u8; 32]),
                AbiValue::Bytes(b"payload".to_vec()),
                AbiValue::Bool(true),
                AbiValue::Address([0x77; 32]),
                AbiValue::String("ufc".to_string()),
            ],
        ),
    );

    let mut call_input = CALLEE.to_vec();
    call_input.extend_from_slice(b"ping");
    push_fixture(&mut cases, "call_contract", "call_contract", call_input);

    let mut delegate_input = DELEGATE_CALLEE.to_vec();
    let mut delegate_key = key(0x55);
    delegate_key[0] = 0x55;
    delegate_input.extend_from_slice(&delegate_key);
    delegate_input.extend_from_slice(b"delegate");
    push_fixture(
        &mut cases,
        "delegatecall_keeps_caller_storage",
        "delegatecall",
        delegate_input,
    );

    let mut static_input = CALLEE.to_vec();
    static_input.extend_from_slice(b"read");
    push_fixture(
        &mut cases,
        "staticcall_read_only",
        "staticcall",
        static_input,
    );

    cases.push(Case {
        label: "static_write_denied",
        code: fixture("static_violation"),
        input: Vec::new(),
        gas_limit: 1_000_000,
        static_context: true,
    });

    let mut revert_input = key(0x66).to_vec();
    revert_input.extend_from_slice(b"rolled-back");
    push_fixture(
        &mut cases,
        "revert_rolls_back_storage",
        "revert",
        revert_input,
    );

    let mut write_call_input = CALLEE.to_vec();
    write_call_input.extend_from_slice(b"ignored");
    push_fixture(
        &mut cases,
        "write_then_call",
        "write_then_call",
        write_call_input,
    );
    push_fixture(&mut cases, "write_then_hash", "write_then_hash", Vec::new());
    push_fixture(
        &mut cases,
        "crypto_hashes",
        "crypto_hashes",
        b"abc".to_vec(),
    );

    let mut secp_input = Vec::new();
    secp_input.extend_from_slice(&[0x11u8; 32]);
    secp_input.extend_from_slice(&[0u8; 65]);
    secp_input.extend_from_slice(&[0u8; 33]);
    push_fixture(
        &mut cases,
        "secp256k1_verify_invalid",
        "secp_verify",
        secp_input,
    );

    let mut bls_input = vec![0x22u8; 32];
    bls_input.extend_from_slice(&[0u8; 96]);
    bls_input.extend_from_slice(&[0u8; 48]);
    push_fixture(&mut cases, "bls_verify_invalid", "bls_verify", bls_input);

    push_fixture(&mut cases, "block_context", "block_context", Vec::new());
    push_fixture(&mut cases, "gas_left", "gas_left", Vec::new());

    for id in 1..=6u8 {
        push_fixture(
            &mut cases,
            "precompile",
            "precompile_call",
            precompile_input(id),
        );
    }
    push_fixture(
        &mut cases,
        "precompile_unknown_id",
        "precompile_call",
        vec![0x7f, 0x01],
    );
    push_fixture(&mut cases, "arith_overflow", "arith_overflow", Vec::new());
    push_fixture(
        &mut cases,
        "arith_div_zero",
        "arith_div_zero",
        vec![0, 0, 0, 0],
    );
    push_fixture(&mut cases, "storage_limit", "storage_limit", Vec::new());
    push_fixture(&mut cases, "code_too_large", "code_too_large", Vec::new());

    cases.push(Case {
        label: "reentrant_call_hits_out_of_gas",
        code: fixture("reentrant_call"),
        input: vec![0, 0, 0, 0],
        gas_limit: 20_000,
        static_context: false,
    });
    cases.push(Case {
        label: "invalid_bytecode",
        code: b"\0asm\x01\0\0\0\xff".to_vec(),
        input: Vec::new(),
        gas_limit: 1_000_000,
        static_context: false,
    });
    cases.push(Case {
        label: "floats_rejected_by_subset",
        code: wat::parse_str(
            "(module (memory (export \"memory\") 1) \
             (func (export \"invoke\") (result i32) (i32.const 1) (drop (f32.const 1.0))))",
        )
        .unwrap(),
        input: Vec::new(),
        gas_limit: 1_000_000,
        static_context: false,
    });
    for name in [
        "simd_rejected",
        "relaxed_simd_rejected",
        "memory64_rejected",
    ] {
        cases.push(Case {
            label: name,
            code: fixture(name),
            input: Vec::new(),
            gas_limit: 1_000_000,
            static_context: false,
        });
    }
    cases.push(Case {
        label: "missing_invoke_export",
        code: wat::parse_str("(module (memory (export \"memory\") 1))").unwrap(),
        input: Vec::new(),
        gas_limit: 1_000_000,
        static_context: false,
    });
    cases.push(Case {
        label: "missing_memory_export",
        code: wat::parse_str("(module (func (export \"invoke\") (result i32) (i32.const 1)))")
            .unwrap(),
        input: Vec::new(),
        gas_limit: 1_000_000,
        static_context: false,
    });

    cases
}

#[test]
fn differential_corpus_matches_status_storage_and_logs() {
    let wasmi_executor = WasmExecutor::new();
    let wasmtime_executor = WasmtimeExecutor::new();
    let mut checked = 0usize;

    for case in corpus() {
        let mut wasmi_host = DiffHost::new(&wasmi_executor);
        let (wasmi_result, wasmi_effects) =
            wasmi_host.run(&case.code, &case.input, case.gas_limit, case.static_context);
        let mut wasmtime_host = DiffHost::new(&wasmtime_executor);
        let (wasmtime_result, wasmtime_effects) =
            wasmtime_host.run(&case.code, &case.input, case.gas_limit, case.static_context);

        assert_eq!(
            wasmi_effects, wasmtime_effects,
            "differential mismatch on case {} (wasmi={:?}, wasmtime={:?})",
            case.label, wasmi_result, wasmtime_result
        );
        if let (Ok(left), Ok(right)) = (&wasmi_result, &wasmtime_result) {
            assert_eq!(left.status, right.status, "status on {}", case.label);
            assert!(
                left.gas_used <= case.gas_limit && right.gas_used <= case.gas_limit,
                "gas_used bound on {}",
                case.label
            );
        }
        if COMPARE_GAS_USED {
            assert_eq!(
                wasmi_result.as_ref().map(|o| o.gas_used),
                wasmtime_result.as_ref().map(|o| o.gas_used),
                "gas comparison is disabled by engine fuel divergence rule"
            );
        }
        checked += 1;
    }
    assert!(checked >= 25, "corpus must cover all host functions");
}

/// Инвариант отката буферизованной записи при `OutOfGas` на обоих движках без
/// привязки к их таблицам инструкционного fuel (`COMPARE_GAS_USED = false`).
///
/// Раньше в corpus был кейс с магическим `gas_limit = 215` на границе расхождения
/// fuel-таблиц wasmi/wasmtime: смена ОС или версий движков сдвигала границу и
/// ломала CI (run 51821668617). Здесь границы выводятся из весов host-функций,
/// а расхождение в промежуточной зоне допущено и не нарушает инвариант отката.
#[test]
fn differential_out_of_gas_rollback_is_independent_of_fuel_tables() {
    let wasmi_executor = WasmExecutor::new();
    let wasmtime_executor = WasmtimeExecutor::new();
    let code = fixture("write_then_hash");

    let write_weight = HostFunction::StorageWrite.weight();
    let blake3_weight = HostFunction::Blake3.weight();
    let total_host_weight = write_weight + blake3_weight;
    let high_limit = 1_000_000;
    let limits = [
        write_weight - 1,
        write_weight,
        write_weight + blake3_weight / 2,
        total_host_weight - 1,
        total_host_weight,
        total_host_weight + 64,
        total_host_weight + 512,
        high_limit,
    ];

    for gas_limit in limits {
        let mut wasmi_host = DiffHost::new(&wasmi_executor);
        let (wasmi_result, wasmi_effects) = wasmi_host.run(&code, &[], gas_limit, false);
        let mut wasmtime_host = DiffHost::new(&wasmtime_executor);
        let (wasmtime_result, wasmtime_effects) = wasmtime_host.run(&code, &[], gas_limit, false);

        for (engine, result, effects) in [
            ("wasmi", &wasmi_result, &wasmi_effects),
            ("wasmtime", &wasmtime_result, &wasmtime_effects),
        ] {
            match result {
                Ok(outcome) => assert_eq!(
                    outcome.status, RECEIPT_STATUS_SUCCESS,
                    "{engine} status at gas_limit={gas_limit}"
                ),
                Err(VmError::OutOfGas { .. }) => {
                    assert!(
                        effects.storage.is_empty(),
                        "{engine}: OutOfGas must revert buffered storage at gas_limit={gas_limit}"
                    );
                    assert!(
                        effects.logs.is_empty(),
                        "{engine}: OutOfGas must revert logs at gas_limit={gas_limit}"
                    );
                }
                Err(other) => {
                    panic!("unexpected {engine} error class at gas_limit={gas_limit}: {other:?}")
                }
            }
        }

        // Ниже веса первой host-операции ни один движок не может её вызвать.
        if gas_limit == write_weight - 1 {
            assert!(
                matches!(wasmi_result, Err(VmError::OutOfGas { .. })),
                "wasmi must run out of gas below the first host weight"
            );
            assert!(
                matches!(wasmtime_result, Err(VmError::OutOfGas { .. })),
                "wasmtime must run out of gas below the first host weight"
            );
        }
        // При большом запасе оба движка обязаны совпасть по статусу и эффектам.
        if gas_limit == high_limit {
            assert!(
                wasmi_result.is_ok() && wasmtime_result.is_ok(),
                "both engines must succeed at gas_limit={high_limit}"
            );
            assert_eq!(wasmi_effects, wasmtime_effects);
        }
    }
}

#[test]
fn differential_call_sequence_matches_after_every_step() {
    let wasmi_executor = WasmExecutor::new();
    let wasmtime_executor = WasmtimeExecutor::new();
    let mut wasmi_host = DiffHost::new(&wasmi_executor);
    let mut wasmtime_host = DiffHost::new(&wasmtime_executor);

    let mut storage_input = key(0x42).to_vec();
    storage_input.extend_from_slice(b"step-one");
    let mut delegate_input = DELEGATE_CALLEE.to_vec();
    delegate_input.extend_from_slice(&key(0x55));
    delegate_input.extend_from_slice(b"step-three");
    let mut call_input = CALLEE.to_vec();
    call_input.extend_from_slice(b"step-four");

    let steps: Vec<(&str, Vec<u8>, Vec<u8>, u64)> = vec![
        (
            "storage_roundtrip",
            fixture("storage_roundtrip"),
            storage_input,
            1_000_000,
        ),
        (
            "emit_log",
            fixture("emit_log"),
            b"step-two".to_vec(),
            1_000_000,
        ),
        (
            "delegatecall",
            fixture("delegatecall"),
            delegate_input,
            1_000_000,
        ),
        (
            "call_contract",
            fixture("call_contract"),
            call_input,
            1_000_000,
        ),
        (
            "precompile_call",
            fixture("precompile_call"),
            precompile_input(4),
            1_000_000,
        ),
        ("revert", fixture("revert"), key(0x99).to_vec(), 1_000_000),
    ];

    for (label, code, input, gas_limit) in steps {
        let (wasmi_result, wasmi_effects) = wasmi_host.run(&code, &input, gas_limit, false);
        let (wasmtime_result, wasmtime_effects) =
            wasmtime_host.run(&code, &input, gas_limit, false);
        assert_eq!(
            wasmi_effects, wasmtime_effects,
            "sequence step {} diverged (wasmi={:?}, wasmtime={:?})",
            label, wasmi_result, wasmtime_result
        );
    }
    assert!(!wasmi_host.storage.is_empty());
    assert!(!wasmi_host.logs.is_empty());
}
