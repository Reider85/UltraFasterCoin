//! Precompiles Stage 1 (ADR-0015): ecrecover, sha256, keccak, blake3,
//! bls_aggregate, modexp.
//!
//! Чистые функции без I/O и без состояния: вызов прекомпайла — детерминированная
//! функция от `(id, input)`. Все примитивы — только audited crates
//! (`secp256k1`, `blst`, `sha2`, `tiny-keccak`, `blake3`, `num-bigint` для
//! модульной арифметики modexp); hand-written crypto отсутствует.
//!
//! TODO(ADR-0015 amendment): ADR задаёт только список и порядок прекомпайлов,
//! но не фиксирует байтовый формат входа/выхода и число элементов агрегации.
//! Форматы ниже зафиксированы в коде (Ethereum-подобные для ecrecover/modexp) и
//! требуют ревью; изменение формата — consensus-изменение (UFIP).
//!
//! TODO(ADR-0014 amendment): таблица gas-весов прекомпайлов в ADR-0014
//! отсутствует — веса ниже provisional. Фактическое списание gas — P1-05.

use blst::min_pk::{AggregatePublicKey, AggregateSignature, PublicKey, Signature};
use num_bigint::BigUint;
use sha2::{Digest, Sha256};
use tiny_keccak::{Hasher, Keccak};
use ufc_core::vm_traits::VmError;

use crate::abi::MAX_HOST_BUFFER;
use crate::host::BLS_DST;

/// `ecrecover`: secp256k1 recoverable ECDSA, Ethereum-совместимый адрес.
pub const PRECOMPILE_ECRECOVER: u8 = 0x01;
/// `sha256`: SHA-2-256.
pub const PRECOMPILE_SHA256: u8 = 0x02;
/// `keccak256`: Keccak-256 (не NIST SHA3).
pub const PRECOMPILE_KECCAK: u8 = 0x03;
/// `blake3`: BLAKE3.
pub const PRECOMPILE_BLAKE3: u8 = 0x04;
/// `bls_aggregate`: агрегация и агрегированная верификация BLS12-381.
pub const PRECOMPILE_BLS_AGGREGATE: u8 = 0x05;
/// `modexp`: модульное возведение в степень (EIP-198-подобный формат).
pub const PRECOMPILE_MODEXP: u8 = 0x06;

/// Все зарегистрированные id прекомпайлов (порядок ADR-0015).
pub const PRECOMPILE_IDS: [u8; 6] = [
    PRECOMPILE_ECRECOVER,
    PRECOMPILE_SHA256,
    PRECOMPILE_KECCAK,
    PRECOMPILE_BLAKE3,
    PRECOMPILE_BLS_AGGREGATE,
    PRECOMPILE_MODEXP,
];

/// Длина входа `ecrecover`: `hash[32] || v[32] || r[32] || s[32]`.
pub const ECRECOVER_INPUT_LEN: usize = 128;
/// Длина адреса, возвращаемого `ecrecover` (последние 20 байт keccak(pubkey)).
pub const ECRECOVER_ADDRESS_LEN: usize = 20;
/// Подрежим `bls_aggregate`: агрегация подписей и ключей.
pub const BLS_MODE_AGGREGATE: u8 = 0x00;
/// Подрежим `bls_aggregate`: верификация агрегированной подписи.
pub const BLS_MODE_VERIFY: u8 = 0x01;
/// Длина сжатой подписи BLS12-381 (min_pk, G2).
pub const BLS_SIGNATURE_LEN: usize = 96;
/// Длина сжатого pubkey BLS12-381 (min_pk, G1).
pub const BLS_PUBLIC_KEY_LEN: usize = 48;
/// Длина заголовка `modexp`: три 32-байтовых big-endian длины (EIP-198).
pub const MODEXP_HEADER_LEN: usize = 96;

/// TODO(ADR-0015 amendment): максимум элементов одной BLS-агрегации.
pub const MAX_BLS_AGGREGATE_ITEMS: usize = 256;
/// TODO(ADR-0015 amendment): максимум длины каждого операнда modexp.
pub const MAX_MODEXP_LEN: usize = 1024;
/// TODO(ADR-0014 amendment): provisional gas-веса прекомпайлов, порядок —
/// [`PRECOMPILE_IDS`]. P1-05 подключит таблицу к списанию gas.
pub const PRECOMPILE_GAS_WEIGHTS: [u64; 6] = [3_000, 60, 30, 30, 1_500, 1_000];

