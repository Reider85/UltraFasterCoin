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

/// Ожидаемый blake3-хэш детерминированного regtest-генезиса из
/// `config/genesis.regtest.json` (`chain_id = 3`, HRP `rufc1`; P1-11/P1-13).
///
/// Отдельная зафиксированная константа: встроенная нода проверяет именно её,
/// не подменяя `EXPECTED_GENESIS_HASH` testnet-фикстуры (инв. #10).
pub const EXPECTED_REGTEST_GENESIS_HASH: [u8; 32] = [
    0xa9, 0x9b, 0xea, 0xa3, 0x29, 0x9d, 0xc9, 0x8e, 0xc1, 0x37, 0x33, 0xa0, 0xf0, 0xe8, 0x19, 0x45,
    0xb4, 0x7f, 0xd2, 0xd3, 0x22, 0xb0, 0xe4, 0x2c, 0xd1, 0xc3, 0xfd, 0xa4, 0x48, 0x7c, 0x69, 0x19,
];
