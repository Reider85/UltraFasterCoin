//! `ufc-wallet` — криптография ключей UltraFasterCoin.
//!
//! secp256k1 ECDSA для EOA, BLS12-381 для консенсуса, HD BIP-39/44, keystore
//! AES-256-GCM + PBKDF2 и compile-time split `OperatorKeystore` /
//! `AgentKeystore`. Зависит только от публичного `ufc-core`.
//! См. ARCHITECT.md §3.10, ADR-0006, инвариант #24.

#![forbid(unsafe_code)]

pub mod error;
