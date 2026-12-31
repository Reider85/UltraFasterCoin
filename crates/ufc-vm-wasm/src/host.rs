//! Полный набор host functions Stage 1 (ADR-0007, ROADMAP Этап 1).
//!
//! Все функции зарегистрированы под модулем [`HOST_MODULE`]. Криптография —
//! только audited crates; доступ к state/логам/контексту — через `Host`.
//! Gas host-функций списывается до выполнения операции по весам из
//! `crate::gas_weights` (P1-05/UFC-030, ADR-0014).

use ufc_core::vm_traits::{CallKind, CallRequest, HostError, Log, VmError};
use wasmi::Caller;

use crate::abi::{
    check_log, check_storage_write, read_bytes, read_key, trap, write_bytes, HostCtx,
};
use crate::gas;
use crate::gas_weights::{HostFunction, PRECOMPILE_CALL_BASE_WEIGHT};
use crate::limits;
use crate::precompiles;

/// Имя модуля импорта, под которым контракт получает host functions.
pub const HOST_MODULE: &str = "ufc";

/// Успешный результат host-функции/вложенного вызова.
pub const STATUS_OK: i32 = 1;
/// Неуспешный результат (revert) вложенного вызова.
pub const STATUS_FAIL: i32 = 0;
/// Слот storage отсутствует.
pub const ABSENT: i32 = -1;

/// Длина blake3/keccak-дайджеста.
pub const HASH_LEN: u32 = 32;
/// Длина ключа storage.
pub const KEY_LEN: u32 = 32;
/// Длина компактной recoverable подписи secp256k1 (recovery id + 64 байта).
pub const SECP256K1_SIGNATURE_LEN: u32 = 65;
/// Длина сжатого pubkey secp256k1.
pub const SECP256K1_PUBKEY_LEN: u32 = 33;
/// Длина сжатой подписи BLS12-381 (min_pk, G2).
pub const BLS_SIGNATURE_LEN: u32 = 96;
/// Длина сжатого pubkey BLS12-381 (min_pk, G1).
pub const BLS_PUBKEY_LEN: u32 = 48;
/// Длина сериализованного `block_context` (`u16 + u64 + u64 + [u8;32]`).
pub const BLOCK_CONTEXT_LEN: u32 = 50;

/// TODO(ADR-0006 amendment): DST для BLS-подписей не зафиксирован в ADR;
/// значение помечено как provisional и требуется ревью перед consensus-использованием.
pub const BLS_DST: &[u8] = b"UFC_BLS_VERIFY_V1_TODO_ADR0006";

fn invalid(function: &'static str, reason: &'static str) -> VmError {
    VmError::InvalidInput { function, reason }
}

fn host_trap<T>(caller: &mut Caller<'_, HostCtx<'_>>, error: HostError) -> Result<T, wasmi::Error> {
    trap(caller, VmError::Host(error))
}

