//! Offline-конструктор транзакций egui-лаунчера (P1-12, UFC-179).
//!
//! Сборка, валидация формы ДО подписи, secp256k1-подпись канонических байт,
//! `sign → verify` roundtrip, экспорт/импорт канонических байтов и локальное
//! replay-предупреждение по nonce (инварианты #2, #11). Ключ deriving из
//! AgentKeystore по паролю (`ufc-wallet`); операторские ключи недоступны
//! (инвариант #24), секреты не попадают в конфиг, логи и `Debug` (инв. #15).
//! State-tracking nonce и подача tx в regtest — P1-13; blob DA — Stage 8
//! (честный unavailable, инвариант #29).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use egui::{CornerRadius, Response, Stroke, Ui};
use secp256k1::SecretKey;
use thiserror::Error;
use ufc_core::consensus_rules::{check_tx_shape, RulesError};
use ufc_core::serialize::{
    decode_transaction, encode_transaction, signed_bytes, txid, SerializeError, Transaction,
    FORMAT_VERSION, MAX_CODE_LEN, MAX_PAYLOAD_LEN, TX_TYPE_BLOB, TX_TYPE_CALL, TX_TYPE_CREATE,
    TX_TYPE_STAKE_DEPOSIT, TX_TYPE_STAKE_WITHDRAW, TX_TYPE_TRANSFER,
};
use ufc_core::tx_types::{account_key, encode_tx_payload, TxPayload, MIN_STAKE_BASE_UNITS};
use ufc_wallet::address::decode_address;
use ufc_wallet::crypto::{
    public_key_bytes, sign as sign_canonical, verify as verify_canonical, PUBLIC_KEY_LEN,
};
use ufc_wallet::hd::{account_path, derive_secret};
use ufc_wallet::keystore::decrypt_agent_mnemonic;
use zeroize::{Zeroize, Zeroizing};

use crate::error::WalletUiError;
use crate::i18n::{lookup, Key, Locale};
use crate::state_view::{self, StateKind};
use crate::tokens::{self, ColorTokens};
use crate::wallet::Network;

/// Тип транзакции, доступный в offline-конструкторе Stage 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxKind {
    /// Перевод на bech32-адрес получателя.
    Transfer,
    /// Депозит стейка валидатора.
    StakeDeposit,
    /// Вывод стейка валидатора.
    StakeWithdraw,
    /// Развёртывание контракта (ручной ввод WASM hex).
    Create,
    /// Вызов контракта по 32-байтовому ключу SMT.
    Call,
    /// DA-заготовка: честно недоступна до Stage 8 (ADR-0004).
    Blob,
}

impl TxKind {
    /// Все типы в порядке переключателя.
    pub const ALL: &[TxKind] = &[
        TxKind::Transfer,
        TxKind::StakeDeposit,
        TxKind::StakeWithdraw,
        TxKind::Create,
        TxKind::Call,
        TxKind::Blob,
    ];

    /// Тег `ufc_core::serialize::TX_TYPE_*`.
    pub const fn tag(self) -> u8 {
        match self {
            TxKind::Transfer => TX_TYPE_TRANSFER,
            TxKind::StakeDeposit => TX_TYPE_STAKE_DEPOSIT,
            TxKind::StakeWithdraw => TX_TYPE_STAKE_WITHDRAW,
            TxKind::Create => TX_TYPE_CREATE,
            TxKind::Call => TX_TYPE_CALL,
            TxKind::Blob => TX_TYPE_BLOB,
        }
    }

    /// Ключ i18n кнопки типа.
    pub const fn label_key(self) -> Key {
        match self {
            TxKind::Transfer => Key::TxTypeTransfer,
            TxKind::StakeDeposit => Key::TxTypeStakeDeposit,
            TxKind::StakeWithdraw => Key::TxTypeStakeWithdraw,
            TxKind::Create => Key::TxTypeCreate,
            TxKind::Call => Key::TxTypeCall,
            TxKind::Blob => Key::TxTypeBlob,
        }
    }

    /// Доступен ли тип для подписи на Stage 1.
    pub const fn available(self) -> bool {
        !matches!(self, TxKind::Blob)
    }

    /// Ключ i18n поля адреса (для `create`/`blob` адрес не требуется).
    pub const fn address_key(self) -> Option<Key> {
        match self {
            TxKind::Transfer => Some(Key::TxRecipient),
            TxKind::StakeDeposit | TxKind::StakeWithdraw => Some(Key::TxValidator),
            _ => None,
        }
    }
}

