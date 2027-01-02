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
    0xcf, 0x92, 0xa9, 0xee, 0x2e, 0x5a, 0x32, 0x7c, 0xe9, 0x41, 0x66, 0xb5, 0x63, 0x7e, 0x48, 0xe4,
    0xff, 0xda, 0x30, 0x04, 0x2a, 0x09, 0x7e, 0x80, 0xb0, 0xb7, 0x3f, 0xb5, 0x36, 0x76, 0x27, 0x73,
];

/// Ожидаемый blake3-хэш детерминированного regtest-генезиса из
/// `config/genesis.regtest.json` (`chain_id = 3`, HRP `rufc1`; P1-11/P1-13).
///
/// Отдельная зафиксированная константа: встроенная нода проверяет именно её,
/// не подменяя `EXPECTED_GENESIS_HASH` testnet-фикстуры (инв. #10).
pub const EXPECTED_REGTEST_GENESIS_HASH: [u8; 32] = [
    0xe2, 0x92, 0xb0, 0x55, 0xce, 0x75, 0xf8, 0xa2, 0xc9, 0x8f, 0xda, 0xa9, 0xf3, 0xdf, 0x6a, 0xc9,
    0xd5, 0x4a, 0xd0, 0x27, 0x62, 0x82, 0xf3, 0x14, 0x51, 0xdc, 0x32, 0x07, 0x3b, 0x16, 0x48, 0x75,
];
