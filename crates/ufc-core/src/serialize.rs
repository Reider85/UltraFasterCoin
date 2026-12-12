//! Каноническая бинарная сериализация консенсусных структур.
//!
//! Единственный источник канонических байт (инвариант #11): все структуры
//! начинаются с `u16 format_version`, целые — little-endian фиксированной
//! ширины, переменные длины — явный `u32 length-prefix`, ошибки типизированы.
//! `serde`/`serde_json` здесь не используются. См. ARCHITECT.md §3.1.

use thiserror::Error;

/// Версия формата канонической кодировки.
pub const FORMAT_VERSION: u16 = 1;

/// TODO(ADR-0006 amendment): зафиксировать лимит длины pubkey в ADR.
pub const MAX_PUBKEY_LEN: usize = 65;
/// TODO(ADR-0009 amendment): зафиксировать лимит длины payload в ADR.
pub const MAX_PAYLOAD_LEN: usize = 64 * 1024;
/// TODO(ADR-0006 amendment): зафиксировать лимит длины подписи в ADR.
pub const MAX_SIGNATURE_LEN: usize = 128;
/// TODO(ADR-0012 amendment): зафиксировать лимит числа аллокаций в ADR.
pub const MAX_ALLOCATIONS: usize = 1024;
/// TODO(ADR-0006 amendment): зафиксировать лимит длины адреса в ADR.
pub const MAX_ADDRESS_LEN: usize = 128;

/// `transfer` (Stage 0).
pub const TX_TYPE_TRANSFER: u8 = 0x00;
/// Диапазон `0x01..=0x0F` зарезервирован под `create/call/blob` (Stage 1).
pub const TX_TYPE_CREATE: u8 = 0x01;
/// Вызов контракта (Stage 1).
pub const TX_TYPE_CALL: u8 = 0x02;
/// Blob-транзакция для DA (Stage 1/8).
pub const TX_TYPE_BLOB: u8 = 0x03;
/// Диапазон `0x10..=0x1F` зарезервирован под стейкинг (Stage 1/6).
pub const TX_TYPE_STAKE_DEPOSIT: u8 = 0x10;
/// Вывод стейка (Stage 1/6).
pub const TX_TYPE_STAKE_WITHDRAW: u8 = 0x11;

/// Ошибки канонического кодера/декодера.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SerializeError {
    /// Вход оборван раньше, чем прочитано нужное число байт.
    #[error("unexpected eof for {field}: need {need}, got {got}")]
    UnexpectedEof {
        /// Поле, чтение которого прервано.
        field: &'static str,
        /// Требуемое число байт.
        need: usize,
        /// Фактически доступно байт.
        got: usize,
    },
    /// Неподдерживаемая версия формата.
    #[error("invalid format version: found {found}, expected {expected}")]
    InvalidVersion {
        /// Найденная версия.
        found: u16,
        /// Ожидаемая версия.
        expected: u16,
    },
    /// Длина поля превышает предел (проверено до аллокации).
    #[error("limit exceeded for {field}: len {len}, max {max}")]
    LimitExceeded {
        /// Поле с избыточной длиной.
        field: &'static str,
        /// Заявленная длина.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Недопустимый тег перечисления.
    #[error("invalid tag for {field}: {tag}")]
    InvalidTag {
        /// Поле с тегом.
        field: &'static str,
        /// Значение тега.
        tag: u8,
    },
    /// После структуры остались лишние байты.
    #[error("trailing bytes: {len}")]
    TrailingBytes {
        /// Число лишних байт.
        len: usize,
    },
}