/// Элемент клавиатурной навигации экрана «New transaction».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusSlot {
    /// Выбор типа транзакции.
    Type,
    /// Индекс HD-аккаунта.
    Account,
    /// Разблокировка keystore по паролю.
    Unlock,
    /// Адрес получателя / валидатора.
    Address,
    /// Сумма.
    Amount,
    /// Nonce.
    Nonce,
    /// Байткод контракта (hex).
    Code,
    /// Вход вызова (hex).
    Input,
    /// Ключ контракта (hex).
    Contract,
    /// Лимит gas вызова.
    GasLimit,
    /// Подпись.
    Sign,
    /// Экспорт hex.
    Export,
    /// Экспорт в файл.
    ExportFile,
    /// Импорт hex.
    Import,
}

/// Порядок обхода элементов с клавиатуры.
pub const FOCUS_TARGETS: &[FocusSlot] = &[
    FocusSlot::Type,
    FocusSlot::Account,
    FocusSlot::Unlock,
    FocusSlot::Address,
    FocusSlot::Amount,
    FocusSlot::Nonce,
    FocusSlot::Code,
    FocusSlot::Contract,
    FocusSlot::Input,
    FocusSlot::GasLimit,
    FocusSlot::Sign,
    FocusSlot::Export,
    FocusSlot::ExportFile,
    FocusSlot::Import,
];

impl FocusSlot {
    /// Является ли элемент полем ввода текста (Enter/Space остаются для ввода).
    pub const fn is_text_input(self) -> bool {
        matches!(
            self,
            FocusSlot::Account
                | FocusSlot::Address
                | FocusSlot::Amount
                | FocusSlot::Nonce
                | FocusSlot::Code
                | FocusSlot::Contract
                | FocusSlot::Input
                | FocusSlot::GasLimit
                | FocusSlot::Import
        )
    }
}