fn do_call(
    caller: &mut Caller<'_, HostCtx<'_>>,
    kind: CallKind,
    callee_ptr: u32,
    input_ptr: u32,
    input_len: u32,
    out_ptr: u32,
    out_cap: u32,
) -> Result<i32, wasmi::Error> {
    gas::charge(caller, HostFunction::Call.weight())?;
    let callee = match read_key(caller, callee_ptr, "call") {
        Ok(key) => key,
        Err(err) => return trap(caller, err),
    };
    let input = match read_bytes(caller, input_ptr, input_len) {
        Ok(bytes) => bytes,
        Err(err) => return trap(caller, err),
    };
    // EIP-150-стиль (P1-06/UFC-031): во вложенный кадр уходит 63/64 остатка
    // gas; рекурсия ограничена gas, а не запретом по адресу.
    let gas_limit = limits::eip150_gas_limit(gas::remaining_gas(caller)?);
    let call_depth = match limits::next_depth(caller.data().call_depth) {
        Ok(depth) => depth,
        Err(err) => return trap(caller, err),
    };
    // BF-19: зарезервировать nested_limit авансом ДО вложенного исполнения;
    // неиспользованная часть возвращается после возврата из кадра. При
    // FUEL_PER_GAS = 1 расход эквивалентен списанию outcome.gas_used после
    // вызова (golden-векторы не меняются). TODO(ADR-0014 amendment): при смене
    // конверсии fuel↔gas резервирование/возврат — consensus-изменение
    // (UFIP + activation epoch, ADR-0014 Amendment 1).
    gas::reserve(caller, gas_limit)?;
    let outcome = {
        let ctx = caller.data_mut();
        match ctx.host.call(CallRequest {
            kind,
            callee,
            input,
            gas_limit,
            call_depth,
        }) {
            Ok(outcome) => outcome,
            // При OutOfGas внутри вложенного кадра резерв НЕ возвращается:
            // вызывающий кадр тоже теряет весь оставшийся gas (EIP-150).
            Err(HostError::OutOfGas) => return gas::trap_out_of_gas(caller),
            Err(err) => return host_trap(caller, err),
        }
    };
    if outcome.gas_used > gas_limit {
        // Хост обязан не превышать request.gas_limit (ufc-core/vm_traits.rs);
        // для некорректного хоста списываем превышение из остатка кадра.
        gas::charge(caller, outcome.gas_used - gas_limit)?;
    } else {
        gas::refund(caller, gas_limit - outcome.gas_used, gas_limit)?;
    }
    if outcome.output.len() > usize::try_from(out_cap).unwrap_or(usize::MAX) {
        return trap(
            caller,
            VmError::LimitExceeded {
                field: "call_output",
                len: outcome.output.len(),
                max: usize::try_from(out_cap).unwrap_or(usize::MAX),
            },
        );
    }
    if let Err(err) = write_bytes(caller, out_ptr, &outcome.output) {
        return trap(caller, err);
    }
    if !outcome.logs.is_empty() {
        caller.data_mut().logs.extend(outcome.logs);
    }
    if outcome.status == ufc_core::serialize::RECEIPT_STATUS_SUCCESS {
        Ok(STATUS_OK)
    } else {
        Ok(STATUS_FAIL)
    }
}

