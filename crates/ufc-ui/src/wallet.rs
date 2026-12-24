//! Wallet-клиент egui-лаунчера на реальных примитивах `ufc-wallet` / `ufc-core`
//! (P1-11, UFC-178; ADR-0013, инварианты #15, #24, #29).
//!
//! Создание и открытие keystore, BIP-39/44 деривация, bech32-адреса для
//! mainnet/testnet/regtest. Баланс и история честно помечаются `unavailable`:
//! сети и API на Stage 1 нет. Операторские ключи из этого модуля недоступны
//! (инвариант #24); мнемоника, пароли и секреты не попадают в конфиг, логи и
//! state-файл UI (инвариант #15).

use std::env;
use std::fs;
use std::path::PathBuf;

use egui::{CornerRadius, Response, Stroke, Ui};
use ufc_core::consensus_rules::ChainId;
use ufc_wallet::{
    address::{encode_address, AddressNetwork},
    crypto::{public_key_bytes, PUBLIC_KEY_LEN},
    hd::{account_path, derive_secret, generate_mnemonic, Mnemonic},
    keystore::{decrypt_agent_mnemonic, encrypt_agent_mnemonic},
};
use zeroize::{Zeroize, Zeroizing};

use crate::error::WalletUiError;
use crate::i18n::{lookup, Key, Locale};
use crate::state_view::{self, StateKind};
use crate::tokens::{self, ColorTokens};

const UNAVAILABLE_KEY: Key = Key::CommonUnavailable;

/// Сеть клиента: `chain_id` из `ufc-core`, HRP из `ufc-wallet` (единый источник).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Network {
    /// `ufc1...`, `chain_id = 1`.
    Mainnet,
    /// `tufc1...`, `chain_id = 2`.
    Testnet,
    /// `rufc1...`, `chain_id = 3` (по умолчанию для Stage 1).
    #[default]
    Regtest,
}

impl Network {
    /// Все сети в порядке переключателя.
    pub const ALL: &[Network] = &[Network::Mainnet, Network::Testnet, Network::Regtest];

    /// `chain_id` из replay protection (`ufc-core/consensus_rules`).
    pub fn chain_id(self) -> u16 {
        match self {
            Network::Mainnet => ChainId::Mainnet.as_u16(),
            Network::Testnet => ChainId::Testnet.as_u16(),
            Network::Regtest => ChainId::Regtest.as_u16(),
        }
    }

    /// Сеть по `chain_id` из генезиса (`1/2/3`), для синхронизации с нодой.
    pub fn from_chain_id(chain_id: u16) -> Option<Self> {
        match chain_id {
            1 => Some(Network::Mainnet),
            2 => Some(Network::Testnet),
            3 => Some(Network::Regtest),
            _ => None,
        }
    }

    /// Сеть адресов (`ufc-wallet/address`).
    pub const fn address_network(self) -> AddressNetwork {
        match self {
            Network::Mainnet => AddressNetwork::Mainnet,
            Network::Testnet => AddressNetwork::Testnet,
            Network::Regtest => AddressNetwork::Regtest,
        }
    }

    /// Human-readable part адреса (`ufc`/`tufc`/`rufc`).
    pub fn hrp(self) -> &'static str {
        self.address_network().hrp()
    }

    /// Ключ i18n для кнопки переключения сети.
    pub const fn label_key(self) -> Key {
        match self {
            Network::Mainnet => Key::WalletNetworkMainnet,
            Network::Testnet => Key::WalletNetworkTestnet,
            Network::Regtest => Key::WalletNetworkRegtest,
        }
    }
}

/// Режим экрана Wallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalletMode {
    /// Keystore не создан и не открыт.
    Idle,
    /// Создание нового keystore: мнемоника показывается один раз.
    Create,
    /// Keystore открыт, показаны деривированные аккаунты.
    Accounts,
}