/// Типизированные ошибки offline-конструктора.
#[derive(Debug, Error)]
pub enum TxBuildError {
    /// Ошибка `ufc-wallet` (keystore, пароль, деривация, подпись).
    #[error("wallet: {0}")]
    Wallet(#[from] WalletUiError),
    /// Keystore не разблокирован.
    #[error("keystore locked")]
    Locked,
    /// Экспорт до подписи.
    #[error("no signed transaction to export")]
    NothingSigned,
    /// Некорректный hex.
    #[error("invalid hex")]
    InvalidHex,
    /// Некорректный bech32-адрес.
    #[error("invalid bech32 address")]
    InvalidAddress,
    /// HRP адреса не совпадает с выбранной сетью.
    #[error("address HRP mismatch: expected {expected}, got {got}")]
    AddressNetwork {
        /// Ожидаемый HRP.
        expected: &'static str,
        /// Фактический HRP.
        got: &'static str,
    },
    /// Некорректная сумма.
    #[error("invalid amount")]
    InvalidAmount,
    /// Некорректный nonce.
    #[error("invalid nonce")]
    InvalidNonce,
    /// Nonce уже использован или меньше локального счётчика (replay).
    #[error("nonce replay: {nonce}")]
    NonceReplay {
        /// Введённый nonce.
        nonce: u64,
    },
    /// Нулевая сумма.
    #[error("zero amount")]
    ZeroAmount,
    /// Байткод превышает 24 КБ.
    #[error("code too large: {len} > {max}")]
    CodeTooLarge {
        /// Размер байткода.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Депозит ниже минимального стейка.
    #[error("stake below minimum: {amount} < {min}")]
    StakeBelowMinimum {
        /// Запрошенная сумма.
        amount: u128,
        /// Минимум.
        min: u128,
    },
    /// Некорректный лимит gas.
    #[error("invalid gas limit")]
    InvalidGas,
    /// Некорректный индекс аккаунта.
    #[error("invalid account index")]
    InvalidAccount,
    /// Некорректный 32-байтовый ключ контракта.
    #[error("invalid contract key")]
    InvalidContract,
    /// Blob DA появится только в Stage 8.
    #[error("blob DA unavailable until Stage 8")]
    BlobUnavailable,
    /// Ошибка канонического декодера.
    #[error("canonical codec: {0}")]
    Canonical(#[from] SerializeError),
    /// Ошибка правил консенсуса.
    #[error("consensus rules: {0}")]
    Shape(#[from] RulesError),
    /// `chain_id` импортированной tx не совпадает с сетью клиента.
    #[error("chain_id mismatch")]
    ChainMismatch,
    /// Импортированные поля не совпадают с последней подписанной tx.
    #[error("imported tx does not match last signed tx")]
    ImportMismatch,
    /// Ошибка файла транзакции.
    #[error("transaction file {path}: {detail}")]
    Io {
        /// Путь файла.
        path: String,
        /// Причина ошибки.
        detail: String,
    },
}

impl TxBuildError {
    /// Ключ i18n для отображения в UI.
    pub const fn i18n_key(&self) -> Key {
        match self {
            Self::Wallet(error) => error.i18n_key(),
            Self::Locked => Key::TxErrorLocked,
            Self::NothingSigned => Key::TxErrorNothingSigned,
            Self::InvalidHex => Key::TxErrorInvalidHex,
            Self::InvalidAddress => Key::TxErrorInvalidAddress,
            Self::AddressNetwork { .. } => Key::TxErrorAddressNetwork,
            Self::InvalidAmount => Key::TxErrorInvalidAmount,
            Self::InvalidNonce => Key::TxErrorInvalidNonce,
            Self::NonceReplay { .. } => Key::TxErrorNonceReplay,
            Self::ZeroAmount => Key::TxErrorZeroAmount,
            Self::CodeTooLarge { .. } => Key::TxErrorCodeTooLarge,
            Self::StakeBelowMinimum { .. } => Key::TxErrorStakeBelowMin,
            Self::InvalidGas => Key::TxErrorInvalidGas,
            Self::InvalidAccount => Key::TxErrorInvalidAccount,
            Self::InvalidContract => Key::TxErrorInvalidContract,
            Self::BlobUnavailable => Key::TxErrorBlobUnavailable,
            Self::Canonical(_) => Key::TxErrorCanonical,
            Self::Shape(_) => Key::TxErrorShape,
            Self::ChainMismatch => Key::TxErrorChainId,
            Self::ImportMismatch => Key::TxErrorImportMismatch,
            Self::Io { .. } => Key::TxErrorIo,
        }
    }
}

/// Подписанная и проверенная транзакция с каноническими байтами.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedTx {
    /// Каноническая структура транзакции.
    pub tx: Transaction,
    /// Типизированная полезная нагрузка.
    pub payload: TxPayload,
    /// Канонические байты (`encode_transaction`).
    pub canonical: Vec<u8>,
    /// Hex канонических байтов для экспорта/импорта.
    pub canonical_hex: String,
    /// `blake3(canonical)` в hex.
    pub txid_hex: String,
}

/// Результат импорта канонических байтов.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedTx {
    /// Декодированная транзакция.
    pub tx: Transaction,
    /// Декодированная полезная нагрузка.
    pub payload: TxPayload,
    /// Канонические байты в hex.
    pub canonical_hex: String,
    /// `blake3(canonical)` в hex.
    pub txid_hex: String,
}

/// Результат валидации формы перед подписью.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedForm {
    /// Каноническая полезная нагрузка.
    pub payload: TxPayload,
    /// Проверенный nonce.
    pub nonce: u64,
}

/// Состояние экрана «New transaction». Секреты живут только в памяти и
/// затираются при уходе с экрана; на диск уходит только зашифрованный keystore
/// через API `ufc-wallet`.
pub struct TxBuilderPanel {
    /// Путь к зашифрованному agent-keystore.
    pub path: PathBuf,
    /// Выбранная сеть (`chain_id` и HRP из единого источника).
    pub network: Network,
    /// Выбранный тип транзакции.
    pub kind: TxKind,
    /// Индекс HD-аккаунта (строка формы).
    pub account: String,
    /// Адрес получателя / валидатора (bech32).
    pub address: String,
    /// Сумма в базисных единицах.
    pub amount: String,
    /// Nonce (ручной ввод).
    pub nonce: String,
    /// Байткод контракта (hex, для `create`).
    pub code_hex: String,
    /// 32-байтовый ключ контракта SMT (hex, для `call`).
    pub contract_hex: String,
    /// Канонические аргументы вызова (hex, для `call`).
    pub input_hex: String,
    /// Лимит gas вызова (для `call`).
    pub gas_limit: String,
    /// Hex канонических байтов для импорта.
    pub import_hex: String,
    /// Подсказка «следующий по счёту» из локального счётчика клиента.
    pub next_nonce_hint: u64,
    /// Уже использованные локальные nonce (визуализация replay, инв. #2).
    pub used_nonces: BTreeSet<u64>,
    /// Успешный статус (ключ i18n).
    pub status: Option<Key>,
    /// Типизированная ошибка формы/подписи/импорта.
    pub error: Option<TxBuildError>,
    /// Последняя подписанная транзакция.
    pub last_signed: Option<SignedTx>,
    /// Последняя импортированная транзакция.
    pub last_imported: Option<ImportedTx>,
    unlocked: bool,
    secret: Zeroizing<[u8; 32]>,
    password: Zeroizing<String>,
}

impl std::fmt::Debug for TxBuilderPanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TxBuilderPanel")
            .field("path", &self.path)
            .field("network", &self.network)
            .field("kind", &self.kind)
            .field("next_nonce_hint", &self.next_nonce_hint)
            .field("used_nonces", &self.used_nonces)
            .field("status", &self.status)
            .field("error", &self.error)
            .field("last_signed", &self.last_signed)
            .finish_non_exhaustive()
    }
}

