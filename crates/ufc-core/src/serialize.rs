//! Каноническая бинарная сериализация консенсусных структур.
//!
//! Единственный источник канонических байт (инвариант #11): все структуры
//! начинаются с `u16 format_version`, целые — little-endian фиксированной
//! ширины, переменные длины — явный `u32 length-prefix`, ошибки типизированы.
//! `serde`/`serde_json` здесь не используются. См. ARCHITECT.md §3.1.

use crate::state::{Blake3Hasher, StateHasher};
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
    /// Тег полезной нагрузки не совпал с `tx_type` конверта (инвариант #2).
    #[error("payload type mismatch: envelope {envelope}, payload {payload}")]
    PayloadTypeMismatch {
        /// Тип из конверта транзакции.
        envelope: u8,
        /// Тип из канонических байт полезной нагрузки.
        payload: u8,
    },
    /// Неизвестный тег полезной нагрузки.
    #[error("invalid tx payload tag: {tag}")]
    InvalidTxType {
        /// Найденный тег.
        tag: u8,
    },
    /// Число логов receipt не помещается в `u32`-префикс (BF-21).
    #[error("receipt log count overflow")]
    LogCountOverflow,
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
    /// Число эпох в году (консенсус-параметр фазы 0, BF-22).
    pub epochs_per_year: u64,
    /// Минимальная цена единицы gas в базисных единицах (BF-22).
    pub min_relay_fee_base: u128,
}

#[derive(Default)]
pub(crate) struct Writer {
    pub(crate) out: Vec<u8>,
}

impl Writer {
    pub(crate) fn u8(&mut self, value: u8) {
        self.out.push(value);
    }

    pub(crate) fn u16(&mut self, value: u16) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn u32(&mut self, value: u32) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn u64(&mut self, value: u64) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn u128(&mut self, value: u128) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn bytes(&mut self, value: &[u8]) {
        let len = u32::try_from(value.len()).unwrap_or(u32::MAX);
        self.u32(len);
        self.out.extend_from_slice(value);
    }
}

pub(crate) struct Reader<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) pos: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    pub(crate) fn take(
        &mut self,
        n: usize,
        field: &'static str,
    ) -> Result<&'a [u8], SerializeError> {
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

    pub(crate) fn u8(&mut self, field: &'static str) -> Result<u8, SerializeError> {
        Ok(self.take(1, field)?[0])
    }

    pub(crate) fn u16(&mut self, field: &'static str) -> Result<u16, SerializeError> {
        let mut buf = [0u8; 2];
        buf.copy_from_slice(self.take(2, field)?);
        Ok(u16::from_le_bytes(buf))
    }

    pub(crate) fn u32(&mut self, field: &'static str) -> Result<u32, SerializeError> {
        let mut buf = [0u8; 4];
        buf.copy_from_slice(self.take(4, field)?);
        Ok(u32::from_le_bytes(buf))
    }

    pub(crate) fn u64(&mut self, field: &'static str) -> Result<u64, SerializeError> {
        let mut buf = [0u8; 8];
        buf.copy_from_slice(self.take(8, field)?);
        Ok(u64::from_le_bytes(buf))
    }

    pub(crate) fn u128(&mut self, field: &'static str) -> Result<u128, SerializeError> {
        let mut buf = [0u8; 16];
        buf.copy_from_slice(self.take(16, field)?);
        Ok(u128::from_le_bytes(buf))
    }

    pub(crate) fn len_prefixed(
        &mut self,
        max: usize,
        field: &'static str,
    ) -> Result<Vec<u8>, SerializeError> {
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

    fn take_node_bytes(&mut self) -> Result<&'a [u8], SerializeError> {
        let len = usize::try_from(self.u32("node.encoded_len")?).unwrap_or(usize::MAX);
        if len > MAX_NODE_VALUE_LEN * 4 {
            return Err(SerializeError::LimitExceeded {
                field: "node.encoded_len",
                len,
                max: MAX_NODE_VALUE_LEN * 4,
            });
        }
        self.take(len, "node.bytes")
    }

    pub(crate) fn finish(self) -> Result<(), SerializeError> {
        let len = self.bytes.len().saturating_sub(self.pos);
        if len > 0 {
            Err(SerializeError::TrailingBytes { len })
        } else {
            Ok(())
        }
    }
}