/// Деривированный аккаунт клиента (EOA / AgentKeystore-семантика).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedAccount {
    /// BIP-44 путь (`m/44'/1234'/0'/0/<idx>`).
    pub path: String,
    /// Сжатый открытый ключ secp256k1 (33 байта).
    pub pubkey: [u8; PUBLIC_KEY_LEN],
    /// bech32-адрес для выбранной сети.
    pub address: String,
}

/// Элемент, доступный с клавиатуры на экране Wallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusSlot {
    /// Создать / сохранить keystore.
    Create,
    /// Открыть / разблокировать keystore.
    Open,
    /// Выбрать mainnet.
    Mainnet,
    /// Выбрать testnet.
    Testnet,
    /// Выбрать regtest.
    Regtest,
    /// Поле пароля.
    Password,
    /// Поле подтверждения пароля (создание).
    ConfirmPassword,
    /// Подтверждение сохранения мнемоники (создание).
    ConfirmRecovery,
}

const BASE_FOCUS: &[FocusSlot] = &[
    FocusSlot::Create,
    FocusSlot::Open,
    FocusSlot::Mainnet,
    FocusSlot::Testnet,
    FocusSlot::Regtest,
    FocusSlot::Password,
];
const CREATE_FOCUS: &[FocusSlot] = &[
    FocusSlot::Create,
    FocusSlot::Open,
    FocusSlot::Mainnet,
    FocusSlot::Testnet,
    FocusSlot::Regtest,
    FocusSlot::Password,
    FocusSlot::ConfirmPassword,
    FocusSlot::ConfirmRecovery,
];

/// Число деривируемых аккаунтов при создании/открытии keystore.
pub const DEFAULT_ACCOUNT_COUNT: u32 = 3;

/// Несекретный путь к файлу keystore агентского кошелька.
pub fn default_keystore_path() -> PathBuf {
    if let Ok(path) = env::var("UFC_WALLET_KEYSTORE") {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    match env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
        Some(home) => PathBuf::from(home)
            .join(".config")
            .join("ufc")
            .join("agent-wallet.keystore"),
        None => PathBuf::from("ufc-agent-wallet.keystore"),
    }
}

/// Состояние wallet-экрана: секреты живут только в памяти и затираются при
/// завершении операции; на диск уходит только зашифрованный файл через
/// `ufc-wallet`.
pub struct WalletPanel {
    /// Путь к зашифрованному keystore (несекретный).
    pub path: PathBuf,
    /// Выбранная сеть.
    pub network: Network,
    /// Текущий режим экрана.
    pub mode: WalletMode,
    /// Мнемоника на экране создания (`Drop` в `bip32` затирает фразу).
    mnemonic: Option<Mnemonic>,
    /// Подтверждение сохранения мнемоники пользователем.
    pub saved_confirmed: bool,
    /// Пароль в памяти до вызова `ufc-wallet`.
    password: Zeroizing<String>,
    /// Подтверждение пароля при создании.
    confirm_password: Zeroizing<String>,
    /// Деривированные аккаунты с адресами для текущей сети.
    pub accounts: Vec<DerivedAccount>,
    /// Успешный статус (ключ i18n).
    pub status: Option<Key>,
    /// Типизированная ошибка (ключ i18n берётся через `WalletUiError::i18n_key`).
    pub error: Option<WalletUiError>,
    /// Сколько аккаунтов деривировать.
    pub account_count: u32,
}

impl std::fmt::Debug for WalletPanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WalletPanel")
            .field("path", &self.path)
            .field("network", &self.network)
            .field("mode", &self.mode)
            .field("accounts", &self.accounts.len())
            .field("status", &self.status)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

