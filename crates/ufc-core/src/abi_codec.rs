//! Каноническая упаковка аргументов вызова контракта (UFC-032, P1-07).
//!
//! OSI-слой описания интерфейса (JSON ABI) живёт в `ufc-vm-wasm`; здесь
//! зафиксированы только детерминированные байты (инвариант #11): канонический
//! кодек не зависит от JSON, от I/O и от платформы. Контракт получает/возвращает
//! байты, ABI описывает их структуру вне consensus-пути.
//!
//! Формат калл-данных: `u16 format_version` | `u8[4] selector` | `u32 count` |
//! повторяющиеся `u8 tag` + значение. Целые — little-endian фиксированной
//! ширины, переменные длины — `u32 length-prefix`, лимиты проверяются до
//! аллокации, любые некорректные входы дают типизированную ошибку без паники.
//!
//! TODO(ADR-0007 amendment): схема тегов, вывод селектора из сигнатуры,
//! представление u256/i256/address (32 байта LE) и пределы вложенности —
//! provisional-константы, требующие ревью ADR.

use thiserror::Error;

use crate::serialize::MAX_PAYLOAD_LEN;

/// Версия формата канонической упаковки аргументов.
pub const ABI_FORMAT_VERSION: u16 = 1;
/// Длина селектора функции (первые 4 байта blake3 от каноничной сигнатуры).
pub const ABI_SELECTOR_LEN: usize = 4;
/// Максимальное число элементов массива/пар fixed map и аргументов вызова.
///
/// TODO(ADR-0007 amendment): зафиксировать лимит в ADR.
pub const MAX_ABI_ITEMS: usize = 1024;
/// Максимальная длина `bytes`/`string` аргумента.
pub const MAX_ABI_VALUE_LEN: usize = MAX_PAYLOAD_LEN;
/// Максимальная глубина вложенности типов (защита от stack overflow на decode).
///
/// TODO(ADR-0007 amendment): зафиксировать лимит в ADR.
pub const MAX_ABI_DEPTH: usize = 16;

/// Тег `u256`: 32 байта little-endian.
pub const TAG_U256: u8 = 0x01;
/// Тег `i256`: 32 байта little-endian, дополнительный код.
pub const TAG_I256: u8 = 0x02;
/// Тег `bytes`: `u32 length-prefix` + байты.
pub const TAG_BYTES: u8 = 0x03;
/// Тег `bool`: один байт 0 или 1.
pub const TAG_BOOL: u8 = 0x04;
/// Тег `address`: 32 байта (сырой адрес контракта/аккаунта).
pub const TAG_ADDRESS: u8 = 0x05;
/// Тег `string`: `u32 length-prefix` + UTF-8 байты.
pub const TAG_STRING: u8 = 0x06;
/// Тег массива: `u32 count` + элементы с тегами.
pub const TAG_ARRAY: u8 = 0x07;
/// Тег fixed map: `u32 count` + пары (ключ с тегом, значение с тегом).
pub const TAG_FIXED_MAP: u8 = 0x08;

/// Ошибки канонического ABI-кодека (инвариант #29: без паник и фиктивных данных).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AbiCodecError {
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
    /// Неподдерживаемая версия формата упаковки.
    #[error("invalid ABI version: found {found}, expected {expected}")]
    InvalidVersion {
        /// Найденная версия.
        found: u16,
        /// Ожидаемая версия.
        expected: u16,
    },
    /// Недопустимый тег типа.
    #[error("invalid tag for {field}: {tag}")]
    InvalidTag {
        /// Поле с тегом.
        field: &'static str,
        /// Значение тега.
        tag: u8,
    },
    /// Байт bool не равен 0 или 1.
    #[error("invalid bool byte: {value}")]
    InvalidBool {
        /// Прочитанное значение.
        value: u8,
    },
    /// Строка не является корректным UTF-8.
    #[error("invalid utf-8 for {field}")]
    InvalidUtf8 {
        /// Поле со строкой.
        field: &'static str,
    },
    /// Длина/счётчик превышает предел (проверено до аллокации).
    #[error("limit exceeded for {field}: len {len}, max {max}")]
    LimitExceeded {
        /// Поле с избыточной длиной.
        field: &'static str,
        /// Заявленная длина или счётчик.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Глубина вложенности превышает предел.
    #[error("ABI depth limit exceeded: {depth} > {max}")]
    DepthLimitExceeded {
        /// Фактическая глубина.
        depth: usize,
        /// Предел.
        max: usize,
    },
    /// Тип значения не совпадает с типом из ABI.
    #[error("type mismatch for {field}: expected {expected}, found {found}")]
    TypeMismatch {
        /// Поле с несовпадающим типом.
        field: &'static str,
        /// Тип по ABI.
        expected: &'static str,
        /// Фактический тип значения.
        found: &'static str,
    },
    /// Число аргументов не совпадает с числом входов функции в ABI.
    #[error("argument count mismatch: expected {expected}, got {got}")]
    ArgumentCountMismatch {
        /// Ожидаемое число аргументов.
        expected: usize,
        /// Фактическое число аргументов.
        got: usize,
    },
    /// Число пар fixed map не совпадает с объявленным в ABI.
    #[error("fixed map length mismatch: expected {expected}, got {got}")]
    MapLengthMismatch {
        /// Ожидаемое число пар.
        expected: usize,
        /// Фактическое число пар.
        got: usize,
    },
    /// Селектор вызова не совпадает с селектором функции из ABI.
    #[error("selector mismatch: expected {expected:?}, found {found:?}")]
    SelectorMismatch {
        /// Ожидаемый селектор.
        expected: [u8; ABI_SELECTOR_LEN],
        /// Фактический селектор.
        found: [u8; ABI_SELECTOR_LEN],
    },
    /// После упакованных аргументов остались лишние байты.
    #[error("trailing bytes: {len}")]
    TrailingBytes {
        /// Число лишних байт.
        len: usize,
    },
}

