//! `ufc-api` — публичные интерфейсы UltraFasterCoin.
//!
//! JSON-RPC (`eth_*` / `ufc_*` / `agent_*`), WebSocket-подписки и CLI.
//! Потребитель публичных интерфейсов `ufc-node`, никогда не其内部ностей.
//! См. ARCHITECT.md §3.12, §9.1.

#![forbid(unsafe_code)]

pub mod error;
