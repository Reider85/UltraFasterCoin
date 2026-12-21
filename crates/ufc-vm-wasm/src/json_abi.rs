//! JSON ABI контракта (UFC-032, P1-07): схема интерфейса и разводка с
//! каноническим бинарным кодеком `ufc_core::abi_codec`.
//!
//! `serde` здесь используется только для описания интерфейса (config/api-путь,
//! ARCHITECT §3.1). Consensus-путь — [`ufc_core::abi_codec`]: контракт
//! получает и возвращает байты, ABI описывает их структуру вне исполнения.
//! `serde_json` в крейте остаётся dev-зависимостью и в этот модуль не
//! импортируется; JSON читает только инструментарий (example `gen_wit`) и тесты.
//!
//! TODO(ADR-0007 amendment): вывод селектора из сигнатуры, представление
//! u256/i256/address и модульная арифметика event_id — provisional-решения.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ufc_core::abi_codec::{
    decode_abi_call, encode_abi_call, verify_abi_selector, verify_abi_types, AbiCall,
    AbiCodecError, AbiType, AbiValue, ABI_SELECTOR_LEN, MAX_ABI_ITEMS,
};

/// Версия схемы JSON ABI.
pub const ABI_SCHEMA_VERSION: u32 = 1;

/// Ошибки разбора и применения ABI (инвариант #29: без паник и фиктивных данных).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AbiError {
    /// Неподдерживаемая версия схемы.
    #[error("invalid ABI schema version: found {found}, expected {expected}")]
    InvalidVersion {
        /// Найденная версия.
        found: u32,
        /// Ожидаемая версия.
        expected: u32,
    },
    /// Пустое или невалидное имя функции/события/параметра.
    #[error("invalid name: {name}")]
    InvalidName {
        /// Проблемное имя.
        name: String,
    },
    /// Дублирование имени функции или события.
    #[error("duplicate name: {name}")]
    DuplicateName {
        /// Повторённое имя.
        name: String,
    },
    /// Нет функции с таким именем.
    #[error("unknown function: {name}")]
    UnknownFunction {
        /// Запрошенное имя.
        name: String,
    },
    /// Длина/счётчик ABI превышает предел канонического кодека.
    #[error("limit exceeded for {field}: len {len}, max {max}")]
    LimitExceeded {
        /// Поле ABI.
        field: &'static str,
        /// Заявленное значение.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Ошибка канонической упаковки/сверки типов (transparent).
    #[error(transparent)]
    Codec(#[from] AbiCodecError),
}

/// Описание интерфейса контракта.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbiDocument {
    /// Версия схемы (всегда 1).
    pub version: u32,
    /// Функции контракта.
    #[serde(default)]
    pub functions: Vec<FunctionAbi>,
    /// События, испускаемые через `emit_log`.
    #[serde(default)]
    pub events: Vec<EventAbi>,
}

/// Функция контракта: имя, входы и выходы.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionAbi {
    /// Имя функции.
    pub name: String,
    /// Входные параметры в порядке упаковки.
    #[serde(default)]
    pub inputs: Vec<ParamAbi>,
    /// Возвращаемые значения в порядке декодирования.
    #[serde(default)]
    pub outputs: Vec<ParamAbi>,
}

/// Событие контракта (для `emit_log`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventAbi {
    /// Имя события.
    pub name: String,
    /// Поля события.
    #[serde(default)]
    pub fields: Vec<ParamAbi>,
}

/// Именованный параметр функции или события.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParamAbi {
    /// Имя параметра.
    pub name: String,
    /// Тип параметра.
    #[serde(rename = "type")]
    pub ty: AbiTypeSpec,
}

/// Тип параметра в JSON ABI (serde-схема) с заделом на WIT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AbiTypeSpec {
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
    Array {
        /// Тип элемента.
        element: Box<AbiTypeSpec>,
    },
    /// Map фиксированной длины (длина проверяется каноническим кодеком).
    FixedMap {
        /// Тип ключа.
        key: Box<AbiTypeSpec>,
        /// Тип значения.
        value: Box<AbiTypeSpec>,
        /// Объявленное число пар.
        len: u32,
    },
}

impl AbiTypeSpec {
    /// Преобразует serde-описание типа в тип канонического декодера `ufc-core`.
    pub fn to_core(&self) -> Result<AbiType, AbiError> {
        match self {
            Self::U256 => Ok(AbiType::U256),
            Self::I256 => Ok(AbiType::I256),
            Self::Bytes => Ok(AbiType::Bytes),
            Self::Bool => Ok(AbiType::Bool),
            Self::Address => Ok(AbiType::Address),
            Self::String => Ok(AbiType::String),
            Self::Array { element } => Ok(AbiType::Array(Box::new(element.to_core()?))),
            Self::FixedMap { key, value, len } => {
                if usize::try_from(*len).unwrap_or(usize::MAX) > MAX_ABI_ITEMS {
                    return Err(AbiError::LimitExceeded {
                        field: "fixed_map.len",
                        len: usize::try_from(*len).unwrap_or(usize::MAX),
                        max: MAX_ABI_ITEMS,
                    });
                }
                Ok(AbiType::FixedMap(
                    Box::new(key.to_core()?),
                    Box::new(value.to_core()?),
                    *len,
                ))
            }
        }
    }