/// Половина порядка группы secp256k1 (`n/2`), big-endian: EIP-2 low-s.
const SECP256K1_HALF_ORDER: [u8; 32] = [
    0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0x5d, 0x57, 0x6e, 0x73, 0x57, 0xa4, 0x50, 0x1d, 0xdf, 0xe9, 0x2f, 0x46, 0x68, 0x1b, 0x20, 0xa0,
];

/// Типизированные ошибки прекомпайлов (инвариант #29: не паника).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PrecompileError {
    /// Несуществующий id прекомпайла.
    #[error("unknown precompile id: {0:#x}")]
    UnknownId(u8),
    /// Некорректные входные данные.
    #[error("invalid input for precompile {id:#x}: {reason}")]
    InvalidInput {
        /// Id прекомпайла.
        id: u8,
        /// Причина.
        reason: &'static str,
    },
    /// Превышен лимит до аллокации.
    #[error("precompile {id:#x} limit exceeded: {field} {len} > {max}")]
    LimitExceeded {
        /// Id прекомпайла.
        id: u8,
        /// Имя лимита.
        field: &'static str,
        /// Фактическое значение.
        len: usize,
        /// Предел.
        max: usize,
    },
}

impl PrecompileError {
    /// Преобразование в типизированную ошибку VM для host-функции.
    pub fn into_vm_error(self) -> VmError {
        match self {
            Self::UnknownId(_) => VmError::InvalidInput {
                function: "precompile_call",
                reason: "unknown precompile id",
            },
            Self::InvalidInput { .. } => VmError::InvalidInput {
                function: "precompile_call",
                reason: "invalid precompile input",
            },
            Self::LimitExceeded {
                field, len, max, ..
            } => VmError::LimitExceeded { field, len, max },
        }
    }
}

fn invalid(id: u8, reason: &'static str) -> PrecompileError {
    PrecompileError::InvalidInput { id, reason }
}

fn check_len(id: u8, field: &'static str, len: usize, max: usize) -> Result<(), PrecompileError> {
    if len > max {
        Err(PrecompileError::LimitExceeded {
            id,
            field,
            len,
            max,
        })
    } else {
        Ok(())
    }
}

fn exact_len(id: u8, actual: usize, expected: usize) -> Result<(), PrecompileError> {
    if actual == expected {
        Ok(())
    } else {
        Err(invalid(id, "unexpected input length"))
    }
}

fn keccak256(input: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    hasher.update(input);
    let mut digest = [0u8; 32];
    hasher.finalize(&mut digest);
    digest
}

/// Вызывает прекомпайл `id` с байтовым входом `input`.
pub fn call(id: u8, input: &[u8]) -> Result<Vec<u8>, PrecompileError> {
    check_len(id, "precompile_input", input.len(), MAX_HOST_BUFFER)?;
    match id {
        PRECOMPILE_ECRECOVER => ecrecover(input),
        PRECOMPILE_SHA256 => Ok(Sha256::digest(input).to_vec()),
        PRECOMPILE_KECCAK => Ok(keccak256(input).to_vec()),
        PRECOMPILE_BLAKE3 => Ok(blake3::hash(input).as_bytes().to_vec()),
        PRECOMPILE_BLS_AGGREGATE => bls_aggregate(input),
        PRECOMPILE_MODEXP => modexp(input),
        _ => Err(PrecompileError::UnknownId(id)),
    }
}

/// Gas-вес прекомпайла (P1-05 списывает его до вызова).
pub fn gas_weight(id: u8) -> Result<u64, PrecompileError> {
    let index = usize::from(id).checked_sub(1);
    index
        .and_then(|index| PRECOMPILE_GAS_WEIGHTS.get(index))
        .copied()
        .ok_or(PrecompileError::UnknownId(id))
}

