//! `ufc-storage` — слой персистентности UltraFasterCoin.
//!
//! RocksDB с column families (`beacon`, `dag`, `batches`, `certs`, `blobs`,
//! `transactions`, `nonces`, `meta`, `peers`), версионированная схема и
//! миграции. Зависит только от публичного `ufc-core`. См. ARCHITECT.md §3.9.

#![forbid(unsafe_code)]

pub mod error;
