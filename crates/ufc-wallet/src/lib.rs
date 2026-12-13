//! `ufc-wallet` — криптография ключей UltraFasterCoin.
//!
//! secp256k1 ECDSA для EOA, BLS12-381 для консенсуса, HD BIP-39/44, keystore
//! AES-256-GCM + PBKDF2 и compile-time split `OperatorKeystore` /
//! `AgentKeystore`. Зависит только от публичного `ufc-core`.
//! См. ARCHITECT.md §3.10, ADR-0006, инвариант #24.

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod address;
pub mod crypto;
pub mod error;
pub mod hd;
pub mod keystore;

/// BLS12-381 публичный ключ консенсуса (только тип; функциональность — Stage 2).
pub type BlsPublicKey = blst::min_pk::PublicKey;