fn ecrecover(input: &[u8]) -> Result<Vec<u8>, PrecompileError> {
    let id = PRECOMPILE_ECRECOVER;
    exact_len(id, input.len(), ECRECOVER_INPUT_LEN)?;

    let mut hash = [0u8; 32];
    hash.copy_from_slice(&input[0..32]);
    if input[32..63].iter().any(|byte| *byte != 0) {
        return Err(invalid(id, "v must fit in one byte"));
    }
    let v = input[63];
    let recovery = match v {
        27 | 0 => 0u8,
        28 | 1 => 1u8,
        _ => return Err(invalid(id, "invalid recovery id")),
    };
    if input[96..128] > SECP256K1_HALF_ORDER[..] {
        return Err(invalid(id, "non-canonical high-s signature"));
    }

    use secp256k1::{
        ecdsa::{RecoverableSignature, RecoveryId},
        Message, PublicKey, Secp256k1,
    };
    let recovery_id = RecoveryId::try_from(i32::from(recovery))
        .map_err(|_| invalid(id, "invalid recovery id"))?;
    let signature = RecoverableSignature::from_compact(&input[64..128], recovery_id)
        .map_err(|_| invalid(id, "malformed signature"))?;
    let secp = Secp256k1::verification_only();
    let public_key = secp
        .recover_ecdsa(&Message::from_digest(hash), &signature)
        .map_err(|_| invalid(id, "signature recovery failed"))?;
    let uncompressed = PublicKey::serialize_uncompressed(&public_key);
    let digest = keccak256(&uncompressed[1..]);
    Ok(digest[digest.len() - ECRECOVER_ADDRESS_LEN..].to_vec())
}

fn bls_aggregate(input: &[u8]) -> Result<Vec<u8>, PrecompileError> {
    let id = PRECOMPILE_BLS_AGGREGATE;
    let (mode, body) = input
        .split_first()
        .ok_or_else(|| invalid(id, "missing mode"))?;
    match *mode {
        BLS_MODE_AGGREGATE => aggregate_bls(id, body),
        BLS_MODE_VERIFY => aggregate_verify_bls(id, body),
        _ => Err(invalid(id, "unknown bls mode")),
    }
}

fn aggregate_bls(id: u8, body: &[u8]) -> Result<Vec<u8>, PrecompileError> {
    if body.len() < 8 {
        return Err(invalid(id, "missing aggregate count"));
    }
    let mut count_bytes = [0u8; 8];
    count_bytes.copy_from_slice(&body[0..8]);
    let count = u64::from_le_bytes(count_bytes);
    let count = usize::try_from(count).map_err(|_| invalid(id, "aggregate count too large"))?;
    if count == 0 {
        return Err(invalid(id, "empty aggregate"));
    }
    check_len(id, "bls_aggregate_items", count, MAX_BLS_AGGREGATE_ITEMS)?;

    let sigs_len = count
        .checked_mul(BLS_SIGNATURE_LEN)
        .ok_or_else(|| invalid(id, "aggregate size overflow"))?;
    let pks_len = count
        .checked_mul(BLS_PUBLIC_KEY_LEN)
        .ok_or_else(|| invalid(id, "aggregate size overflow"))?;
    let expected = 8usize
        .checked_add(sigs_len)
        .and_then(|len| len.checked_add(pks_len))
        .ok_or_else(|| invalid(id, "aggregate size overflow"))?;
    exact_len(id, body.len(), expected)?;

    let sigs: Vec<&[u8]> = body[8..8 + sigs_len]
        .chunks_exact(BLS_SIGNATURE_LEN)
        .collect();
    let pks: Vec<&[u8]> = body[8 + sigs_len..]
        .chunks_exact(BLS_PUBLIC_KEY_LEN)
        .collect();
    let agg_sig = AggregateSignature::aggregate_serialized(&sigs, true)
        .map_err(|_| invalid(id, "invalid BLS signature"))?;
    let agg_pk = AggregatePublicKey::aggregate_serialized(&pks, true)
        .map_err(|_| invalid(id, "invalid BLS public key"))?;

    let mut output = Vec::with_capacity(BLS_SIGNATURE_LEN + BLS_PUBLIC_KEY_LEN);
    output.extend_from_slice(&agg_sig.to_signature().to_bytes());
    output.extend_from_slice(&agg_pk.to_public_key().to_bytes());
    Ok(output)
}

