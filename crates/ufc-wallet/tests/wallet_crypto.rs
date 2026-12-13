#![allow(clippy::unwrap_used, clippy::expect_used)]

//! sign/verify round-trip и отклонение подмены байтов (UFC-008).

use rand::rngs::OsRng;
use secp256k1::SecretKey;
use ufc_wallet::{
    crypto::{public_key_bytes, sign, verify, SIGNATURE_LEN},
    error::Error,
};

#[test]
fn sign_verify_roundtrip() {
    let secret = SecretKey::new(&mut OsRng);
    let pubkey = public_key_bytes(&secret);
    let tx_bytes = b"stage0 canonical transaction bytes";

    let signature = sign(tx_bytes, &secret).expect("sign");
    assert_eq!(signature.len(), SIGNATURE_LEN);
    assert!(verify(tx_bytes, &signature, &pubkey).is_ok());
}

#[test]
fn verify_rejects_substitution_and_wrong_key() {
    let secret = SecretKey::new(&mut OsRng);
    let other = SecretKey::new(&mut OsRng);
    let pubkey = public_key_bytes(&secret);
    let other_pubkey = public_key_bytes(&other);
    let tx_bytes = b"stage0 canonical transaction bytes";

    let signature = sign(tx_bytes, &secret).expect("sign");

    let mut modified = tx_bytes.to_vec();
    modified[0] ^= 0x01;
    assert!(verify(&modified, &signature, &pubkey).is_err());
    assert!(verify(tx_bytes, &signature, &other_pubkey).is_err());

    assert!(matches!(
        verify(tx_bytes, &signature[..10], &pubkey),
        Err(Error::InvalidSignatureLength { .. })
    ));
}
