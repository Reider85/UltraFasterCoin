//! secp256k1 ECDSA: подпись канонических байт (ADR-0006, инвариант #11).
//!
//! Подписываемый digest — `txid = blake3(canonical_bytes)` из `ufc-core`.
//! Используется только audited-крейт `secp256k1`; hand-written crypto запрещена.

use crate::error::Error;
use secp256k1::{
    ecdsa::{RecoverableSignature, RecoveryId},
    Message, PublicKey, Secp256k1, SecretKey,
};
use ufc_core::serialize::txid;

/// Длина recoverable-подписи: 1 байт recovery id + 64 байта компактной подписи.
pub const SIGNATURE_LEN: usize = 65;
/// Длина сжатого открытого ключа secp256k1.
pub const PUBLIC_KEY_LEN: usize = 33;

/// Подписывает канонические байты транзакции.
pub fn sign(tx_bytes: &[u8], secret: &SecretKey) -> Result<[u8; SIGNATURE_LEN], Error> {
    let secp = Secp256k1::new();
    let message = Message::from_digest(txid(tx_bytes));
    let signature = secp.sign_ecdsa_recoverable(&message, secret);
    let (recovery_id, compact) = signature.serialize_compact();

    let mut out = [0u8; SIGNATURE_LEN];
    out[0] = i32::from(recovery_id) as u8;
    out[1..].copy_from_slice(&compact);
    Ok(out)
}

/// Верифицирует подпись канонических байт; любая подмена байтов → ошибка.
pub fn verify(tx_bytes: &[u8], signature: &[u8], pubkey: &[u8]) -> Result<(), Error> {
    if signature.len() != SIGNATURE_LEN {
        return Err(Error::InvalidSignatureLength {
            len: signature.len(),
            expected: SIGNATURE_LEN,
        });
    }
    if pubkey.len() != PUBLIC_KEY_LEN {
        return Err(Error::InvalidPublicKeyLength {
            len: pubkey.len(),
            expected: PUBLIC_KEY_LEN,
        });
    }

    let recovery_id = RecoveryId::try_from(i32::from(signature[0]))?;
    let recoverable = RecoverableSignature::from_compact(&signature[1..], recovery_id)?;
    let public_key = PublicKey::from_slice(pubkey)?;
    let message = Message::from_digest(txid(tx_bytes));

    let secp = Secp256k1::new();
    secp.verify_ecdsa(&message, &recoverable.to_standard(), &public_key)?;
    Ok(())
}

/// Возвращает сжатый открытый ключ для секретного ключа.
pub fn public_key_bytes(secret: &SecretKey) -> [u8; PUBLIC_KEY_LEN] {
    let secp = Secp256k1::new();
    PublicKey::from_secret_key(&secp, secret).serialize()
}
