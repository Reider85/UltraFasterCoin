//! `ufc-net` — P2P-слой UltraFasterCoin.
//!
//! TCP + Noise XX, length-prefixed framing с проверкой лимитов до аллокации,
//! message families `DAG_*` / `SHARD_*` / `GOSSIP` / `SYNC` / `ACP_*`.
//! Зависит только от публичного `ufc-core`. См. ARCHITECT.md §3.11, ADR-0009.

#![forbid(unsafe_code)]

pub mod error;
pub mod framing;
pub mod limits;