pub(crate) fn check_version(found: u16) -> Result<(), SerializeError> {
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
    writer.u64(genesis.epochs_per_year);
    writer.u128(genesis.min_relay_fee_base);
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
    let epochs_per_year = reader.u64("epochs_per_year")?;
    let min_relay_fee_base = reader.u128("min_relay_fee_base")?;
    reader.finish()?;

    Ok(Genesis {
        format_version,
        chain_id,
        allocations,
        pre_mint_cap,
        tail_emission_bps,
        epochs_per_year,
        min_relay_fee_base,
    })
}

/// `txid = Blake3Hasher::hash(canonical_bytes)` (инвариант #11; ADR-0008
/// Amendment 1: L1-идентификатор остаётся blake3 и при Poseidon-SMT amendment).
pub fn txid(canonical_bytes: &[u8]) -> [u8; 32] {
    <Blake3Hasher as StateHasher>::hash(canonical_bytes)
}

/// Канонические байты, которые подписываются EOA (инвариант #11): конверт
/// транзакции с пустым полем подписи. Подпись не подписывает саму себя.
pub fn signed_bytes(tx: &Transaction) -> Vec<u8> {
    let mut unsigned = tx.clone();
    unsigned.signature.clear();
    encode_transaction(&unsigned)
}

/// `genesis_hash = Blake3Hasher::hash(canonical_bytes)` (инвариант #10;
/// ADR-0008 Amendment 1: L1-идентификатор остаётся blake3).
pub fn genesis_hash(canonical_bytes: &[u8]) -> [u8; 32] {
    <Blake3Hasher as StateHasher>::hash(canonical_bytes)
}

/// Максимальная длина значения storage-слота (одно 32-байтовое слово).
pub const MAX_STORAGE_VALUE_LEN: usize = 32;

/// Максимальная длина значения листа SMT (аккаунт — 90 байт).
/// TODO(ADR-0008 amendment): зафиксировать лимит значения узла в ADR.
pub const MAX_NODE_VALUE_LEN: usize = 128;

/// Каноническое представление аккаунта в SMT (ARCHITECT §3.2, ADR-0008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountWire {
    /// Монотонный счётчик отправителя.
    pub nonce: u64,
    /// Баланс в базисных единицах.
    pub balance: u128,
    /// blake3-хэш байткода контракта.
    pub code_hash: [u8; 32],
    /// Корень отдельного sparse-поддерева storage контракта.
    pub storage_root: [u8; 32],
}

/// Каноническое представление узла SMT; формат не зависит от хэш-функции.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeWire {
    /// Лист: полный 256-битный ключ и значение.
    Leaf {
        /// Ключ листа.
        key: [u8; 32],
        /// Значение (до `MAX_STORAGE_VALUE_LEN` байт).
        value: Vec<u8>,
    },
    /// Внутренний узел: хэши левого и правого поддеревьев.
    Branch {
        /// Хэш левого поддерева.
        left: [u8; 32],
        /// Хэш правого поддерева.
        right: [u8; 32],
    },
}

pub(crate) fn array32(
    reader: &mut Reader<'_>,
    field: &'static str,
) -> Result<[u8; 32], SerializeError> {
    let bytes = reader.take(32, field)?;
    let mut out = [0u8; 32];
    out.copy_from_slice(bytes);
    Ok(out)
}

/// Кодирует аккаунт в канонические байты.
pub fn encode_account(account: &AccountWire) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.u16(FORMAT_VERSION);
    writer.u64(account.nonce);
    writer.u128(account.balance);
    writer.out.extend_from_slice(&account.code_hash);
    writer.out.extend_from_slice(&account.storage_root);
    writer.out
}

