//! Версионированная таблица весов host functions (ADR-0014, P1-05/UFC-030).
//!
//! ADR-0014 задаёт механизм (instruction counting + host weights), но не
//! фиксирует чисел. Значения ниже provisional; изменение веса — consensus-
//! изменение (UFIP + activation epoch), поэтому таблица версионируется и
//! защищена golden-вектором `tests/golden/gas.json`.
//!
//! TODO(ADR-0014 amendment): зафиксировать веса в ADR и убрать пометку
//! provisional. TODO(ADR-0007 amendment): веса крипто-функций требуют
//! калибровки (benchmarks, UFC-169).

/// Версия формата весов (изменение весов — consensus-изменение).
pub const GAS_WEIGHTS_VERSION: u16 = 1;

/// Host-функция с фиксированным весом, списываемым ДО её выполнения.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostFunction {
    /// `ufc.secp256k1_verify`.
    Secp256k1Verify,
    /// `ufc.bls_verify`.
    BlsVerify,
    /// `ufc.blake3`.
    Blake3,
    /// `ufc.keccak`.
    Keccak,
    /// `ufc.storage_read`.
    StorageRead,
    /// `ufc.storage_write`.
    StorageWrite,
    /// `ufc.call`.
    Call,
    /// `ufc.delegatecall`.
    DelegateCall,
    /// `ufc.staticcall`.
    StaticCall,
    /// `ufc.block_context`.
    BlockContext,
    /// `ufc.gas_left`.
    GasLeft,
    /// `ufc.emit_log`.
    EmitLog,
    /// `ufc.precompile_call` (базовый вес; вес прекомпайла добавляется отдельно).
    PrecompileCall,
}

impl HostFunction {
    /// Все host functions в порядке таблицы весов golden-вектора.
    pub const ALL: [Self; 13] = [
        Self::Secp256k1Verify,
        Self::BlsVerify,
        Self::Blake3,
        Self::Keccak,
        Self::StorageRead,
        Self::StorageWrite,
        Self::Call,
        Self::DelegateCall,
        Self::StaticCall,
        Self::BlockContext,
        Self::GasLeft,
        Self::EmitLog,
        Self::PrecompileCall,
    ];

    /// Имя host-функции в модуле `ufc`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Secp256k1Verify => "secp256k1_verify",
            Self::BlsVerify => "bls_verify",
            Self::Blake3 => "blake3",
            Self::Keccak => "keccak",
            Self::StorageRead => "storage_read",
            Self::StorageWrite => "storage_write",
            Self::Call => "call",
            Self::DelegateCall => "delegatecall",
            Self::StaticCall => "staticcall",
            Self::BlockContext => "block_context",
            Self::GasLeft => "gas_left",
            Self::EmitLog => "emit_log",
            Self::PrecompileCall => "precompile_call",
        }
    }

    /// Provisional вес host-функции (TODO(ADR-0014 amendment)).
    pub const fn weight(self) -> u64 {
        match self {
            Self::Secp256k1Verify => 1_000,
            Self::BlsVerify => 1_500,
            Self::Blake3 | Self::Keccak => 30,
            Self::StorageRead => 100,
            Self::StorageWrite => 200,
            Self::Call | Self::DelegateCall | Self::StaticCall => 700,
            Self::BlockContext => 10,
            Self::GasLeft => 2,
            Self::EmitLog => 50,
            Self::PrecompileCall => PRECOMPILE_CALL_BASE_WEIGHT,
        }
    }
}

/// Базовый вес диспетчеризации `precompile_call`; к нему добавляется вес
/// конкретного прекомпайла из `crate::precompiles::gas_weight`.
///
/// TODO(ADR-0014 amendment): значение provisional.
pub const PRECOMPILE_CALL_BASE_WEIGHT: u64 = 10;