/// Минимальная транзакция Stage 0 (поля по ARCHITECT §3.1, инвариант #2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    /// Версия формата (всегда 1).
    pub format_version: u16,
    /// Идентификатор сети: 1/2/3 (mainnet/testnet/regtest).
    pub chain_id: u16,
    /// Тип транзакции; range зарезервированы под Stage 1.
    pub tx_type: u8,
    /// Открытый ключ отправителя (secp256k1), length-prefixed.
    pub sender_pubkey: Vec<u8>,
    /// Монотонный счётчик отправителя.
    pub nonce: u64,
    /// Полезная нагрузка transfer-заготовки, length-prefixed.
    pub payload: Vec<u8>,
    /// Placeholder подписи: наполняется в P0-04 (UFC-008).
    pub signature: Vec<u8>,
}

/// Аллокация в детерминированном генезисе.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allocation {
    /// Адрес получателя (bech32-байты), length-prefixed.
    pub address: Vec<u8>,
    /// Предвыпущенное количество, mintage.
    pub amount: u128,
}

/// Детерминированный генезис Stage 0 (инвариант #10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Genesis {
    /// Версия формата (всегда 1).
    pub format_version: u16,
    /// Идентификатор сети.
    pub chain_id: u16,
    /// Pre-mint аллокации (детерминированный порядок задаётся входом).
    pub allocations: Vec<Allocation>,
    /// Фиксированный потолок первичного выпуска.
    pub pre_mint_cap: u128,
    /// Tail emission в базисных пунктах (0.6% = 60 bps/год).
    pub tail_emission_bps: u16,
}

#[derive(Default)]
struct Writer {
    out: Vec<u8>,
}

impl Writer {
    fn u8(&mut self, value: u8) {
        self.out.push(value);
    }

    fn u16(&mut self, value: u16) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    fn u32(&mut self, value: u32) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    fn u64(&mut self, value: u64) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    fn u128(&mut self, value: u128) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    fn bytes(&mut self, value: &[u8]) {
        let len = u32::try_from(value.len()).unwrap_or(u32::MAX);
        self.u32(len);
        self.out.extend_from_slice(value);
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn take(&mut self, n: usize, field: &'static str) -> Result<&'a [u8], SerializeError> {
        let got = self.bytes.len().saturating_sub(self.pos);
        if n > got {
            return Err(SerializeError::UnexpectedEof {
                field,
                need: n,
                got,
            });
        }
        let start = self.pos;
        self.pos += n;
        Ok(&self.bytes[start..start + n])
    }

    fn u8(&mut self, field: &'static str) -> Result<u8, SerializeError> {
        Ok(self.take(1, field)?[0])
    }

    fn u16(&mut self, field: &'static str) -> Result<u16, SerializeError> {
        let mut buf = [0u8; 2];
        buf.copy_from_slice(self.take(2, field)?);
        Ok(u16::from_le_bytes(buf))
    }

    fn u32(&mut self, field: &'static str) -> Result<u32, SerializeError> {
        let mut buf = [0u8; 4];
        buf.copy_from_slice(self.take(4, field)?);
        Ok(u32::from_le_bytes(buf))
    }

    fn u64(&mut self, field: &'static str) -> Result<u64, SerializeError> {
        let mut buf = [0u8; 8];
        buf.copy_from_slice(self.take(8, field)?);
        Ok(u64::from_le_bytes(buf))
    }

    fn u128(&mut self, field: &'static str) -> Result<u128, SerializeError> {
        let mut buf = [0u8; 16];
        buf.copy_from_slice(self.take(16, field)?);
        Ok(u128::from_le_bytes(buf))
    }

    fn len_prefixed(&mut self, max: usize, field: &'static str) -> Result<Vec<u8>, SerializeError> {
        let len = usize::try_from(self.u32("length")?).unwrap_or(usize::MAX);
        if len > max {
            return Err(SerializeError::LimitExceeded { field, len, max });
        }
        let got = self.bytes.len().saturating_sub(self.pos);
        if len > got {
            return Err(SerializeError::UnexpectedEof {
                field,
                need: len,
                got,
            });
        }
        Ok(self.take(len, field)?.to_vec())
    }

    fn finish(self) -> Result<(), SerializeError> {
        let len = self.bytes.len().saturating_sub(self.pos);
        if len > 0 {
            Err(SerializeError::TrailingBytes { len })
        } else {
            Ok(())
        }
    }
}

fn check_version(found: u16) -> Result<(), SerializeError> {
    if found == FORMAT_VERSION {
        Ok(())
    } else {
        Err(SerializeError::InvalidVersion {
            found,
            expected: FORMAT_VERSION,
        })
    }
}

/// Кодирует транзакцию в канонические байты.
pub fn encode_transaction(tx: &Transaction) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.u16(tx.format_version);
    writer.u16(tx.chain_id);
    writer.u8(tx.tx_type);
    writer.bytes(&tx.sender_pubkey);
    writer.u64(tx.nonce);
    writer.bytes(&tx.payload);
    writer.bytes(&tx.signature);
    writer.out
}

/// Декодирует канонические байты транзакции, проверяя лимиты до аллокации.
pub fn decode_transaction(bytes: &[u8]) -> Result<Transaction, SerializeError> {
    let mut reader = Reader::new(bytes);
    let format_version = reader.u16("format_version")?;
    check_version(format_version)?;
    let chain_id = reader.u16("chain_id")?;
    let tx_type = reader.u8("tx_type")?;
    let sender_pubkey = reader.len_prefixed(MAX_PUBKEY_LEN, "sender_pubkey")?;
    let nonce = reader.u64("nonce")?;
    let payload = reader.len_prefixed(MAX_PAYLOAD_LEN, "payload")?;
    let signature = reader.len_prefixed(MAX_SIGNATURE_LEN, "signature")?;
    reader.finish()?;

    Ok(Transaction {
        format_version,
        chain_id,
        tx_type,
        sender_pubkey,
        nonce,
        payload,
        signature,
    })
}

/// Кодирует генезис в канонические байты.
pub fn encode_genesis(genesis: &Genesis) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.u16(genesis.format_version);
    writer.u16(genesis.chain_id);
    let count = u32::try_from(genesis.allocations.len()).unwrap_or(u32::MAX);
    writer.u32(count);
    for allocation in &genesis.allocations {
        writer.bytes(&allocation.address);
        writer.u128(allocation.amount);
    }
    writer.u128(genesis.pre_mint_cap);
    writer.u16(genesis.tail_emission_bps);
    writer.out
}