/// Регистрирует все 13 host functions в линкере.
pub(crate) fn register(linker: &mut wasmi::Linker<HostCtx<'_>>) -> Result<(), VmError> {
    linker
        .func_wrap(
            HOST_MODULE,
            "secp256k1_verify",
            |mut caller: Caller<'_, HostCtx<'_>>,
             hash_ptr: u32,
             sig_ptr: u32,
             pubkey_ptr: u32|
             -> Result<i32, wasmi::Error> {
                gas::charge(&mut caller, HostFunction::Secp256k1Verify.weight())?;
                let hash = match read_key(&caller, hash_ptr, "secp256k1_verify") {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                let signature = match read_bytes(&caller, sig_ptr, SECP256K1_SIGNATURE_LEN) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                let pubkey = match read_bytes(&caller, pubkey_ptr, SECP256K1_PUBKEY_LEN) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                use secp256k1::{
                    ecdsa::{RecoverableSignature, RecoveryId},
                    Message, PublicKey, Secp256k1,
                };
                let parsed = (|| -> Result<bool, VmError> {
                    let recovery = RecoveryId::try_from(i32::from(signature[0]))
                        .map_err(|_| invalid("secp256k1_verify", "bad recovery id"))?;
                    let sig = RecoverableSignature::from_compact(&signature[1..], recovery)
                        .map_err(|_| invalid("secp256k1_verify", "bad signature"))?;
                    let pk = PublicKey::from_slice(&pubkey)
                        .map_err(|_| invalid("secp256k1_verify", "bad public key"))?;
                    let secp = Secp256k1::verification_only();
                    Ok(secp
                        .verify_ecdsa(&Message::from_digest(hash), &sig.to_standard(), &pk)
                        .is_ok())
                })();
                match parsed {
                    Ok(true) => Ok(STATUS_OK),
                    Ok(false) => Ok(STATUS_FAIL),
                    Err(err) => trap(&mut caller, err),
                }
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "bls_verify",
            |mut caller: Caller<'_, HostCtx<'_>>,
             msg_ptr: u32,
             msg_len: u32,
             sig_ptr: u32,
             pubkey_ptr: u32|
             -> Result<i32, wasmi::Error> {
                gas::charge(&mut caller, HostFunction::BlsVerify.weight())?;
                let msg = match read_bytes(&caller, msg_ptr, msg_len) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                let sig = match read_bytes(&caller, sig_ptr, BLS_SIGNATURE_LEN) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                let pubkey = match read_bytes(&caller, pubkey_ptr, BLS_PUBKEY_LEN) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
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
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "blake3",
            |mut caller: Caller<'_, HostCtx<'_>>,
             ptr: u32,
             len: u32,
             out_ptr: u32|
             -> Result<(), wasmi::Error> {
                gas::charge(&mut caller, HostFunction::Blake3.weight())?;
                let bytes = match read_bytes(&caller, ptr, len) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                let digest = blake3::hash(&bytes);
                match write_bytes(&mut caller, out_ptr, digest.as_bytes()) {
                    Ok(()) => Ok(()),
                    Err(e) => trap(&mut caller, e),
                }
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "keccak",
            |mut caller: Caller<'_, HostCtx<'_>>,
             ptr: u32,
             len: u32,
             out_ptr: u32|
             -> Result<(), wasmi::Error> {
                gas::charge(&mut caller, HostFunction::Keccak.weight())?;
                let bytes = match read_bytes(&caller, ptr, len) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                use tiny_keccak::{Hasher, Keccak};
                let mut hasher = Keccak::v256();
                hasher.update(&bytes);
                let mut digest = [0u8; 32];
                hasher.finalize(&mut digest);
                match write_bytes(&mut caller, out_ptr, &digest) {
                    Ok(()) => Ok(()),
                    Err(e) => trap(&mut caller, e),
                }
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "storage_read",
            |mut caller: Caller<'_, HostCtx<'_>>,
             key_ptr: u32,
             out_ptr: u32,
             out_cap: u32|
             -> Result<i32, wasmi::Error> {
                gas::charge(&mut caller, HostFunction::StorageRead.weight())?;
                let key = match read_key(&caller, key_ptr, "storage_read") {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                let value = match caller.data().read_slot(&key) {
                    Some(v) => v,
                    None => return Ok(ABSENT),
                };
                if value.len() > usize::try_from(out_cap).unwrap_or(usize::MAX) {
                    return trap(
                        &mut caller,
                        VmError::LimitExceeded {
                            field: "storage_read_output",
                            len: value.len(),
                            max: usize::try_from(out_cap).unwrap_or(usize::MAX),
                        },
                    );
                }
                match write_bytes(&mut caller, out_ptr, &value) {
                    Ok(()) => Ok(i32::try_from(value.len()).unwrap_or(i32::MAX)),
                    Err(e) => trap(&mut caller, e),
                }
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "storage_write",
            |mut caller: Caller<'_, HostCtx<'_>>,
             key_ptr: u32,
             val_ptr: u32,
             val_len: u32|
             -> Result<(), wasmi::Error> {
                gas::charge(&mut caller, HostFunction::StorageWrite.weight())?;
                let key = match read_key(&caller, key_ptr, "storage_write") {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                let value = match read_bytes(&caller, val_ptr, val_len) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                {
                    let ctx = caller.data_mut();
                    if let Err(err) = check_storage_write(ctx) {
                        return host_trap(&mut caller, err);
                    }
                    if let Err(err) = ctx.buffer_write(key, value) {
                        return trap(&mut caller, err);
                    }
                }
                Ok(())
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "call",
            |mut caller: Caller<'_, HostCtx<'_>>,
             callee_ptr: u32,
             input_ptr: u32,
             input_len: u32,
             out_ptr: u32,
             out_cap: u32|
             -> Result<i32, wasmi::Error> {
                do_call(
                    &mut caller,
                    CallKind::Call,
                    callee_ptr,
                    input_ptr,
                    input_len,
                    out_ptr,
                    out_cap,
                )
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "delegatecall",
            |mut caller: Caller<'_, HostCtx<'_>>,
             callee_ptr: u32,
             input_ptr: u32,
             input_len: u32,
             out_ptr: u32,
             out_cap: u32|
             -> Result<i32, wasmi::Error> {
                do_call(
                    &mut caller,
                    CallKind::DelegateCall,
                    callee_ptr,
                    input_ptr,
                    input_len,
                    out_ptr,
                    out_cap,
                )
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "staticcall",
            |mut caller: Caller<'_, HostCtx<'_>>,
             callee_ptr: u32,
             input_ptr: u32,
             input_len: u32,
             out_ptr: u32,
             out_cap: u32|
             -> Result<i32, wasmi::Error> {
                do_call(
                    &mut caller,
                    CallKind::StaticCall,
                    callee_ptr,
                    input_ptr,
                    input_len,
                    out_ptr,
                    out_cap,
                )
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "block_context",
            |mut caller: Caller<'_, HostCtx<'_>>, out_ptr: u32| -> Result<(), wasmi::Error> {
                gas::charge(&mut caller, HostFunction::BlockContext.weight())?;
                let context = caller.data().host.block_context().clone();
                let mut bytes = Vec::with_capacity(BLOCK_CONTEXT_LEN as usize);
                bytes.extend_from_slice(&context.chain_id.to_le_bytes());
                bytes.extend_from_slice(&context.round.to_le_bytes());
                bytes.extend_from_slice(&context.block_gas_limit.to_le_bytes());
                bytes.extend_from_slice(&context.sender);
                match write_bytes(&mut caller, out_ptr, &bytes) {
                    Ok(()) => Ok(()),
                    Err(e) => trap(&mut caller, e),
                }
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "gas_left",
            |mut caller: Caller<'_, HostCtx<'_>>| -> Result<i32, wasmi::Error> {
                gas::charge(&mut caller, HostFunction::GasLeft.weight())?;
                gas::remaining_gas_i32(&caller)
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "emit_log",
            |mut caller: Caller<'_, HostCtx<'_>>, ptr: u32, len: u32| -> Result<(), wasmi::Error> {
                gas::charge(&mut caller, HostFunction::EmitLog.weight())?;
                let data = match read_bytes(&caller, ptr, len) {
                    Ok(v) => v,
                    Err(e) => return trap(&mut caller, e),
                };
                let log = {
                    let ctx = caller.data_mut();
                    if let Err(err) = check_log(ctx) {
                        return host_trap(&mut caller, err);
                    }
                    Log {
                        address: ctx.host.contract_address(),
                        data,
                    }
                };
                caller.data_mut().logs.push(log);
                Ok(())
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    linker
        .func_wrap(
            HOST_MODULE,
            "precompile_call",
            |mut caller: Caller<'_, HostCtx<'_>>,
             id: i32,
             input_ptr: u32,
             input_len: u32,
             out_ptr: u32,
             out_cap: u32|
             -> Result<i32, wasmi::Error> {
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
                    Err(err) => return trap(&mut caller, err.into_vm_error()),
                };
                gas::charge(&mut caller, weight)?;
                let input = match read_bytes(&caller, input_ptr, input_len) {
                    Ok(bytes) => bytes,
                    Err(err) => return trap(&mut caller, err),
                };
                let output = match precompiles::call(id, &input) {
                    Ok(bytes) => bytes,
                    Err(err) => return trap(&mut caller, err.into_vm_error()),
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
                if let Err(err) = write_bytes(&mut caller, out_ptr, &output) {
                    return trap(&mut caller, err);
                }
                Ok(i32::try_from(output.len()).unwrap_or(i32::MAX))
            },
        )
        .map_err(|e| VmError::Instantiation(e.to_string()))?;

    Ok(())
}
