//! `ufc-core` — чистое ядро UltraFasterCoin (0 I/O).
//!
//! Содержит каноническую сериализацию, правила консенсуса, состояние,
//! VM-трейты, экономику и governance. См. ARCHITECT.md §3.2, §1.

#![forbid(unsafe_code)]

pub mod consensus_rules;
pub mod error;
pub mod serialize;
