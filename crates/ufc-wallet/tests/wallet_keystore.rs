#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Keystore round-trip, проверка пароля и отсутствие секретов в файле (UFC-009).

use ufc_wallet::{
    error::Error,
    keystore::{
        agent_secret, decrypt_agent, decrypt_operator, encrypt_agent, encrypt_operator,
        operator_secret, AgentKeystore, OperatorKeystore, PBKDF2_ITERATIONS,
    },
};

const PASSWORD: &[u8] = b"correct horse";

#[test]
fn agent_keystore_roundtrip() {
    let keystore = AgentKeystore::generate();
    let secret = agent_secret(&keystore).secret_bytes();
    let file = encrypt_agent(&keystore, "correct horse").expect("encrypt");

    let restored = decrypt_agent(&file, "correct horse").expect("decrypt");
    assert_eq!(agent_secret(&restored).secret_bytes(), secret);

    assert!(matches!(
        decrypt_agent(&file, "wrong"),
        Err(Error::InvalidPassword)
    ));
    const { assert!(PBKDF2_ITERATIONS >= 210_000) };
    assert!(!file.windows(secret.len()).any(|w| w == secret));
    assert!(!file.windows(PASSWORD.len()).any(|w| w == PASSWORD));
}

#[test]
fn operator_keystore_roundtrip() {
    let keystore = OperatorKeystore::generate();
    let secret = operator_secret(&keystore).secret_bytes();
    let file = encrypt_operator(&keystore, "correct horse").expect("encrypt");

    let restored = decrypt_operator(&file, "correct horse").expect("decrypt");
    assert_eq!(operator_secret(&restored).secret_bytes(), secret);
    assert!(matches!(
        decrypt_operator(&file, "wrong"),
        Err(Error::InvalidPassword)
    ));
    assert!(!file.windows(secret.len()).any(|w| w == secret));
    assert!(!file.windows(PASSWORD.len()).any(|w| w == PASSWORD));
}
