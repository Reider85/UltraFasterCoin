//! Keystore: AES-256-GCM + PBKDF2-HMAC-SHA256 ≥210k (инварианты #15, #24).
//!
//! `OperatorKeystore` и `AgentKeystore` — разные newtype-обёртки: конверсия
//! между ними не определена, поэтому MCP/ACP-код физически не может принять
//! операторский ключ.

use crate::error::Error;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use bip32::Mnemonic;
use rand::{rngs::OsRng, RngCore};
use secp256k1::SecretKey;
use sha2::Sha256;
use zeroize::Zeroizing;

/// Число итераций PBKDF2-HMAC-SHA256 (минимум по ADR-0006).
pub const PBKDF2_ITERATIONS: u32 = 210_000;
/// Версия формата файла keystore.
pub const KEYSTORE_VERSION: u16 = 1;
/// Максимальная длина BIP-39 мнемоники в байтах (24 слова × 8 + пробелы; лимит до аллокации).
pub const MAX_MNEMONIC_PHRASE_LEN: usize = 256;

const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const SECRET_LEN: usize = 32;
const TAG_LEN: usize = 16;

/// Операторский ключ: может использоваться только операторскими путями.
#[derive(Clone)]
pub struct OperatorKeystore(SecretKey);

/// Агентский ключ: единственный тип, принимаемый agent-функциями.
#[derive(Clone)]
pub struct AgentKeystore(SecretKey);

impl OperatorKeystore {
    /// Генерирует новый операторский ключ.
    pub fn generate() -> Self {
        Self(SecretKey::new(&mut OsRng))
    }

    /// Создаёт обёртку из уже существующего секретного ключа.
    pub fn from_secret(secret: SecretKey) -> Self {
        Self(secret)
    }
}

impl AgentKeystore {
    /// Генерирует новый агентский ключ.
    pub fn generate() -> Self {
        Self(SecretKey::new(&mut OsRng))
    }

    /// Создаёт обёртку из уже существующего секретного ключа.
    pub fn from_secret(secret: SecretKey) -> Self {
        Self(secret)
    }
}

/// Доступ к секрету оператора (только operator-пути).
pub fn operator_secret(keystore: &OperatorKeystore) -> &SecretKey {
    &keystore.0
}

/// Доступ к секрету агента (только agent-пути).
///
/// Передача `OperatorKeystore` сюда не компилируется (инвариант #24):
///
/// ```compile_fail
/// use ufc_wallet::keystore::{agent_secret, OperatorKeystore};
/// let operator = OperatorKeystore::generate();
/// let _ = agent_secret(&operator);
/// ```
pub fn agent_secret(keystore: &AgentKeystore) -> &SecretKey {
    &keystore.0
}

fn derive_key(password: &str, salt: &[u8]) -> [u8; SECRET_LEN] {
    let mut key = [0u8; SECRET_LEN];
    pbkdf2::pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, PBKDF2_ITERATIONS, &mut key);
    key
}

fn take<'a>(
    bytes: &'a [u8],
    pos: &mut usize,
    len: usize,
    reason: &'static str,
) -> Result<&'a [u8], Error> {
    let remaining = bytes.len().saturating_sub(*pos);
    if len > remaining {
        return Err(Error::InvalidKeystoreFormat { reason });
    }
    let start = *pos;
    *pos += len;
    Ok(&bytes[start..*pos])
}

fn encrypt_plaintext(plaintext: &[u8], password: &str) -> Result<Vec<u8>, Error> {
    if plaintext.len() > MAX_MNEMONIC_PHRASE_LEN {
        return Err(Error::PlaintextTooLong {
            len: plaintext.len(),
            max: MAX_MNEMONIC_PHRASE_LEN,
        });
    }
    if plaintext.is_empty() {
        return Err(Error::InvalidKeystoreFormat {
            reason: "empty plaintext",
        });
    }

    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce);

    let key = Zeroizing::new(derive_key(password, &salt));
    let cipher = Aes256Gcm::new_from_slice(&key[..]).map_err(|_| Error::InvalidKeystoreFormat {
        reason: "key length",
    })?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext)
        .map_err(|_| Error::InvalidPassword)?;

    let len = u32::try_from(ciphertext.len()).unwrap_or(u32::MAX);
    let mut out = Vec::with_capacity(2 + SALT_LEN + NONCE_LEN + 4 + ciphertext.len());
    out.extend_from_slice(&KEYSTORE_VERSION.to_le_bytes());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