/// Тип аргумента контракта, описанный ABI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiType {
    /// 256-битное беззнаковое целое (32 байта LE).
    U256,
    /// 256-битное знаковое целое (32 байта LE, дополнительный код).
    I256,
    /// Произвольный байтовый буфер.
    Bytes,
    /// Логический тип.
    Bool,
    /// 32-байтовый адрес.
    Address,
    /// UTF-8 строка.
    String,
    /// Однородный массив.
    Array(Box<AbiType>),
    /// Map фиксированной длины с объявленными типами ключа и значения.
    FixedMap(Box<AbiType>, Box<AbiType>, u32),
}

impl AbiType {
    /// Стабильное имя типа для сообщений об ошибках сверки с ABI.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::U256 => "u256",
            Self::I256 => "i256",
            Self::Bytes => "bytes",
            Self::Bool => "bool",
            Self::Address => "address",
            Self::String => "string",
            Self::Array(_) => "array",
            Self::FixedMap(_, _, _) => "fixed_map",
        }
    }
}

/// Значение аргумента контракта в канонической упаковке.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiValue {
    /// 256-битное беззнаковое целое (32 байта LE).
    U256([u8; 32]),
    /// 256-битное знаковое целое (32 байта LE, дополнительный код).
    I256([u8; 32]),
    /// Произвольный байтовый буфер.
    Bytes(Vec<u8>),
    /// Логический тип.
    Bool(bool),
    /// 32-байтовый адрес.
    Address([u8; 32]),
    /// UTF-8 строка.
    String(String),
    /// Однородный массив.
    Array(Vec<AbiValue>),
    /// Map фиксированной длины (пары ключ — значение).
    FixedMap(Vec<(AbiValue, AbiValue)>),
}

impl AbiValue {
    /// Тег значения в канонической упаковке.
    pub const fn tag(&self) -> u8 {
        match self {
            Self::U256(_) => TAG_U256,
            Self::I256(_) => TAG_I256,
            Self::Bytes(_) => TAG_BYTES,
            Self::Bool(_) => TAG_BOOL,
            Self::Address(_) => TAG_ADDRESS,
            Self::String(_) => TAG_STRING,
            Self::Array(_) => TAG_ARRAY,
            Self::FixedMap(_) => TAG_FIXED_MAP,
        }
    }

    /// Стабильное имя фактического типа для диагностики несовпадения с ABI.
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::U256(_) => "u256",
            Self::I256(_) => "i256",
            Self::Bytes(_) => "bytes",
            Self::Bool(_) => "bool",
            Self::Address(_) => "address",
            Self::String(_) => "string",
            Self::Array(_) => "array",
            Self::FixedMap(_) => "fixed_map",
        }
    }
}