/// Декодирует канонические байты генезиса, проверяя лимиты до аллокации.
pub fn decode_genesis(bytes: &[u8]) -> Result<Genesis, SerializeError> {
    let mut reader = Reader::new(bytes);
    let format_version = reader.u16("format_version")?;
    check_version(format_version)?;
    let chain_id = reader.u16("chain_id")?;
    let count = usize::try_from(reader.u32("allocations.len")?).unwrap_or(usize::MAX);
    if count > MAX_ALLOCATIONS {
        return Err(SerializeError::LimitExceeded {
            field: "allocations.len",
            len: count,
            max: MAX_ALLOCATIONS,
        });
    }
    let mut allocations = Vec::with_capacity(count);
    for _ in 0..count {
        let address = reader.len_prefixed(MAX_ADDRESS_LEN, "allocation.address")?;
        let amount = reader.u128("allocation.amount")?;
        allocations.push(Allocation { address, amount });
    }
    let pre_mint_cap = reader.u128("pre_mint_cap")?;
    let tail_emission_bps = reader.u16("tail_emission_bps")?;
    reader.finish()?;

    Ok(Genesis {
        format_version,
        chain_id,
        allocations,
        pre_mint_cap,
        tail_emission_bps,
    })
}

/// `txid = blake3(canonical_bytes)` (инвариант #11).
pub fn txid(canonical_bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(canonical_bytes).as_bytes()
}

/// `genesis_hash = blake3(canonical_bytes)` (инвариант #10).
pub fn genesis_hash(canonical_bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(canonical_bytes).as_bytes()
}