fn decrypt_plaintext(
    bytes: &[u8],
    password: &str,
    max_len: usize,
) -> Result<Zeroizing<Vec<u8>>, Error> {
    let mut pos = 0usize;

    let mut version = [0u8; 2];
    version.copy_from_slice(take(bytes, &mut pos, 2, "version")?);
    if u16::from_le_bytes(version) != KEYSTORE_VERSION {
        return Err(Error::InvalidKeystoreFormat { reason: "version" });
    }

    let salt = take(bytes, &mut pos, SALT_LEN, "salt")?;
    let nonce = take(bytes, &mut pos, NONCE_LEN, "nonce")?;

    let mut length = [0u8; 4];
    length.copy_from_slice(take(bytes, &mut pos, 4, "length")?);
    let ciphertext_len = usize::try_from(u32::from_le_bytes(length)).unwrap_or(usize::MAX);
    if ciphertext_len > max_len.saturating_add(TAG_LEN) {
        return Err(Error::InvalidKeystoreFormat {
            reason: "plaintext length",
        });
    }
    let ciphertext = take(bytes, &mut pos, ciphertext_len, "ciphertext")?;
    if !bytes[pos..].is_empty() {
        return Err(Error::InvalidKeystoreFormat {
            reason: "trailing bytes",
        });
    }

    let key = Zeroizing::new(derive_key(password, salt));
    let cipher = Aes256Gcm::new_from_slice(&key[..]).map_err(|_| Error::InvalidKeystoreFormat {
        reason: "key length",
    })?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(nonce), ciphertext)
        .map_err(|_| Error::InvalidPassword)?;
    Ok(Zeroizing::new(plaintext))
}

fn encrypt_secret(secret: &SecretKey, password: &str) -> Result<Vec<u8>, Error> {
    encrypt_plaintext(&secret.secret_bytes(), password)
}

fn decrypt_secret(bytes: &[u8], password: &str) -> Result<SecretKey, Error> {
    let plaintext = decrypt_plaintext(bytes, password, SECRET_LEN)?;
    if plaintext.len() != SECRET_LEN {
        return Err(Error::InvalidKeystoreFormat {
            reason: "plaintext length",
        });
    }
    SecretKey::from_slice(&plaintext).map_err(Error::from)
}

/// Шифрует операторский ключ в файл.
pub fn encrypt_operator(keystore: &OperatorKeystore, password: &str) -> Result<Vec<u8>, Error> {
    encrypt_secret(&keystore.0, password)
}

/// Загружает операторский ключ из файла по паролю.
pub fn decrypt_operator(bytes: &[u8], password: &str) -> Result<OperatorKeystore, Error> {
    Ok(OperatorKeystore(decrypt_secret(bytes, password)?))
}

/// Шифрует агентский ключ в файл.
pub fn encrypt_agent(keystore: &AgentKeystore, password: &str) -> Result<Vec<u8>, Error> {
    encrypt_secret(&keystore.0, password)
}

/// Загружает агентский ключ из файла по паролю.
pub fn decrypt_agent(bytes: &[u8], password: &str) -> Result<AgentKeystore, Error> {
    Ok(AgentKeystore(decrypt_secret(bytes, password)?))
}

/// Шифрует BIP-39 мнемонику агентского кошелька (инварианты #15, #24).
///
/// Мнемоника проверяется по контрольной сумме ДО шифрования; секрет записывается
/// только через этот API, конфиг/логи UI не содержат фразы.
pub fn encrypt_agent_mnemonic(phrase: &str, password: &str) -> Result<Vec<u8>, Error> {
    crate::hd::parse_mnemonic(phrase)?;
    encrypt_plaintext(phrase.as_bytes(), password)
}

/// Дешифрует BIP-39 мнемонику агентского кошелька по паролю.
///
/// Неверный пароль → `Error::InvalidPassword`; повреждённая фраза →
/// `Error::Bip32` (или `InvalidKeystoreFormat`), без паники.
pub fn decrypt_agent_mnemonic(bytes: &[u8], password: &str) -> Result<Mnemonic, Error> {
    let mut plaintext = decrypt_plaintext(bytes, password, MAX_MNEMONIC_PHRASE_LEN)?;
    let phrase = Zeroizing::new(String::from_utf8(std::mem::take(&mut *plaintext)).map_err(
        |_| Error::InvalidKeystoreFormat {
            reason: "mnemonic utf8",
        },
    )?);
    crate::hd::parse_mnemonic(&phrase)
}