/// Декодирует аккаунт, проверяя версию и длину до аллокации.
pub fn decode_account(bytes: &[u8]) -> Result<AccountWire, SerializeError> {
    let mut reader = Reader::new(bytes);
    let version = reader.u16("format_version")?;
    check_version(version)?;
    let nonce = reader.u64("nonce")?;
    let balance = reader.u128("balance")?;
    let code_hash = array32(&mut reader, "code_hash")?;
    let storage_root = array32(&mut reader, "storage_root")?;
    reader.finish()?;
    Ok(AccountWire {
        nonce,
        balance,
        code_hash,
        storage_root,
    })
}

/// Кодирует узел SMT в канонические байты (формат фиксирован независимо от хэша).
pub fn encode_node(node: &NodeWire) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.u16(FORMAT_VERSION);
    match node {
        NodeWire::Leaf { key, value } => {
            writer.u8(0);
            writer.out.extend_from_slice(key);
            writer.bytes(value);
        }
        NodeWire::Branch { left, right } => {
            writer.u8(1);
            writer.out.extend_from_slice(left);
            writer.out.extend_from_slice(right);
        }
    }
    writer.out
}

/// Декодирует узел SMT; неполный вход и неизвестный тег → типизированная ошибка.
pub fn decode_node(bytes: &[u8]) -> Result<NodeWire, SerializeError> {
    let mut reader = Reader::new(bytes);
    let version = reader.u16("format_version")?;
    check_version(version)?;
    match reader.u8("node.tag")? {
        0 => {
            let key = array32(&mut reader, "node.key")?;
            let value = reader.len_prefixed(MAX_NODE_VALUE_LEN, "node.value")?;
            reader.finish()?;
            Ok(NodeWire::Leaf { key, value })
        }
        1 => {
            let left = array32(&mut reader, "node.left")?;
            let right = array32(&mut reader, "node.right")?;
            reader.finish()?;
            Ok(NodeWire::Branch { left, right })
        }
        tag => Err(SerializeError::InvalidTag {
            field: "node.tag",
            tag,
        }),
    }
}

/// Версия формата witness v2; эволюционирует независимо от `FORMAT_VERSION`.
pub const WITNESS_FORMAT_VERSION: u16 = 1;

/// TODO(ADR-0008 amendment): зафиксировать лимит числа узлов в proof в ADR.
pub const MAX_WITNESS_NODES: usize = 4096;
/// TODO(ADR-0008 amendment): зафиксировать лимит числа ключей в multi-proof.
pub const MAX_PROOF_KEYS: usize = 1024;
/// TODO(ADR-0008 amendment): зафиксировать лимит числа code preimages.
pub const MAX_CODE_PREIMAGES: usize = 64;
/// Лимит длины байткода контракта (ROADMAP Этап 1, P1-06).
pub const MAX_CODE_LEN: usize = 24 * 1024;

/// TODO(ADR-0014 amendment): зафиксировать лимит числа receipt в блоке.
pub const MAX_RECEIPTS_PER_BLOCK: usize = 1024;
/// TODO(ADR-0014 amendment): зафиксировать лимит числа логов в receipt.
pub const MAX_RECEIPT_LOGS: usize = 32;
/// TODO(ADR-0014 amendment): зафиксировать лимит длины одного лога.
pub const MAX_LOG_LEN: usize = 4096;

/// Успешный статус исполнения (инвариант #13).
pub const RECEIPT_STATUS_SUCCESS: u8 = 1;
/// Неуспешный статус исполнения (инвариант #13).
pub const RECEIPT_STATUS_FAILURE: u8 = 0;

/// Неизменяемый receipt исполнения (инвариант #13, P1-08 расширит тип).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// `RECEIPT_STATUS_SUCCESS` или `RECEIPT_STATUS_FAILURE`.
    pub status: u8,
    /// Потраченный gas; проверка значения — P1-05 (UFC-030).
    pub gas_used: u64,
    /// Логи, испущенные контрактом.
    pub logs: Vec<Vec<u8>>,
}

/// Каноническое представление узла storage-поддерева с адресом владельца.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageNodeWire {
    /// Адрес контракта — владельца поддерева.
    pub address: [u8; 32],
    /// Узел SMT.
    pub node: NodeWire,
}