fn aggregate_verify_bls(id: u8, body: &[u8]) -> Result<Vec<u8>, PrecompileError> {
    if body.len() < 4 {
        return Err(invalid(id, "missing message length"));
    }
    let mut msg_len_bytes = [0u8; 4];
    msg_len_bytes.copy_from_slice(&body[0..4]);
    let msg_len = usize::try_from(u32::from_le_bytes(msg_len_bytes))
        .map_err(|_| invalid(id, "message length too large"))?;
    check_len(id, "bls_message", msg_len, MAX_HOST_BUFFER)?;
    let expected = 4usize
        .checked_add(msg_len)
        .and_then(|len| len.checked_add(BLS_SIGNATURE_LEN))
        .and_then(|len| len.checked_add(BLS_PUBLIC_KEY_LEN))
        .ok_or_else(|| invalid(id, "input size overflow"))?;
    exact_len(id, body.len(), expected)?;

    let msg = &body[4..4 + msg_len];
    let sig_bytes = &body[4 + msg_len..4 + msg_len + BLS_SIGNATURE_LEN];
    let pk_bytes = &body[4 + msg_len + BLS_SIGNATURE_LEN..];
    let agg_sig =
        Signature::from_bytes(sig_bytes).map_err(|_| invalid(id, "invalid aggregate signature"))?;
    let agg_pk =
        PublicKey::from_bytes(pk_bytes).map_err(|_| invalid(id, "invalid aggregate public key"))?;
    let valid = agg_sig.aggregate_verify(true, &[msg], BLS_DST, &[&agg_pk], true)
        == blst::BLST_ERROR::BLST_SUCCESS;
    Ok(vec![u8::from(valid)])
}

fn read_modexp_len(id: u8, word: &[u8]) -> Result<usize, PrecompileError> {
    if word.len() != 32 {
        return Err(invalid(id, "invalid modexp length word"));
    }
    if word[0..24].iter().any(|byte| *byte != 0) {
        return Err(invalid(id, "modexp length too large"));
    }
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&word[24..32]);
    let len = u64::from_be_bytes(bytes);
    let len = usize::try_from(len).map_err(|_| invalid(id, "modexp length too large"))?;
    check_len(id, "modexp_operand", len, MAX_MODEXP_LEN)?;
    Ok(len)
}

fn modexp(input: &[u8]) -> Result<Vec<u8>, PrecompileError> {
    let id = PRECOMPILE_MODEXP;
    if input.len() < MODEXP_HEADER_LEN {
        return Err(invalid(id, "missing modexp header"));
    }
    let base_len = read_modexp_len(id, &input[0..32])?;
    let exp_len = read_modexp_len(id, &input[32..64])?;
    let mod_len = read_modexp_len(id, &input[64..96])?;
    if mod_len == 0 {
        return Err(invalid(id, "zero modulus"));
    }
    let payload_len = base_len
        .checked_add(exp_len)
        .and_then(|len| len.checked_add(mod_len))
        .ok_or_else(|| invalid(id, "modexp size overflow"))?;
    let expected = MODEXP_HEADER_LEN
        .checked_add(payload_len)
        .ok_or_else(|| invalid(id, "modexp size overflow"))?;
    exact_len(id, input.len(), expected)?;

    let base = BigUint::from_bytes_be(&input[MODEXP_HEADER_LEN..MODEXP_HEADER_LEN + base_len]);
    let exp = BigUint::from_bytes_be(
        &input[MODEXP_HEADER_LEN + base_len..MODEXP_HEADER_LEN + base_len + exp_len],
    );
    let modulus = BigUint::from_bytes_be(&input[MODEXP_HEADER_LEN + base_len + exp_len..]);
    if modulus == BigUint::from(0u8) {
        return Err(invalid(id, "zero modulus"));
    }
    let result = base.modpow(&exp, &modulus).to_bytes_be();
    if result.len() > mod_len {
        return Err(invalid(id, "modexp result too long"));
    }
    let mut output = vec![0u8; mod_len];
    output[mod_len - result.len()..].copy_from_slice(&result);
    Ok(output)
}
