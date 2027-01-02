//! Типизированные полезные нагрузки Stage 1-транзакций (UFC-033).
//!
//! Оболочка [`crate::serialize::Transaction`] остаётся неизменной: `payload`
//! содержит канонические байты одного из шести типов из P0-03. Каждый тип
//! кодируется детерминированно (инвариант #11): `format_version`, тег,
//! фиксированные поля LE и `u32` length-prefix. Лимиты проверяются до
//! аллокации, ошибки типизированы (инвариант #8).

use crate::serialize::{
    array32, check_version, Reader, SerializeError, Writer, FORMAT_VERSION, MAX_CODE_LEN,
    MAX_PAYLOAD_LEN, TX_TYPE_BLOB, TX_TYPE_CALL, TX_TYPE_CREATE, TX_TYPE_STAKE_DEPOSIT,
    TX_TYPE_STAKE_WITHDRAW, TX_TYPE_TRANSFER,
};
use crate::state::{Blake3Hasher, StateHasher};

/// Полезная нагрузка транзакции Stage 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxPayload {
    /// Перевод базовых единиц на 256-битный адрес получателя.
    Transfer {
        /// Ключ SMT аккаунта получателя.
        to: [u8; 32],
        /// Сумма в базисных единицах.
        amount: u128,
    },
    /// Развёртывание контракта.
    Create {
        /// Байткод WASM (≤ `MAX_CODE_LEN`).
        code: Vec<u8>,
    },
    /// Вызов контракта с gas-лимитом кадра.
    Call {
        /// Ключ SMT аккаунта контракта.
        contract: [u8; 32],
        /// Канонические байты аргументов (`ufc_core::abi_codec`).
        input: Vec<u8>,
        /// Лимит gas вызова (источник топлива для P1-05).
        gas_limit: u64,
    },
    /// DA-заготовка для Stage 8 (ADR-0004): только валидация и хранение.
    Blob {
        /// Данные, доступность которых будет обеспечена сертификатами `2f+1`.
        data: Vec<u8>,
    },
    /// Депозит стейка валидатора (реестр — ADR-0018, экономика — Stage 6).
    StakeDeposit {
        /// Ключ SMT аккаунта валидатора.
        validator: [u8; 32],
        /// Сумма блокировки.
        amount: u128,
    },
    /// Вывод стейка валидатора.
    StakeWithdraw {
        /// Ключ SMT аккаунта валидатора.
        validator: [u8; 32],
        /// Сумма вывода (не более заблокированной).
        amount: u128,
    },
}

impl TxPayload {
    /// Тег полезной нагрузки — один из зарезервированных `TX_TYPE_*`.
    pub fn tag(&self) -> u8 {
        match self {
            Self::Transfer { .. } => TX_TYPE_TRANSFER,
            Self::Create { .. } => TX_TYPE_CREATE,
            Self::Call { .. } => TX_TYPE_CALL,
            Self::Blob { .. } => TX_TYPE_BLOB,
            Self::StakeDeposit { .. } => TX_TYPE_STAKE_DEPOSIT,
            Self::StakeWithdraw { .. } => TX_TYPE_STAKE_WITHDRAW,
        }
    }

    /// Сумма для monetary-типов (`None` для create/call/blob).
    pub fn amount(&self) -> Option<u128> {
        match self {
            Self::Transfer { amount, .. }
            | Self::StakeDeposit { amount, .. }
            | Self::StakeWithdraw { amount, .. } => Some(*amount),
            _ => None,
        }
    }
}

/// Кодирует полезную нагрузку в канонические байты.
pub fn encode_tx_payload(payload: &TxPayload) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.u16(FORMAT_VERSION);
    writer.u8(payload.tag());
    match payload {
        TxPayload::Transfer { to, amount } => {
            writer.out.extend_from_slice(to);
            writer.u128(*amount);
        }
        TxPayload::Create { code } => writer.bytes(code),
        TxPayload::Call {
            contract,
            input,
            gas_limit,
        } => {
            writer.out.extend_from_slice(contract);
            writer.bytes(input);
            writer.u64(*gas_limit);
        }
        TxPayload::Blob { data } => writer.bytes(data),
        TxPayload::StakeDeposit { validator, amount }
        | TxPayload::StakeWithdraw { validator, amount } => {
            writer.out.extend_from_slice(validator);
            writer.u128(*amount);
        }
    }
    writer.out
}

/// Декодирует полезную нагрузку, сверяя тег с `tx_type` конверта.
pub fn decode_tx_payload(tx_type: u8, bytes: &[u8]) -> Result<TxPayload, SerializeError> {
    let mut reader = Reader::new(bytes);
    check_version(reader.u16("payload.format_version")?)?;
    let tag = reader.u8("payload.tag")?;
    if tag != tx_type {
        return Err(SerializeError::PayloadTypeMismatch {
            envelope: tx_type,
            payload: tag,
        });
    }
    let payload = match tag {
        TX_TYPE_TRANSFER => TxPayload::Transfer {
            to: array32(&mut reader, "payload.to")?,
            amount: reader.u128("payload.amount")?,
        },
        TX_TYPE_CREATE => TxPayload::Create {
            code: reader.len_prefixed(MAX_CODE_LEN, "payload.code")?,
        },
        TX_TYPE_CALL => TxPayload::Call {
            contract: array32(&mut reader, "payload.contract")?,
            input: reader.len_prefixed(MAX_PAYLOAD_LEN, "payload.input")?,
            gas_limit: reader.u64("payload.gas_limit")?,
        },
        TX_TYPE_BLOB => TxPayload::Blob {
            data: reader.len_prefixed(MAX_PAYLOAD_LEN, "payload.data")?,
        },
        TX_TYPE_STAKE_DEPOSIT => TxPayload::StakeDeposit {
            validator: array32(&mut reader, "payload.validator")?,
            amount: reader.u128("payload.amount")?,
        },
        TX_TYPE_STAKE_WITHDRAW => TxPayload::StakeWithdraw {
            validator: array32(&mut reader, "payload.validator")?,
            amount: reader.u128("payload.amount")?,
        },
        other => return Err(SerializeError::InvalidTxType { tag: other }),
    };
    reader.finish()?;
    Ok(payload)
}

/// Отображение адреса (bech32/pubkey) в 256-битный ключ SMT через
/// [`StateHasher`]; `Blake3Hasher` зафиксирован для L1 (ADR-0008 Amendment 1).
/// TODO(ADR-0006 amendment): зафиксировать схему адреса в ADR.
pub fn account_key(address_bytes: &[u8]) -> [u8; 32] {
    <Blake3Hasher as StateHasher>::hash(address_bytes)
}

/// TODO(ADR-0018 amendment): зарезервированный слот storage валидатора, в
/// котором хранится заблокированная сумма (32 байта LE).
pub const STAKE_SLOT_KEY: [u8; 32] = [
    0x55, 0x46, 0x43, 0x2e, 0x73, 0x74, 0x61, 0x6b, 0x65, 0x2e, 0x6c, 0x6f, 0x63, 0x6b, 0x65, 0x64,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// TODO(ADR-0018 amendment): минимальный стейк 1000 UFC; соответствие
/// базисных единиц и UFC (decimals) в ADR не зафиксировано.
pub const MIN_STAKE_BASE_UNITS: u128 = 1000;