/// Компактный multi-proof: узлы аккаунтов и storage-поддеревьев без дублей.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageProofWire {
    /// Узлы на путях к аккаунтам (основное дерево).
    pub account_nodes: Vec<NodeWire>,
    /// Узлы на путях к слотам (по одному поддереву на адрес).
    pub storage_nodes: Vec<StorageNodeWire>,
}

/// Код контракта, поставляемый вместе с witness'ом (ADR-0008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodePreimageWire {
    /// Ожидаемый blake3-хэш кода (вычисляется через `StateHasher`).
    pub code_hash: [u8; 32],
    /// Байты байткода.
    pub code: Vec<u8>,
}

/// Witness v2: доказательства доступа и code preimages (ADR-0008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WitnessWire {
    /// Версия формата witness (независим от `FORMAT_VERSION`).
    pub format_version: u16,
    /// Компактный multi-proof по затронутым ключам.
    pub storage: StorageProofWire,
    /// Код контрактов для stateless-исполнения.
    pub code_preimages: Vec<CodePreimageWire>,
}

/// Преобразует число логов receipt в `u32`-префикс без молчаливого усечения (BF-21).
fn receipt_log_count(len: usize) -> Result<u32, SerializeError> {
    u32::try_from(len).map_err(|_| SerializeError::LogCountOverflow)
}

/// Кодирует receipt в канонические байты; переполнение счётчика логов —
/// типизированная ошибка, а не усечение до `u32::MAX` (BF-21).
pub fn encode_receipt(receipt: &Receipt) -> Result<Vec<u8>, SerializeError> {
    let mut writer = Writer::default();
    writer.u16(FORMAT_VERSION);
    writer.u8(receipt.status);
    writer.u64(receipt.gas_used);
    writer.u32(receipt_log_count(receipt.logs.len())?);
    for log in &receipt.logs {
        writer.bytes(log);
    }
    Ok(writer.out)
}

/// `receipt_hash = Blake3Hasher::hash(канонические байты receipt)`
/// (инвариант #13, ADR-0008 Amendment 1). Вычисляется через [`txid`], то есть
/// через тот же хэш-трейт, что и остальные L1-идентификаторы.
/// Используется как доказательство иммутабельности: receipt создаётся один раз
/// и никогда не мутирует.
pub fn receipt_hash(receipt: &Receipt) -> Result<[u8; 32], SerializeError> {
    Ok(txid(&encode_receipt(receipt)?))
}

/// Декодирует receipt; неполный вход и лимиты → типизированная ошибка.
pub fn decode_receipt(bytes: &[u8]) -> Result<Receipt, SerializeError> {
    let mut reader = Reader::new(bytes);
    let version = reader.u16("receipt.format_version")?;
    check_version(version)?;
    let status = reader.u8("receipt.status")?;
    let gas_used = reader.u64("receipt.gas_used")?;
    let count = usize::try_from(reader.u32("receipt.logs.len")?).unwrap_or(usize::MAX);
    if count > MAX_RECEIPT_LOGS {
        return Err(SerializeError::LimitExceeded {
            field: "receipt.logs.len",
            len: count,
            max: MAX_RECEIPT_LOGS,
        });
    }
    let mut logs = Vec::with_capacity(count);
    for _ in 0..count {
        logs.push(reader.len_prefixed(MAX_LOG_LEN, "receipt.log")?);
    }
    reader.finish()?;
    Ok(Receipt {
        status,
        gas_used,
        logs,
    })
}

/// Кодирует witness v2 в канонические байты.
pub fn encode_witness(witness: &WitnessWire) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.u16(witness.format_version);
    writer.u32(u32::try_from(witness.storage.account_nodes.len()).unwrap_or(u32::MAX));
    for node in &witness.storage.account_nodes {
        writer.bytes(&encode_node(node));
    }
    writer.u32(u32::try_from(witness.storage.storage_nodes.len()).unwrap_or(u32::MAX));
    for entry in &witness.storage.storage_nodes {
        writer.out.extend_from_slice(&entry.address);
        writer.bytes(&encode_node(&entry.node));
    }
    writer.u32(u32::try_from(witness.code_preimages.len()).unwrap_or(u32::MAX));
    for preimage in &witness.code_preimages {
        writer.out.extend_from_slice(&preimage.code_hash);
        writer.bytes(&preimage.code);
    }
    writer.out
}