impl WalletPanel {
    /// Создаёт панель с сетью regtest по умолчанию (Stage 1).
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            network: Network::Regtest,
            mode: WalletMode::Idle,
            mnemonic: None,
            saved_confirmed: false,
            password: Zeroizing::new(String::new()),
            confirm_password: Zeroizing::new(String::new()),
            accounts: Vec::new(),
            status: None,
            error: None,
            account_count: DEFAULT_ACCOUNT_COUNT,
        }
    }

    /// Активные элементы клавиатурной навигации для текущего режима.
    pub fn focus_targets(&self) -> &'static [FocusSlot] {
        match self.mode {
            WalletMode::Create => CREATE_FOCUS,
            WalletMode::Idle | WalletMode::Accounts => BASE_FOCUS,
        }
    }

    /// Возвращает элемент фокуса по индексу в `focus_targets()`.
    pub fn focus_slot(&self, index: usize) -> Option<FocusSlot> {
        self.focus_targets().get(index).copied()
    }

    /// Мнемоника доступна только на экране создания (для one-time показа).
    pub fn mnemonic_phrase(&self) -> Option<&str> {
        self.mnemonic.as_ref().map(Mnemonic::phrase)
    }

    /// Устанавливает пароль в памяти (предыдущее значение затирается).
    pub fn set_password(&mut self, value: &str) {
        self.password.zeroize();
        *self.password = value.to_string();
    }

    /// Устанавливает подтверждение пароля в памяти.
    pub fn set_confirm_password(&mut self, value: &str) {
        self.confirm_password.zeroize();
        *self.confirm_password = value.to_string();
    }

    /// Признак того, что мнемоника и пароли заёрты из памяти.
    pub fn secrets_wiped(&self) -> bool {
        self.mnemonic.is_none() && self.password.is_empty() && self.confirm_password.is_empty()
    }

    /// Генерирует новую BIP-39 мнемонику и открывает экран подтверждения.
    pub fn begin_create(&mut self) -> Result<(), WalletUiError> {
        self.wipe_secrets();
        self.mnemonic = Some(generate_mnemonic());
        self.mode = WalletMode::Create;
        self.status = None;
        self.error = None;
        Ok(())
    }

    /// Сохраняет keystore, деривирует аккаунты и затирает секреты из памяти.
    pub fn save(&mut self) -> Result<(), WalletUiError> {
        let mnemonic = self
            .mnemonic
            .as_ref()
            .ok_or(WalletUiError::ConfirmationRequired)?;
        if self.password.is_empty() {
            return Err(WalletUiError::EmptyPassword);
        }
        if self.password.as_str() != self.confirm_password.as_str() {
            return Err(WalletUiError::PasswordMismatch);
        }
        if !self.saved_confirmed {
            return Err(WalletUiError::ConfirmationRequired);
        }

        let encrypted = encrypt_agent_mnemonic(mnemonic.phrase(), self.password.as_str())?;
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|err| WalletUiError::Io {
                path: self.path.display().to_string(),
                detail: err.to_string(),
            })?;
        }
        fs::write(&self.path, encrypted).map_err(|err| WalletUiError::Io {
            path: self.path.display().to_string(),
            detail: err.to_string(),
        })?;

        let accounts = derive_accounts(mnemonic, self.network, self.account_count)?;
        self.accounts = accounts;
        self.wipe_secrets();
        self.mode = WalletMode::Accounts;
        self.status = Some(Key::WalletKeystoreSaved);
        self.error = None;
        Ok(())
    }

    /// Открывает существующий keystore по паролю (roundtrip на реальном файле).
    pub fn open(&mut self) -> Result<(), WalletUiError> {
        if self.password.is_empty() {
            return Err(WalletUiError::EmptyPassword);
        }
        let bytes = fs::read(&self.path).map_err(|err| WalletUiError::Io {
            path: self.path.display().to_string(),
            detail: err.to_string(),
        })?;
        let mnemonic = decrypt_agent_mnemonic(&bytes, self.password.as_str())?;
        let accounts = derive_accounts(&mnemonic, self.network, self.account_count)?;
        self.accounts = accounts;
        self.wipe_secrets();
        self.mode = WalletMode::Accounts;
        self.status = Some(Key::WalletKeystoreOpened);
        self.error = None;
        Ok(())
    }

    /// Переключает сеть и перерисовывает адреса без перезапуска и перечтения файла.
    pub fn set_network(&mut self, network: Network) {
        self.network = network;
        for account in &mut self.accounts {
            if let Ok(address) = encode_address(network.address_network(), &account.pubkey) {
                account.address = address;
            }
        }
    }

    /// Активирует элемент клавиатурной навигации.
    pub fn activate(&mut self, slot: FocusSlot, locale: Locale) {
        let result = match slot {
            FocusSlot::Create => match self.mode {
                WalletMode::Create => self.save(),
                _ => self.begin_create(),
            },
            FocusSlot::Open => self.open(),
            FocusSlot::Mainnet => {
                self.set_network(Network::Mainnet);
                Ok(())
            }
            FocusSlot::Testnet => {
                self.set_network(Network::Testnet);
                Ok(())
            }
            FocusSlot::Regtest => {
                self.set_network(Network::Regtest);
                Ok(())
            }
            FocusSlot::ConfirmRecovery => {
                self.saved_confirmed = !self.saved_confirmed;
                Ok(())
            }
            FocusSlot::Password | FocusSlot::ConfirmPassword => Ok(()),
        };
        self.record_result(result, locale);
    }

    /// Записывает результат операции в статус/ошибку (без паник и логов секретов).
    pub fn record_result(&mut self, result: Result<(), WalletUiError>, _locale: Locale) {
        match result {
            Ok(()) => self.error = None,
            Err(error) => {
                self.error = Some(error);
                self.status = None;
            }
        }
    }

    /// Затирает мнемонику и пароли из памяти.
    pub fn wipe_secrets(&mut self) {
        self.mnemonic = None;
        self.password.zeroize();
        self.confirm_password.zeroize();
        self.saved_confirmed = false;
    }

    /// Отрисовывает экран Wallet; `focus` — элемент под видимым focus ring.
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        locale: Locale,
        colors: ColorTokens,
        focus: Option<FocusSlot>,
    ) {
        if !matches!(
            focus,
            Some(FocusSlot::Password | FocusSlot::ConfirmPassword)
        ) {
            ui.memory_mut(|mem| mem.request_focus(ui.scope_id()));
        }
        ui.heading(lookup(locale, Key::WalletTitle));
        ui.label(lookup(locale, Key::WalletKeystorePath));
        ui.monospace(self.path.display().to_string());

        ui.label(lookup(locale, Key::WalletNetwork));
        ui.horizontal(|ui| {
            for &network in Network::ALL {
                let slot = match network {
                    Network::Mainnet => FocusSlot::Mainnet,
                    Network::Testnet => FocusSlot::Testnet,
                    Network::Regtest => FocusSlot::Regtest,
                };
                let text = if self.network == network {
                    format!("[{}]", lookup(locale, network.label_key()))
                } else {
                    lookup(locale, network.label_key()).to_string()
                };
                let response = ui.button(text);
                if focus == Some(slot) {
                    paint_focus(ui, &response, colors);
                }
                if response.clicked() {
                    self.set_network(network);
                }
            }
        });

        match self.mode {
            WalletMode::Idle | WalletMode::Accounts => {
                ui.horizontal(|ui| {
                    let create = ui.button(lookup(locale, Key::WalletCreate));
                    if focus == Some(FocusSlot::Create) {
                        paint_focus(ui, &create, colors);
                    }
                    if create.clicked() {
                        let result = self.begin_create();
                        self.record_result(result, locale);
                    }
                    let open = ui.button(lookup(locale, Key::WalletOpen));
                    if focus == Some(FocusSlot::Open) {
                        paint_focus(ui, &open, colors);
                    }
                    if open.clicked() {
                        let result = self.open();
                        self.record_result(result, locale);
                    }
                });
                ui.label(lookup(locale, Key::WalletPassword));
                let password = ui.add(
                    egui::TextEdit::singleline(&mut *self.password)
                        .password(true)
                        .desired_width(220.0),
                );
                if focus == Some(FocusSlot::Password) {
                    password.request_focus();
                    paint_focus(ui, &password, colors);
                }
                if self.mode == WalletMode::Accounts {
                    ui.separator();
                    ui.label(lookup(locale, Key::WalletAccounts));
                    if self.accounts.is_empty() {
                        state_view::draw_state(
                            ui,
                            locale,
                            colors,
                            StateKind::Empty,
                            Some(Key::CommonEmpty),
                            false,
                        );
                    }
                    for account in &self.accounts {
                        ui.horizontal(|ui| {
                            ui.label(lookup(locale, Key::WalletHdPath));
                            ui.monospace(&account.path);
                            ui.label(lookup(locale, Key::WalletAddress));
                            ui.monospace(&account.address);
                        });
                    }
                }
            }
            WalletMode::Create => {
                ui.colored_label(
                    crate::launcher::token_color(colors.warn),
                    lookup(locale, Key::WalletRecoveryWarning),
                );
                ui.label(lookup(locale, Key::WalletRecoveryPhrase));
                ui.monospace(self.mnemonic_phrase().unwrap_or(""));
                ui.label(lookup(locale, Key::WalletPassword));
                let password = ui.add(
                    egui::TextEdit::singleline(&mut *self.password)
                        .password(true)
                        .desired_width(220.0),
                );
                if focus == Some(FocusSlot::Password) {
                    password.request_focus();
                    paint_focus(ui, &password, colors);
                }
                ui.label(lookup(locale, Key::WalletConfirmPassword));
                let confirm = ui.add(
                    egui::TextEdit::singleline(&mut *self.confirm_password)
                        .password(true)
                        .desired_width(220.0),
                );
                if focus == Some(FocusSlot::ConfirmPassword) {
                    confirm.request_focus();
                    paint_focus(ui, &confirm, colors);
                }
                let saved = ui.checkbox(
                    &mut self.saved_confirmed,
                    lookup(locale, Key::WalletRecoveryConfirm),
                );
                if focus == Some(FocusSlot::ConfirmRecovery) {
                    paint_focus(ui, &saved, colors);
                }
                let save = ui.button(lookup(locale, Key::WalletSaveKeystore));
                if focus == Some(FocusSlot::Create) {
                    paint_focus(ui, &save, colors);
                }
                if save.clicked() {
                    let result = self.save();
                    self.record_result(result, locale);
                }
            }
        }

        debug_assert_eq!(UNAVAILABLE_KEY, StateKind::Unavailable.message_key());
        ui.separator();
        ui.label(lookup(locale, Key::WalletBalance));
        state_view::draw_state(
            ui,
            locale,
            colors,
            StateKind::Unavailable,
            Some(Key::WalletStageNote),
            false,
        );
        ui.label(lookup(locale, Key::WalletHistory));
        state_view::draw_state(
            ui,
            locale,
            colors,
            StateKind::Unavailable,
            Some(Key::CommonStageNote),
            false,
        );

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

fn derive_accounts(
    mnemonic: &Mnemonic,
    network: Network,
    count: u32,
) -> Result<Vec<DerivedAccount>, WalletUiError> {
    let mut accounts = Vec::with_capacity(usize::try_from(count).unwrap_or(0));
    for index in 0..count {
        let path = account_path(0, index);
        let secret = derive_secret(mnemonic, &path, "")?;
        let pubkey = public_key_bytes(&secret);
        let address = encode_address(network.address_network(), &pubkey)?;
        accounts.push(DerivedAccount {
            path,
            pubkey,
            address,
        });
    }
    Ok(accounts)
}

fn paint_focus(ui: &Ui, response: &Response, colors: ColorTokens) {
    ui.painter().rect_stroke(
        response.rect,
        CornerRadius::same(u8::try_from(tokens::radius::SM).unwrap_or(u8::MAX)),
        Stroke::new(2.0, crate::launcher::token_color(colors.focus_ring)),
        egui::StrokeKind::Outside,
    );
}