    /// Каноничное имя типа для вычисления селектора и ident в WIT.
    pub fn canonical_name(&self) -> String {
        match self {
            Self::U256 => "u256".to_owned(),
            Self::I256 => "i256".to_owned(),
            Self::Bytes => "bytes".to_owned(),
            Self::Bool => "bool".to_owned(),
            Self::Address => "address".to_owned(),
            Self::String => "string".to_owned(),
            Self::Array { element } => format!("array<{}>", element.canonical_name()),
            Self::FixedMap { key, value, len } => format!(
                "fixed_map<{},{},{}>",
                key.canonical_name(),
                value.canonical_name(),
                len
            ),
        }
    }
}

fn signature_name(name: &str, params: &[ParamAbi]) -> String {
    let types: Vec<String> = params.iter().map(|p| p.ty.canonical_name()).collect();
    format!("{}({})", name, types.join(","))
}

/// Проверяет схему ABI: версию, имена и уникальность (до любой упаковки).
pub fn validate_document(doc: &AbiDocument) -> Result<(), AbiError> {
    if doc.version != ABI_SCHEMA_VERSION {
        return Err(AbiError::InvalidVersion {
            found: doc.version,
            expected: ABI_SCHEMA_VERSION,
        });
    }
    let mut names = Vec::with_capacity(doc.functions.len() + doc.events.len());
    for function in &doc.functions {
        check_name(&function.name)?;
        check_params(&function.inputs)?;
        check_params(&function.outputs)?;
        check_duplicate(&mut names, &function.name)?;
    }
    for event in &doc.events {
        check_name(&event.name)?;
        check_params(&event.fields)?;
        check_duplicate(&mut names, &event.name)?;
    }
    Ok(())
}

fn check_name(name: &str) -> Result<(), AbiError> {
    if name.is_empty()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || name.as_bytes()[0].is_ascii_digit()
    {
        return Err(AbiError::InvalidName {
            name: name.to_owned(),
        });
    }
    Ok(())
}

fn check_params(params: &[ParamAbi]) -> Result<(), AbiError> {
    for param in params {
        check_name(&param.name)?;
        param.ty.to_core()?;
    }
    Ok(())
}

fn check_duplicate<'a>(names: &mut Vec<&'a str>, name: &'a str) -> Result<(), AbiError> {
    if names.contains(&name) {
        return Err(AbiError::DuplicateName {
            name: name.to_owned(),
        });
    }
    names.push(name);
    Ok(())
}

/// Находит функцию по имени.
pub fn function<'a>(doc: &'a AbiDocument, name: &str) -> Result<&'a FunctionAbi, AbiError> {
    doc.functions
        .iter()
        .find(|function| function.name == name)
        .ok_or_else(|| AbiError::UnknownFunction {
            name: name.to_owned(),
        })
}

/// Селектор функции: первые 4 байта blake3 от каноничной сигнатуры.
///
/// TODO(ADR-0007 amendment): схема вывода селектора не зафиксирована ADR.
pub fn function_selector(function: &FunctionAbi) -> [u8; ABI_SELECTOR_LEN] {
    let signature = signature_name(&function.name, &function.inputs);
    let hash = blake3::hash(signature.as_bytes());
    let mut selector = [0u8; ABI_SELECTOR_LEN];
    selector.copy_from_slice(&hash.as_bytes()[..ABI_SELECTOR_LEN]);
    selector
}

/// Идентификатор события: blake3 от каноничной сигнатуры (для фильтрации логов).
///
/// TODO(ADR-0007 amendment): схема идентификаторов событий не зафиксирована ADR.
pub fn event_id(event: &EventAbi) -> [u8; 32] {
    let signature = signature_name(&event.name, &event.fields);
    *blake3::hash(signature.as_bytes()).as_bytes()
}

/// Упаковывает вызов функции в канонические байты (serde в consensus-пути нет).
pub fn encode_call(function: &FunctionAbi, args: &[AbiValue]) -> Result<Vec<u8>, AbiError> {
    let types: Vec<AbiType> = function
        .inputs
        .iter()
        .map(|param| param.ty.to_core())
        .collect::<Result<_, _>>()?;
    let selector = function_selector(function);
    let call = AbiCall {
        selector,
        args: args.to_vec(),
    };
    verify_abi_types(&call, &types)?;
    Ok(encode_abi_call(&selector, &call.args))
}

/// Декодирует и сверяет вызов с описанием функции из ABI.
pub fn decode_call(function: &FunctionAbi, bytes: &[u8]) -> Result<Vec<AbiValue>, AbiError> {
    let types: Vec<AbiType> = function
        .inputs
        .iter()
        .map(|param| param.ty.to_core())
        .collect::<Result<_, _>>()?;
    let call = decode_abi_call(bytes)?;
    verify_abi_selector(&call, &function_selector(function))?;
    verify_abi_types(&call, &types)?;
    Ok(call.args)
}