/// Декодированный вызов: селектор функции и типизированные аргументы.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiCall {
    /// Селектор функции (первые 4 байта blake3 от сигнатуры).
    pub selector: [u8; ABI_SELECTOR_LEN],
    /// Упакованные аргументы в порядке объявления в ABI.
    pub args: Vec<AbiValue>,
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

    fn bytes(&mut self, value: &[u8]) {
        self.u32(u32::try_from(value.len()).unwrap_or(u32::MAX));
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

    fn take(&mut self, n: usize, field: &'static str) -> Result<&'a [u8], AbiCodecError> {
        let got = self.bytes.len().saturating_sub(self.pos);
        if n > got {
            return Err(AbiCodecError::UnexpectedEof {
                field,
                need: n,
                got,
            });
        }
        let start = self.pos;
        self.pos = self.pos.saturating_add(n);
        Ok(&self.bytes[start..start + n])
    }

    fn u8(&mut self, field: &'static str) -> Result<u8, AbiCodecError> {
        Ok(self.take(1, field)?[0])
    }

    fn u16(&mut self, field: &'static str) -> Result<u16, AbiCodecError> {
        let mut buf = [0u8; 2];
        buf.copy_from_slice(self.take(2, field)?);
        Ok(u16::from_le_bytes(buf))
    }

    fn u32(&mut self, field: &'static str) -> Result<u32, AbiCodecError> {
        let mut buf = [0u8; 4];
        buf.copy_from_slice(self.take(4, field)?);
        Ok(u32::from_le_bytes(buf))
    }

    fn count(&mut self, field: &'static str) -> Result<usize, AbiCodecError> {
        let value = usize::try_from(self.u32(field)?).unwrap_or(usize::MAX);
        if value > MAX_ABI_ITEMS {
            return Err(AbiCodecError::LimitExceeded {
                field,
                len: value,
                max: MAX_ABI_ITEMS,
            });
        }
        Ok(value)
    }

    fn len_prefixed(&mut self, field: &'static str) -> Result<Vec<u8>, AbiCodecError> {
        let len = usize::try_from(self.u32("abi.length")?).unwrap_or(usize::MAX);
        if len > MAX_ABI_VALUE_LEN {
            return Err(AbiCodecError::LimitExceeded {
                field,
                len,
                max: MAX_ABI_VALUE_LEN,
            });
        }
        Ok(self.take(len, field)?.to_vec())
    }

    fn finish(self) -> Result<(), AbiCodecError> {
        let len = self.bytes.len().saturating_sub(self.pos);
        if len == 0 {
            Ok(())
        } else {
            Err(AbiCodecError::TrailingBytes { len })
        }
    }
}

fn write_value(writer: &mut Writer, value: &AbiValue) {
    writer.u8(value.tag());
    match value {
        AbiValue::U256(bytes) | AbiValue::I256(bytes) | AbiValue::Address(bytes) => {
            writer.out.extend_from_slice(bytes);
        }
        AbiValue::Bool(flag) => writer.u8(u8::from(*flag)),
        AbiValue::Bytes(bytes) => writer.bytes(bytes),
        AbiValue::String(text) => writer.bytes(text.as_bytes()),
        AbiValue::Array(items) => {
            writer.u32(u32::try_from(items.len()).unwrap_or(u32::MAX));
            for item in items {
                write_value(writer, item);
            }
        }
        AbiValue::FixedMap(pairs) => {
            writer.u32(u32::try_from(pairs.len()).unwrap_or(u32::MAX));
            for (key, value) in pairs {
                write_value(writer, key);
                write_value(writer, value);
            }
        }
    }
}

fn read_value(reader: &mut Reader<'_>, depth: usize) -> Result<AbiValue, AbiCodecError> {
    if depth > MAX_ABI_DEPTH {
        return Err(AbiCodecError::DepthLimitExceeded {
            depth,
            max: MAX_ABI_DEPTH,
        });
    }
    let tag = reader.u8("abi.arg.tag")?;
    match tag {
        TAG_U256 | TAG_I256 | TAG_ADDRESS => {
            let mut bytes = [0u8; 32];
            bytes.copy_from_slice(reader.take(32, "abi.fixed32")?);
            if tag == TAG_U256 {
                Ok(AbiValue::U256(bytes))
            } else if tag == TAG_I256 {
                Ok(AbiValue::I256(bytes))
            } else {
                Ok(AbiValue::Address(bytes))
            }
        }
        TAG_BOOL => match reader.u8("abi.bool")? {
            0 => Ok(AbiValue::Bool(false)),
            1 => Ok(AbiValue::Bool(true)),
            value => Err(AbiCodecError::InvalidBool { value }),
        },
        TAG_BYTES => Ok(AbiValue::Bytes(reader.len_prefixed("abi.bytes")?)),
        TAG_STRING => {
            let bytes = reader.len_prefixed("abi.string")?;
            let text = String::from_utf8(bytes).map_err(|_| AbiCodecError::InvalidUtf8 {
                field: "abi.string",
            })?;
            Ok(AbiValue::String(text))
        }
        TAG_ARRAY => {
            let count = reader.count("abi.array.len")?;
            let mut items = Vec::with_capacity(count);
            for _ in 0..count {
                items.push(read_value(reader, depth.saturating_add(1))?);
            }
            Ok(AbiValue::Array(items))
        }
        TAG_FIXED_MAP => {
            let count = reader.count("abi.map.len")?;
            let mut pairs = Vec::with_capacity(count);
            for _ in 0..count {
                let key = read_value(reader, depth.saturating_add(1))?;
                let value = read_value(reader, depth.saturating_add(1))?;
                pairs.push((key, value));
            }
            Ok(AbiValue::FixedMap(pairs))
        }
        _ => Err(AbiCodecError::InvalidTag {
            field: "abi.arg.tag",
            tag,
        }),
    }
}

fn check_type(value: &AbiValue, expected: &AbiType, depth: usize) -> Result<(), AbiCodecError> {
    if depth > MAX_ABI_DEPTH {
        return Err(AbiCodecError::DepthLimitExceeded {
            depth,
            max: MAX_ABI_DEPTH,
        });
    }
    if value.tag() != tag_of(expected) {
        return Err(AbiCodecError::TypeMismatch {
            field: "abi.arg",
            expected: expected.name(),
            found: value.type_name(),
        });
    }
    match (value, expected) {
        (AbiValue::Array(items), AbiType::Array(elem)) => {
            for item in items {
                check_type(item, elem, depth.saturating_add(1))?;
            }
            Ok(())
        }
        (AbiValue::FixedMap(pairs), AbiType::FixedMap(key_ty, val_ty, len)) => {
            let expected_len = usize::try_from(*len).unwrap_or(usize::MAX);
            if pairs.len() != expected_len {
                return Err(AbiCodecError::MapLengthMismatch {
                    expected: expected_len,
                    got: pairs.len(),
                });
            }
            for (key, val) in pairs {
                check_type(key, key_ty, depth.saturating_add(1))?;
                check_type(val, val_ty, depth.saturating_add(1))?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

const fn tag_of(ty: &AbiType) -> u8 {
    match ty {
        AbiType::U256 => TAG_U256,
        AbiType::I256 => TAG_I256,
        AbiType::Bytes => TAG_BYTES,
        AbiType::Bool => TAG_BOOL,
        AbiType::Address => TAG_ADDRESS,
        AbiType::String => TAG_STRING,
        AbiType::Array(_) => TAG_ARRAY,
        AbiType::FixedMap(_, _, _) => TAG_FIXED_MAP,
    }
}

/// Кодирует вызов контракта в канонические байты (инвариант #11).
pub fn encode_abi_call(selector: &[u8; ABI_SELECTOR_LEN], args: &[AbiValue]) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.u16(ABI_FORMAT_VERSION);
    writer.out.extend_from_slice(selector);
    writer.u32(u32::try_from(args.len()).unwrap_or(u32::MAX));
    for arg in args {
        write_value(&mut writer, arg);
    }
    writer.out
}

/// Декодирует канонические байты вызова; любые нарушения формата — типизированная ошибка.
pub fn decode_abi_call(bytes: &[u8]) -> Result<AbiCall, AbiCodecError> {
    let mut reader = Reader::new(bytes);
    let found = reader.u16("abi.format_version")?;
    if found != ABI_FORMAT_VERSION {
        return Err(AbiCodecError::InvalidVersion {
            found,
            expected: ABI_FORMAT_VERSION,
        });
    }
    let mut selector = [0u8; ABI_SELECTOR_LEN];
    selector.copy_from_slice(reader.take(ABI_SELECTOR_LEN, "abi.selector")?);
    let count = reader.count("abi.args.len")?;
    let mut args = Vec::with_capacity(count);
    for _ in 0..count {
        args.push(read_value(&mut reader, 0)?);
    }
    reader.finish()?;
    Ok(AbiCall { selector, args })
}

/// Сверяет декодированный вызов с описанием функции из ABI.
pub fn verify_abi_types(call: &AbiCall, types: &[AbiType]) -> Result<(), AbiCodecError> {
    if call.args.len() != types.len() {
        return Err(AbiCodecError::ArgumentCountMismatch {
            expected: types.len(),
            got: call.args.len(),
        });
    }
    for (value, expected) in call.args.iter().zip(types) {
        check_type(value, expected, 0)?;
    }
    Ok(())
}

/// Сверяет селектор вызова с ожидаемым селектором функции из ABI.
pub fn verify_abi_selector(
    call: &AbiCall,
    expected: &[u8; ABI_SELECTOR_LEN],
) -> Result<(), AbiCodecError> {
    if call.selector == *expected {
        Ok(())
    } else {
        Err(AbiCodecError::SelectorMismatch {
            expected: *expected,
            found: call.selector,
        })
    }
}
