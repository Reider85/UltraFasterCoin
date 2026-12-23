#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Keystore round-trip, проверка пароля и отсутствие секретов в файле (UFC-009).

use ufc_wallet::{
    error::Error,
    hd::{derive_secret, generate_mnemonic, parse_mnemonic},
    keystore::{
        agent_secret, decrypt_agent, decrypt_agent_mnemonic, decrypt_operator, encrypt_agent,
        encrypt_agent_mnemonic, encrypt_operator, operator_secret, AgentKeystore, OperatorKeystore,
        PBKDF2_ITERATIONS,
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

#[test]
fn agent_mnemonic_keystore_roundtrip() {
    let mnemonic = generate_mnemonic();
    let phrase = mnemonic.phrase();
    let file = encrypt_agent_mnemonic(phrase, "correct horse").expect("encrypt mnemonic");

    let restored = decrypt_agent_mnemonic(&file, "correct horse").expect("decrypt mnemonic");
    assert_eq!(restored.phrase(), phrase);

    let path = ufc_wallet::hd::account_path(0, 0);
    let original_key = derive_secret(&mnemonic, &path, "").expect("derive original");
    let restored_key = derive_secret(&restored, &path, "").expect("derive restored");
    assert_eq!(
        original_key.secret_bytes(),
        restored_key.secret_bytes(),
        "HD-деривация после переоткрытия совпадает"
    );

    assert!(matches!(
        decrypt_agent_mnemonic(&file, "wrong"),
        Err(Error::InvalidPassword)
    ));
    assert!(!file.windows(phrase.len()).any(|w| w == phrase.as_bytes()));
    assert!(!file.windows(PASSWORD.len()).any(|w| w == PASSWORD));
    assert!(matches!(
        encrypt_agent_mnemonic("not a valid bip39 phrase", "correct horse"),
        Err(Error::Bip32(_))
    ));
    assert_eq!(
        parse_mnemonic(phrase).expect("valid phrase").phrase(),
        phrase
    );
}