fn read_nodes(
    reader: &mut Reader<'_>,
    field: &'static str,
) -> Result<Vec<NodeWire>, SerializeError> {
    let count = usize::try_from(reader.u32(field)?).unwrap_or(usize::MAX);
    if count > MAX_WITNESS_NODES {
        return Err(SerializeError::LimitExceeded {
            field,
            len: count,
            max: MAX_WITNESS_NODES,
        });
    }
    let mut nodes = Vec::with_capacity(count);
    for _ in 0..count {
        nodes.push(decode_node(reader.take_node_bytes()?)?);
    }
    Ok(nodes)
}

/// Декодирует witness v2; лимиты проверяются до аллокации.
pub fn decode_witness(bytes: &[u8]) -> Result<WitnessWire, SerializeError> {
    let mut reader = Reader::new(bytes);
    let format_version = reader.u16("witness.format_version")?;
    if format_version != WITNESS_FORMAT_VERSION {
        return Err(SerializeError::InvalidVersion {
            found: format_version,
            expected: WITNESS_FORMAT_VERSION,
        });
    }
    let account_nodes = read_nodes(&mut reader, "witness.account_nodes")?;
    let storage_count =
        usize::try_from(reader.u32("witness.storage_nodes.len")?).unwrap_or(usize::MAX);
    if storage_count > MAX_WITNESS_NODES {
        return Err(SerializeError::LimitExceeded {
            field: "witness.storage_nodes.len",
            len: storage_count,
            max: MAX_WITNESS_NODES,
        });
    }
    let mut storage_nodes = Vec::with_capacity(storage_count);
    for _ in 0..storage_count {
        let address = array32(&mut reader, "witness.storage.address")?;
        let node = decode_node(reader.take_node_bytes()?)?;
        storage_nodes.push(StorageNodeWire { address, node });
    }
    let preimage_count =
        usize::try_from(reader.u32("witness.code_preimages.len")?).unwrap_or(usize::MAX);
    if preimage_count > MAX_CODE_PREIMAGES {
        return Err(SerializeError::LimitExceeded {
            field: "witness.code_preimages.len",
            len: preimage_count,
            max: MAX_CODE_PREIMAGES,
        });
    }
    let mut code_preimages = Vec::with_capacity(preimage_count);
    for _ in 0..preimage_count {
        let code_hash = array32(&mut reader, "witness.code_hash")?;
        let code = reader.len_prefixed(MAX_CODE_LEN, "witness.code")?;
        code_preimages.push(CodePreimageWire { code_hash, code });
    }
    reader.finish()?;
    Ok(WitnessWire {
        format_version,
        storage: StorageProofWire {
            account_nodes,
            storage_nodes,
        },
        code_preimages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_log_count_is_fail_typed_on_u32_overflow() {
        assert_eq!(receipt_log_count(0), Ok(0));
        assert_eq!(
            receipt_log_count(MAX_RECEIPT_LOGS),
            Ok(MAX_RECEIPT_LOGS as u32)
        );
        assert_eq!(
            receipt_log_count(usize::try_from(u32::MAX).unwrap_or(usize::MAX)),
            Ok(u32::MAX)
        );
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(
                receipt_log_count(u32::MAX as usize + 1),
                Err(SerializeError::LogCountOverflow)
            );
            assert_eq!(
                receipt_log_count(usize::MAX),
                Err(SerializeError::LogCountOverflow)
            );
        }
        assert_eq!(
            SerializeError::LogCountOverflow.to_string(),
            "receipt log count overflow"
        );
    }

    #[test]
    fn receipt_roundtrip_at_max_logs_boundary() {
        let receipt = Receipt {
            status: RECEIPT_STATUS_SUCCESS,
            gas_used: 42,
            logs: (0..MAX_RECEIPT_LOGS).map(|i| vec![i as u8]).collect(),
        };
        let bytes = encode_receipt(&receipt).expect("encode receipt");
        assert_eq!(decode_receipt(&bytes), Ok(receipt.clone()));
        assert_eq!(receipt_hash(&receipt), Ok(txid(&bytes)));
    }
}