impl TxBuilderPanel {
    /// Создаёт панель с сетью regtest по умолчанию (Stage 1).
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            network: Network::Regtest,
            kind: TxKind::Transfer,
            account: "0".to_string(),
            address: String::new(),
            amount: String::new(),
            nonce: "0".to_string(),
            code_hex: String::new(),
            contract_hex: String::new(),
            input_hex: String::new(),
            gas_limit: String::new(),
            import_hex: String::new(),
            next_nonce_hint: 0,
            used_nonces: BTreeSet::new(),
            status: None,
            error: None,
            last_signed: None,
            last_imported: None,
            unlocked: false,
            secret: Zeroizing::new([0u8; 32]),
            password: Zeroizing::new(String::new()),
        }
    }

    /// Синхронизирует сеть с экраном Wallet (chain_id в формы не редактируется).
    pub fn set_network(&mut self, network: Network) {
        self.network = network;
    }

    /// Задаёт путь к keystore.
    pub fn set_keystore_path(&mut self, path: PathBuf) {
        self.path = path;
    }

    /// Признак разблокированного ключа подписи.
    pub fn is_unlocked(&self) -> bool {
        self.unlocked
    }

    /// Записывает пароль в память до вызова `unlock`.
    pub fn set_password(&mut self, value: &str) {
        self.password.zeroize();
        *self.password = value.to_string();
    }

    /// Разблокирует keystore по паролю и деривирует секрет выбранного аккаунта.
    pub fn unlock(&mut self) -> Result<(), TxBuildError> {
        if self.password.is_empty() {
            return Err(WalletUiError::EmptyPassword.into());
        }
        let account_index = self
            .account
            .trim()
            .parse::<u32>()
            .map_err(|_| TxBuildError::InvalidAccount)?;
        let bytes = fs::read(&self.path).map_err(|err| WalletUiError::Io {
            path: self.path.display().to_string(),
            detail: err.to_string(),
        })?;
        let mnemonic =
            decrypt_agent_mnemonic(&bytes, self.password.as_str()).map_err(WalletUiError::from)?;
        let path = account_path(0, account_index);
        let secret = derive_secret(&mnemonic, &path, "").map_err(WalletUiError::from)?;
        self.secret.copy_from_slice(&secret.secret_bytes());
        self.unlocked = true;
        self.wipe_password();
        self.status = None;
        self.error = None;
        Ok(())
    }

    /// Затирает пароль из памяти.
    pub fn wipe_password(&mut self) {
        self.password.zeroize();
    }

    /// Затирает пароль и ключ подписи из памяти (при уходе с экрана).
    pub fn wipe_secrets(&mut self) {
        self.wipe_password();
        self.secret.zeroize();
        self.unlocked = false;
    }

    /// Предупреждение о replay по локальному счётчику nonce (инвариант #2).
    pub fn has_replay_warning(&self) -> bool {
        self.nonce
            .trim()
            .parse::<u64>()
            .is_ok_and(|nonce| nonce < self.next_nonce_hint || self.used_nonces.contains(&nonce))
    }

    /// Валидирует форму ДО подписи; возвращает типизированную нагрузку.
    pub fn validate_form(&self) -> Result<ValidatedForm, TxBuildError> {
        if !self.kind.available() {
            return Err(TxBuildError::BlobUnavailable);
        }
        let nonce = self
            .nonce
            .trim()
            .parse::<u64>()
            .map_err(|_| TxBuildError::InvalidNonce)?;
        if nonce < self.next_nonce_hint || self.used_nonces.contains(&nonce) {
            return Err(TxBuildError::NonceReplay { nonce });
        }

        let payload = match self.kind {
            TxKind::Transfer | TxKind::StakeDeposit | TxKind::StakeWithdraw => {
                let amount = self
                    .amount
                    .trim()
                    .parse::<u128>()
                    .map_err(|_| TxBuildError::InvalidAmount)?;
                if amount == 0 {
                    return Err(TxBuildError::ZeroAmount);
                }
                let (network, pubkey) = decode_address(self.address.trim())
                    .map_err(|_| TxBuildError::InvalidAddress)?;
                if network != self.network.address_network() {
                    return Err(TxBuildError::AddressNetwork {
                        expected: self.network.hrp(),
                        got: network.hrp(),
                    });
                }
                if pubkey.len() != PUBLIC_KEY_LEN {
                    return Err(TxBuildError::InvalidAddress);
                }
                if self.kind == TxKind::StakeDeposit && amount < MIN_STAKE_BASE_UNITS {
                    return Err(TxBuildError::StakeBelowMinimum {
                        amount,
                        min: MIN_STAKE_BASE_UNITS,
                    });
                }
                let to = account_key(&pubkey);
                match self.kind {
                    TxKind::Transfer => TxPayload::Transfer { to, amount },
                    TxKind::StakeDeposit => TxPayload::StakeDeposit {
                        validator: to,
                        amount,
                    },
                    TxKind::StakeWithdraw => TxPayload::StakeWithdraw {
                        validator: to,
                        amount,
                    },
                    _ => unreachable!("branch guarded by kind match"),
                }
            }
            TxKind::Create => {
                let code = decode_hex(&self.code_hex)?;
                if code.len() > MAX_CODE_LEN {
                    return Err(TxBuildError::CodeTooLarge {
                        len: code.len(),
                        max: MAX_CODE_LEN,
                    });
                }
                TxPayload::Create { code }
            }
            TxKind::Call => {
                let contract = decode_hex(&self.contract_hex)?;
                let contract: [u8; 32] = contract
                    .try_into()
                    .map_err(|_| TxBuildError::InvalidContract)?;
                let input = decode_hex(&self.input_hex)?;
                if input.len() > MAX_PAYLOAD_LEN {
                    return Err(TxBuildError::Canonical(SerializeError::LimitExceeded {
                        field: "payload.input",
                        len: input.len(),
                        max: MAX_PAYLOAD_LEN,
                    }));
                }
                let gas_limit = self
                    .gas_limit
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| TxBuildError::InvalidGas)?;
                if gas_limit == 0 {
                    return Err(TxBuildError::InvalidGas);
                }
                TxPayload::Call {
                    contract,
                    input,
                    gas_limit,
                }
            }
            TxKind::Blob => return Err(TxBuildError::BlobUnavailable),
        };
        Ok(ValidatedForm { payload, nonce })
    }

    /// Подписывает форму на канонических байтах и проверяет подпись в UI-потоке.
    pub fn sign(&mut self) -> Result<SignedTx, TxBuildError> {
        if !self.unlocked {
            return Err(TxBuildError::Locked);
        }
        let form = self.validate_form()?;
        let secret = SecretKey::from_slice(&*self.secret)
            .map_err(|err| WalletUiError::Wallet(err.into()))?;
        let sender_pubkey = public_key_bytes(&secret).to_vec();
        let tx = Transaction {
            format_version: FORMAT_VERSION,
            chain_id: self.network.chain_id(),
            tx_type: self.kind.tag(),
            sender_pubkey,
            nonce: form.nonce,
            payload: encode_tx_payload(&form.payload),
            signature: Vec::new(),
        };
        let signature =
            sign_canonical(&signed_bytes(&tx), &secret).map_err(WalletUiError::Wallet)?;
        let mut signed = tx;
        signed.signature = signature.to_vec();
        let payload = check_tx_shape(&signed)?;
        verify_canonical(
            &signed_bytes(&signed),
            &signed.signature,
            &signed.sender_pubkey,
        )
        .map_err(WalletUiError::Wallet)?;

        let canonical = encode_transaction(&signed);
        let canonical_hex = hex::encode(&canonical);
        let txid_hex = hex::encode(txid(&canonical));
        self.next_nonce_hint = form
            .nonce
            .checked_add(1)
            .ok_or(RulesError::ArithmeticOverflow {
                field: "client.nonce",
            })?;
        self.used_nonces.insert(form.nonce);
        self.import_hex = canonical_hex.clone();
        let result = SignedTx {
            tx: signed,
            payload,
            canonical,
            canonical_hex,
            txid_hex,
        };
        self.last_signed = Some(result.clone());
        self.status = Some(Key::TxSigned);
        self.error = None;
        Ok(result)
    }

    /// Экспортирует канонические байты последней подписанной tx.
    pub fn export_bytes(&self) -> Result<Vec<u8>, TxBuildError> {
        self.last_signed
            .as_ref()
            .map(|signed| signed.canonical.clone())
            .ok_or(TxBuildError::NothingSigned)
    }

    /// Экспортирует hex последней подписанной tx.
    pub fn export_hex(&self) -> Result<String, TxBuildError> {
        self.last_signed
            .as_ref()
            .map(|signed| signed.canonical_hex.clone())
            .ok_or(TxBuildError::NothingSigned)
    }

    /// Записывает канонические байты последней подписанной tx в файл.
    pub fn export_to_file(&self, path: &Path) -> Result<(), TxBuildError> {
        let bytes = self.export_bytes()?;
        fs::write(path, bytes).map_err(|err| TxBuildError::Io {
            path: path.display().to_string(),
            detail: err.to_string(),
        })
    }

    /// Импортирует hex канонических байтов, декодирует и сверяет поля.
    pub fn import_hex(&mut self, value: &str) -> Result<ImportedTx, TxBuildError> {
        let bytes = decode_hex(value)?;
        self.import_bytes(&bytes)
    }

    /// Импортирует канонические байты из файла.
    pub fn import_file(&mut self, path: &Path) -> Result<ImportedTx, TxBuildError> {
        let bytes = fs::read(path).map_err(|err| TxBuildError::Io {
            path: path.display().to_string(),
            detail: err.to_string(),
        })?;
        self.import_bytes(&bytes)
    }

    /// Декодирует канонические байты и сверяет их с последней подписанной tx.
    pub fn import_bytes(&mut self, bytes: &[u8]) -> Result<ImportedTx, TxBuildError> {
        let tx = decode_transaction(bytes)?;
        if tx.chain_id != self.network.chain_id() {
            return Err(TxBuildError::ChainMismatch);
        }
        let payload = check_tx_shape(&tx)?;
        let canonical = encode_transaction(&tx);
        if canonical != bytes {
            return Err(TxBuildError::Canonical(SerializeError::TrailingBytes {
                len: bytes.len().saturating_sub(canonical.len()),
            }));
        }
        let imported = ImportedTx {
            tx,
            payload,
            canonical_hex: hex::encode(&canonical),
            txid_hex: hex::encode(txid(&canonical)),
        };
        if let Some(signed) = &self.last_signed {
            if signed.tx != imported.tx || signed.payload != imported.payload {
                return Err(TxBuildError::ImportMismatch);
            }
        }
        self.last_imported = Some(imported.clone());
        self.status = Some(Key::TxVerified);
        self.error = None;
        Ok(imported)
    }

    /// Выполняет действие клавиатурной навигации.
    pub fn activate(&mut self, slot: FocusSlot, locale: Locale) {
        let result = match slot {
            FocusSlot::Type => {
                let start = TxKind::ALL
                    .iter()
                    .position(|kind| *kind == self.kind)
                    .unwrap_or(0);
                for offset in 1..=TxKind::ALL.len() {
                    let candidate = TxKind::ALL[(start + offset) % TxKind::ALL.len()];
                    if candidate.available() {
                        self.kind = candidate;
                        break;
                    }
                }
                Ok(())
            }
            FocusSlot::Unlock => self.unlock(),
            FocusSlot::Sign => self.sign().map(|_| ()),
            FocusSlot::Export => self.export_hex().map(|_| ()),
            FocusSlot::ExportFile => self
                .path
                .parent()
                .map(|parent| self.export_to_file(&parent.join("ufc-tx.bin")))
                .unwrap_or_else(|| {
                    Err(TxBuildError::Io {
                        path: self.path.display().to_string(),
                        detail: "no parent directory".to_string(),
                    })
                }),
            FocusSlot::Import => {
                let raw = self.import_hex.clone();
                self.import_hex(&raw).map(|_| ())
            }
            _ => Ok(()),
        };
        self.record_result(result, locale);
    }

    /// Записывает результат операции в статус/ошибку.
    pub fn record_result(&mut self, result: Result<(), TxBuildError>, _locale: Locale) {
        match result {
            Ok(()) => self.error = None,
            Err(error) => {
                self.error = Some(error);
                self.status = None;
            }
        }
    }

    /// Отрисовывает экран «New transaction»; `focus` — элемент под focus ring.
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        locale: Locale,
        colors: ColorTokens,
        focus: Option<FocusSlot>,
    ) {
        if !focus.is_some_and(FocusSlot::is_text_input) {
            ui.memory_mut(|mem| mem.request_focus(ui.scope_id()));
        }
        ui.heading(lookup(locale, Key::TxTitle));
        ui.label(lookup(locale, Key::TxChainId));
        ui.monospace(self.network.chain_id().to_string());

        ui.label(lookup(locale, Key::TxType));
        ui.horizontal(|ui| {
            for &kind in TxKind::ALL {
                let response = ui.button(lookup(locale, kind.label_key()));
                if focus == Some(FocusSlot::Type) {
                    paint_focus(ui, &response, colors);
                }
                if response.clicked() && kind.available() {
                    self.kind = kind;
                }
            }
        });

        ui.label(lookup(locale, Key::TxAccount));
        let account = ui.add(
            egui::TextEdit::singleline(&mut self.account)
                .password(false)
                .desired_width(120.0),
        );
        if focus == Some(FocusSlot::Account) {
            account.request_focus();
            paint_focus(ui, &account, colors);
        }
        ui.label(lookup(locale, Key::WalletPassword));
        let password = ui.add(
            egui::TextEdit::singleline(&mut *self.password)
                .password(true)
                .desired_width(220.0),
        );
        if focus == Some(FocusSlot::Unlock) {
            paint_focus(ui, &password, colors);
        }
        let unlock = ui.button(lookup(locale, Key::TxUnlock));
        if focus == Some(FocusSlot::Unlock) {
            paint_focus(ui, &unlock, colors);
        }
        if unlock.clicked() {
            let result = self.unlock();
            self.record_result(result, locale);
        }
        if self.is_unlocked() {
            ui.colored_label(
                crate::launcher::token_color(colors.success),
                lookup(locale, Key::WalletKeystoreOpened),
            );
        }

        if let Some(key) = self.kind.address_key() {
            ui.label(lookup(locale, key));
            let address =
                ui.add(egui::TextEdit::singleline(&mut self.address).desired_width(360.0));
            if focus == Some(FocusSlot::Address) {
                address.request_focus();
                paint_focus(ui, &address, colors);
            }
        }
        if matches!(
            self.kind,
            TxKind::Transfer | TxKind::StakeDeposit | TxKind::StakeWithdraw
        ) {
            ui.label(lookup(locale, Key::TxAmount));
            let amount = ui.add(egui::TextEdit::singleline(&mut self.amount).desired_width(220.0));
            if focus == Some(FocusSlot::Amount) {
                amount.request_focus();
                paint_focus(ui, &amount, colors);
            }
        }
        ui.label(lookup(locale, Key::TxNonce));
        let nonce = ui.add(egui::TextEdit::singleline(&mut self.nonce).desired_width(120.0));
        if focus == Some(FocusSlot::Nonce) {
            nonce.request_focus();
            paint_focus(ui, &nonce, colors);
        }
        ui.label(lookup(locale, Key::TxNonceNext));
        ui.monospace(self.next_nonce_hint.to_string());
        if self.has_replay_warning() {
            ui.colored_label(
                crate::launcher::token_color(colors.warn),
                lookup(locale, Key::TxReplayWarning),
            );
        }

        if self.kind == TxKind::Create {
            ui.label(lookup(locale, Key::TxCode));
            let code = ui.add(egui::TextEdit::singleline(&mut self.code_hex).desired_width(360.0));
            if focus == Some(FocusSlot::Code) {
                code.request_focus();
                paint_focus(ui, &code, colors);
            }
        }
        if self.kind == TxKind::Call {
            ui.label(lookup(locale, Key::TxContract));
            let contract =
                ui.add(egui::TextEdit::singleline(&mut self.contract_hex).desired_width(360.0));
            if focus == Some(FocusSlot::Contract) {
                contract.request_focus();
                paint_focus(ui, &contract, colors);
            }
            ui.label(lookup(locale, Key::TxInput));
            let input =
                ui.add(egui::TextEdit::singleline(&mut self.input_hex).desired_width(360.0));
            if focus == Some(FocusSlot::Input) {
                input.request_focus();
                paint_focus(ui, &input, colors);
            }
            ui.label(lookup(locale, Key::TxGasLimit));
            let gas = ui.add(egui::TextEdit::singleline(&mut self.gas_limit).desired_width(160.0));
            if focus == Some(FocusSlot::GasLimit) {
                gas.request_focus();
                paint_focus(ui, &gas, colors);
            }
        }

        ui.horizontal(|ui| {
            let sign = ui.button(lookup(locale, Key::TxSign));
            if focus == Some(FocusSlot::Sign) {
                paint_focus(ui, &sign, colors);
            }
            if sign.clicked() {
                let result = self.sign().map(|_| ());
                self.record_result(result, locale);
            }
            let export = ui.button(lookup(locale, Key::TxExport));
            if focus == Some(FocusSlot::Export) {
                paint_focus(ui, &export, colors);
            }
            if export.clicked() {
                let result = self.export_hex().map(|_| ());
                self.record_result(result, locale);
            }
        });

        if let Some(signed) = &self.last_signed {
            ui.label(lookup(locale, Key::TxTxid));
            ui.monospace(&signed.txid_hex);
            ui.monospace(&signed.canonical_hex);
        }
        ui.separator();
        ui.label(lookup(locale, Key::TxImport));
        let import = ui.add(egui::TextEdit::singleline(&mut self.import_hex).desired_width(420.0));
        if focus == Some(FocusSlot::Import) {
            import.request_focus();
            paint_focus(ui, &import, colors);
        }
        ui.horizontal(|ui| {
            let verify = ui.button(lookup(locale, Key::TxVerify));
            if verify.clicked() {
                let raw = self.import_hex.clone();
                let result = self.import_hex(&raw).map(|_| ());
                self.record_result(result, locale);
            }
            let export_file = ui.button(lookup(locale, Key::TxExportFile));
            if focus == Some(FocusSlot::ExportFile) {
                paint_focus(ui, &export_file, colors);
            }
            if export_file.clicked() {
                let result = self
                    .path
                    .parent()
                    .map(|parent| self.export_to_file(&parent.join("ufc-tx.bin")))
                    .unwrap_or_else(|| {
                        Err(TxBuildError::Io {
                            path: self.path.display().to_string(),
                            detail: "no parent directory".to_string(),
                        })
                    });
                self.record_result(result, locale);
            }
        });

        ui.separator();
        ui.label(lookup(locale, Key::TxBlobNote));
        state_view::draw_state(
            ui,
            locale,
            colors,
            StateKind::Unavailable,
            Some(Key::TxNonceStageNote),
            false,
        );
        ui.label(lookup(locale, Key::CommonStageNote));

        if let Some(status) = self.status {
            ui.colored_label(
                crate::launcher::token_color(colors.success),
                lookup(locale, status),
            );
        }
        if let Some(error) = &self.error {
            state_view::draw_state(
                ui,
                locale,
                colors,
                StateKind::Error { retry: false },
                Some(error.i18n_key()),
                false,
            );
        }
    }
}

/// TODO(ADR-0007 amendment): адрес контракта = `account_key(account_key(sender) || nonce_le)`,
/// как в `ufc-node/src/executor.rs` (P1-08).
pub fn contract_key(sender_pubkey: &[u8], nonce: u64) -> [u8; 32] {
    let mut material = Vec::with_capacity(40);
    material.extend_from_slice(&account_key(sender_pubkey));
    material.extend_from_slice(&nonce.to_le_bytes());
    account_key(&material)
}

fn decode_hex(value: &str) -> Result<Vec<u8>, TxBuildError> {
    let trimmed = value.trim().strip_prefix("0x").unwrap_or(value.trim());
    hex::decode(trimmed).map_err(|_| TxBuildError::InvalidHex)
}

fn paint_focus(ui: &Ui, response: &Response, colors: ColorTokens) {
    ui.painter().rect_stroke(
        response.rect,
        CornerRadius::same(u8::try_from(tokens::radius::SM).unwrap_or(u8::MAX)),
        Stroke::new(2.0, crate::launcher::token_color(colors.focus_ring)),
        egui::StrokeKind::Outside,
    );
}
