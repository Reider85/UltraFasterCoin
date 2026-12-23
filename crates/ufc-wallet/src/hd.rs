//! HD-деривация BIP-39/44 (ADR-0006, ARCHITECT §3.10).
//!
//! БIP-39 реализован audited-крейтом `bip32` (feature `bip39`);
//! hand-written crypto запрещена.

use crate::error::Error;
pub use bip32::Mnemonic;
use bip32::{DerivationPath, Language, XPrv};
use rand::rngs::OsRng;
use secp256k1::SecretKey;

/// TODO(SLIP-44): coin_type `1234'` — placeholder по ADR-0006.
pub const COIN_TYPE: u32 = 1234;

/// Генерирует случайную BIP-39 мнемонику (английский wordlist).
pub fn generate_mnemonic() -> Mnemonic {
    Mnemonic::random(OsRng, Language::English)
}

/// Проверяет и разбирает мнемонику (контрольная сумма BIP-39).
pub fn parse_mnemonic(phrase: &str) -> Result<Mnemonic, Error> {
    Ok(Mnemonic::new(phrase, Language::English)?)
}

/// Деривирует secp256k1-ключ по BIP-32 пути из мнемоники.
pub fn derive_secret(mnemonic: &Mnemonic, path: &str, password: &str) -> Result<SecretKey, Error> {
    let seed = mnemonic.to_seed(password);
    let derivation_path: DerivationPath = path.parse()?;
    let xprv = XPrv::derive_from_path(seed.as_bytes(), &derivation_path)?;
    Ok(SecretKey::from_slice(&xprv.to_bytes())?)
}

/// Путь счёта: `m/44'/1234'/<account>'/0/<idx>`.
pub fn account_path(account: u32, index: u32) -> String {
    format!("m/44'/{COIN_TYPE}'/{account}'/0/{index}")
}

/// Путь агента: `m/44'/1234'/<agent_id>'`.
pub fn agent_path(agent_id: u32) -> String {
    format!("m/44'/{COIN_TYPE}'/{agent_id}'")
}

/// Путь sub-агента: `m/44'/1234'/<agent_id>'/0/<sub_id>`.
pub fn sub_agent_path(agent_id: u32, sub_id: u32) -> String {
    format!("m/44'/{COIN_TYPE}'/{agent_id}'/0/{sub_id}")
}

/// Путь session key: `m/44'/1234'/<agent_id>'/1/<id>`.
pub fn session_key_path(agent_id: u32, id: u32) -> String {
    format!("m/44'/{COIN_TYPE}'/{agent_id}'/1/{id}")
}
