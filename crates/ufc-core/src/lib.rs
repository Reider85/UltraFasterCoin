//! `ufc-core` — чистое ядро UltraFasterCoin (0 I/O).
//!
//! Содержит каноническую сериализацию, правила консенсуса, состояние,
//! VM-трейты, экономику и governance. См. ARCHITECT.md §3.2, §1.

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod abi_codec;
pub mod consensus_rules;
pub mod economics;
pub mod error;
pub mod event;
pub mod governance;
pub mod serialize;
pub mod state;
pub mod tx_types;
pub mod vm_traits;
pub mod witness;

/// Ожидаемый blake3-хэш детерминированного testnet-генезиса из `config/genesis.json`.
///
/// Значение вычислено из закоммиченной фикстуры (UFC-012); изменение одного
/// байта фикстуры ломает интеграционный тест.
pub const EXPECTED_GENESIS_HASH: [u8; 32] = [
    0x3a, 0xbb, 0x10, 0x70, 0x4a, 0xde, 0x7a, 0x2d, 0xb5, 0x06, 0x6d, 0xf5, 0x21, 0x96, 0x69, 0xe1,
    0xe8, 0x0c, 0x42, 0x63, 0x52, 0xd8, 0x11, 0x95, 0x50, 0x54, 0x22, 0x70, 0xe1, 0xe6, 0xfd, 0xcc,
];
