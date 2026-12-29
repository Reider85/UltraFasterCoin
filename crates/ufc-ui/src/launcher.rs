//! Скелет desktop-лаунчера UltraFasterCoin на egui (P0-13, ADR-0013).
//!
//! Навигация: Home, Wallet, Node Dashboard, Agent Activity, Settings. Все стили
//! берутся из [`crate::tokens`], все строки — из [`crate::i18n`]. Экраны, для
//! которых данных ещё нет, показывают явный `common.unavailable` и
//! `common.stage-note` (инвариант #29), а не фиктивные данные.
//!
//! Ограничения egui a11y зафиксированы в README: `accesskit` включён, но
//! fallback на Tauri+Web остаётся решением через ADR-0013 amendment.

use std::env;
use std::fs;
use std::path::PathBuf;

use egui::{
    Color32, Context, CornerRadius, Event, FontId, Key as EguiKey, Stroke, TextStyle,
    Theme as EguiTheme, Ui, Visuals,
};
use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::format;
use crate::i18n::{lookup, Key, Locale};
use crate::node_dashboard::{self, NodePanel};
use crate::state_view::{self, StateKind};
use crate::tokens;
use crate::tx_builder::{self, TxBuilderPanel};
use crate::wallet::{self, FocusSlot, WalletPanel};

/// Тема интерфейса; коды совпадают со значениями в `design/tokens.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Тёмная тема (основная, консоль валидатора).
    Dark,
    /// Светлая тема (вторичная).
    Light,
}

impl Theme {
    /// Все поддерживаемые темы.
    pub const ALL: &[Theme] = &[Theme::Dark, Theme::Light];

    /// Стабильный код темы для конфиг-файла.
    pub const fn code(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }

    /// Разбирает код темы; неизвестное значение остаётся нераспознанным.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "dark" => Some(Theme::Dark),
            "light" => Some(Theme::Light),
            _ => None,
        }
    }
}

/// Экран лаунчера.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Главный экран.
    Home,
    /// Кошелёк (реальный wallet-клиент на примитивах `ufc-wallet`).
    Wallet,
    /// Offline-конструктор транзакций (P1-12, UFC-179).
    NewTransaction,
    /// Панель узла (embedded single-validator regtest, P1-13/UFC-180).
    NodeDashboard,
    /// Активность агента (данных нет — honest stub).
    AgentActivity,
    /// Настройки локали и темы.
    Settings,
}

impl Screen {
    /// Все экраны в порядке навигации.
    pub const ALL: &[Screen] = &[
        Screen::Home,
        Screen::Wallet,
        Screen::NewTransaction,
        Screen::NodeDashboard,
        Screen::AgentActivity,
        Screen::Settings,
    ];

    /// Позиция экрана в навигации.
    pub fn index(self) -> usize {
        match self {
            Screen::Home => 0,
            Screen::Wallet => 1,
            Screen::NewTransaction => 2,
            Screen::NodeDashboard => 3,
            Screen::AgentActivity => 4,
            Screen::Settings => 5,
        }
    }

    /// Ключ i18n для пункта навигации.
    pub fn nav_key(self) -> Key {
        match self {
            Screen::Home => Key::NavHome,
            Screen::Wallet => Key::NavWallet,
            Screen::NewTransaction => Key::NavTxBuilder,
            Screen::NodeDashboard => Key::NavDashboard,
            Screen::AgentActivity => Key::NavAgent,
            Screen::Settings => Key::NavSettings,
        }
    }

    /// Ключ i18n для заголовка экрана.
    pub fn title_key(self) -> Key {
        match self {
            Screen::Home => Key::AppTitle,
            Screen::Wallet => Key::WalletTitle,
            Screen::NewTransaction => Key::TxTitle,
            Screen::NodeDashboard => Key::DashboardTitle,
            Screen::AgentActivity => Key::AgentTitle,
            Screen::Settings => Key::SettingsTitle,
        }
    }

    /// Все ключи i18n, используемые экраном (для тестов покрытия).
    pub fn content_keys(self) -> &'static [Key] {
        match self {
            Screen::Home => &[Key::CommonUnavailable, Key::CommonStageNote],
            Screen::Wallet => &[
                Key::WalletTitle,
                Key::WalletAddress,
                Key::WalletBalance,
                Key::WalletSend,
                Key::WalletReceive,
                Key::WalletHistory,
                Key::WalletCreate,
                Key::WalletOpen,
                Key::WalletRecoveryPhrase,
                Key::WalletRecoveryWarning,
                Key::WalletRecoveryConfirm,
                Key::WalletPassword,
                Key::WalletConfirmPassword,
                Key::WalletSaveKeystore,
                Key::WalletUnlock,
                Key::WalletAccounts,
                Key::WalletHdPath,
                Key::WalletNetwork,
                Key::WalletNetworkMainnet,
                Key::WalletNetworkTestnet,
                Key::WalletNetworkRegtest,
                Key::WalletKeystorePath,
                Key::WalletKeystoreSaved,
                Key::WalletKeystoreOpened,
                Key::WalletStageNote,
                Key::WalletErrorInvalidPassword,
                Key::WalletErrorPasswordMismatch,
                Key::WalletErrorConfirmRequired,
                Key::WalletErrorEmptyPassword,
                Key::WalletErrorInvalidMnemonic,
                Key::WalletErrorIo,
                Key::WalletErrorUnsupported,
                Key::CommonUnavailable,
                Key::CommonStageNote,
            ],
            Screen::NewTransaction => &[
                Key::TxTitle,
                Key::TxChainId,
                Key::TxType,
                Key::TxTypeTransfer,
                Key::TxTypeStakeDeposit,
                Key::TxTypeStakeWithdraw,
                Key::TxTypeCreate,
                Key::TxTypeCall,
                Key::TxTypeBlob,
                Key::TxAccount,
                Key::TxRecipient,
                Key::TxValidator,
                Key::TxContract,
                Key::TxAmount,
                Key::TxNonce,
                Key::TxNonceNext,
                Key::TxCode,
                Key::TxInput,
                Key::TxGasLimit,
                Key::TxUnlock,
                Key::TxSign,
                Key::TxExport,
                Key::TxExportFile,
                Key::TxImport,
                Key::TxVerify,
                Key::TxTxid,
                Key::TxSigned,
                Key::TxVerified,
                Key::TxReplayWarning,
                Key::TxBlobNote,
                Key::TxNonceStageNote,
                Key::TxErrorLocked,
                Key::TxErrorNothingSigned,
                Key::TxErrorInvalidHex,
                Key::TxErrorInvalidAccount,
                Key::TxErrorInvalidContract,
                Key::TxErrorInvalidAddress,
                Key::TxErrorAddressNetwork,
                Key::TxErrorInvalidAmount,
                Key::TxErrorInvalidNonce,
                Key::TxErrorNonceReplay,
                Key::TxErrorZeroAmount,
                Key::TxErrorCodeTooLarge,
                Key::TxErrorStakeBelowMin,
                Key::TxErrorInvalidGas,
                Key::TxErrorBlobUnavailable,
                Key::TxErrorCanonical,
                Key::TxErrorChainId,
                Key::TxErrorShape,
                Key::TxErrorImportMismatch,
                Key::TxErrorIo,
                Key::WalletPassword,
                Key::WalletKeystoreOpened,
                Key::CommonUnavailable,
                Key::CommonStageNote,
            ],
            Screen::NodeDashboard => &[
                Key::DashboardTitle,
                Key::DashboardStatus,
                Key::DashboardStatusRunning,
                Key::DashboardStatusStopped,
                Key::DashboardStart,
                Key::DashboardStop,
                Key::DashboardChainId,
                Key::DashboardGenesisHash,
                Key::DashboardBlocks,
                Key::DashboardTxs,
                Key::DashboardStateRoot,
                Key::DashboardDevAllocation,
                Key::DashboardDevAllocationNote,
                Key::DashboardSubmit,
                Key::DashboardTxidLookup,
                Key::DashboardReceipt,
                Key::DashboardReceiptStatus,
                Key::DashboardReceiptGas,
                Key::DashboardReceiptLogs,
                Key::DashboardReceiptNotFound,
                Key::DashboardBalance,
                Key::DashboardHistory,
                Key::DashboardAddress,
                Key::DashboardStateLossWarning,
                Key::DashboardStageNote,
                Key::DashboardSubmitted,
                Key::DashboardErrorNotRunning,
                Key::DashboardErrorNothingSigned,
                Key::DashboardErrorChainMismatch,
                Key::DashboardErrorAddressNetwork,
                Key::DashboardErrorInvalidTxid,
                Key::DashboardErrorInvalidAddress,
                Key::DashboardErrorNode,
                Key::DashboardRounds,
                Key::DashboardCertificates,
                Key::DashboardCommittee,
                Key::CommonUnavailable,
                Key::CommonStageNote,
            ],
            Screen::AgentActivity => &[
                Key::AgentActivity,
                Key::CommonUnavailable,
                Key::CommonStageNote,
            ],
            Screen::Settings => &[
                Key::SettingsLanguage,
                Key::SettingsTheme,
                Key::SettingsThemeLight,
                Key::SettingsThemeDark,
            ],
        }
    }
}

/// Несекретные настройки лаунчера (язык и тема).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Код локали (`en`/`ru`/`zh`).
    pub locale: String,
    /// Код темы (`dark`/`light`).
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: "en".to_string(),
            theme: Theme::Dark.code().to_string(),
        }
    }
}

impl Settings {
    /// Путь конфиг-файла: `UFC_LAUNCHER_CONFIG`, иначе `~/.config/ufc/launcher.toml`,
    /// иначе `./ufc-launcher.toml` (если домашний каталог недоступен).
    pub fn config_path() -> PathBuf {
        if let Ok(path) = env::var("UFC_LAUNCHER_CONFIG") {
            if !path.trim().is_empty() {
                return PathBuf::from(path);
            }
        }
        match env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
            Some(home) => PathBuf::from(home)
                .join(".config")
                .join("ufc")
                .join("launcher.toml"),
            None => PathBuf::from("ufc-launcher.toml"),
        }
    }

    /// Загружает настройки; отсутствующий файл даёт значения по умолчанию, битый — typed error.
    pub fn load() -> Result<Self, Error> {
        let path = Self::config_path();
        let raw = match fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default())
            }
            Err(error) => {
                return Err(Error::Config {
                    path: path.display().to_string(),
                    detail: error.to_string(),
                })
            }
        };
        toml::from_str(&raw).map_err(|error| Error::Config {
            path: path.display().to_string(),
            detail: error.to_string(),
        })
    }

    /// Загружает настройки или возвращает значения по умолчанию с флагом ошибки.
    pub fn load_or_default() -> (Self, bool) {
        match Self::load() {
            Ok(settings) => (settings, false),
            Err(_) => (Self::default(), true),
        }
    }

    /// Действующая локаль (неизвестный код → `en`).
    pub fn locale(&self) -> Locale {
        Locale::ALL
            .iter()
            .copied()
            .find(|locale| locale.code() == self.locale)
            .unwrap_or_default()
    }

    /// Действующая тема (неизвестный код → тёмная).
    pub fn theme(&self) -> Theme {
        Theme::from_code(&self.theme).unwrap_or(Theme::Dark)
    }

    /// Сохраняет настройки в конфиг-файл (только несекретные поля).
    pub fn save(&self) -> Result<(), Error> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| Error::Config {
                path: path.display().to_string(),
                detail: error.to_string(),
            })?;
        }
        let raw = toml::to_string_pretty(self).map_err(|error| Error::Config {
            path: path.display().to_string(),
            detail: error.to_string(),
        })?;
        fs::write(&path, raw).map_err(|error| Error::Config {
            path: path.display().to_string(),
            detail: error.to_string(),
        })
    }
}

/// Состояние лаунчера: текущий экран, фокус навигации, локаль и тема.
#[derive(Debug)]
pub struct LauncherApp {
    /// Текущие настройки (из конфиг-файла).
    pub settings: Settings,
    /// Текущий экран.
    pub screen: Screen,
    /// Индекс элемента под фокусом: сначала навигация, затем контролы экрана Wallet.
    pub focus: usize,
    /// Ошибка чтения/записи конфига — показывается через `common.error`.
    pub config_error: bool,
    /// Клиентский кошелёк (реальные примитивы `ufc-wallet`).
    pub wallet: WalletPanel,
    /// Offline-конструктор транзакций (P1-12, UFC-179).
    pub tx_builder: TxBuilderPanel,
    /// Embedded single-validator regtest (P1-13, UFC-180).
    pub node: NodePanel,
}

impl LauncherApp {
    /// Создаёт приложение с заданными настройками.
    pub fn new(settings: Settings) -> Self {
        let screen = Screen::Home;
        let focus = screen.index();
        Self {
            settings,
            screen,
            focus,
            config_error: false,
            wallet: WalletPanel::new(wallet::default_keystore_path()),
            tx_builder: TxBuilderPanel::new(wallet::default_keystore_path()),
            node: NodePanel::new(),
        }
    }

    /// Действующая локаль интерфейса.
    pub fn locale(&self) -> Locale {
        self.settings.locale()
    }

    /// Действующая тема интерфейса.
    pub fn theme(&self) -> Theme {
        self.settings.theme()
    }

    /// Переключает экран и синхронизирует фокус навигации.
    /// При уходе с экрана Wallet мнемоника и пароли затираются из памяти;
    /// при уходе с экрана транзакций затирается ключ подписи.
    pub fn set_screen(&mut self, screen: Screen) {
        if screen != Screen::NewTransaction {
            self.tx_builder.wipe_secrets();
        }
        if screen != Screen::Wallet {
            self.wallet.wipe_secrets();
        }
        self.screen = screen;
        self.focus = screen.index();
    }

    fn set_locale(&mut self, locale: Locale) {
        self.settings.locale = locale.code().to_string();
        self.persist();
    }

    fn set_theme(&mut self, theme: Theme) {
        self.settings.theme = theme.code().to_string();
        self.persist();
    }

    fn persist(&mut self) {
        self.config_error = self.settings.save().is_err();
    }

    /// Применяет токены темы к `egui::Visuals`.
    pub fn apply_visuals(&self, ctx: &Context) {
        let colors = match self.theme() {
            Theme::Dark => tokens::DARK,
            Theme::Light => tokens::LIGHT,
        };
        let mut visuals = match self.theme() {
            Theme::Dark => Visuals::dark(),
            Theme::Light => Visuals::light(),
        };
        visuals.override_text_color = Some(token_color(colors.text_primary));
        visuals.weak_text_color = Some(token_color(colors.text_secondary));
        visuals.hyperlink_color = token_color(colors.accent);
        visuals.warn_fg_color = token_color(colors.warn);
        visuals.error_fg_color = token_color(colors.error);
        visuals.panel_fill = token_color(colors.bg);
        visuals.window_fill = token_color(colors.surface);
        visuals.faint_bg_color = token_color(colors.surface);
        visuals.extreme_bg_color = token_color(colors.bg);
        visuals.selection.bg_fill = token_color(colors.primary);

        let radius = CornerRadius::same(u8::try_from(tokens::radius::MD).unwrap_or(u8::MAX));
        let border = Stroke::new(1.0, token_color(colors.border));
        let focus = Stroke::new(2.0, token_color(colors.focus_ring));
        for widget in [
            &mut visuals.widgets.noninteractive,
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.bg_fill = token_color(colors.surface);
            widget.weak_bg_fill = token_color(colors.surface);
            widget.fg_stroke.color = token_color(colors.text_primary);
            widget.bg_stroke = border;
            widget.corner_radius = radius;
            widget.expansion = 1.0;
        }
        visuals.widgets.hovered.bg_stroke = focus;
        visuals.widgets.active.bg_stroke = focus;

        let egui_theme = match self.theme() {
            Theme::Dark => EguiTheme::Dark,
            Theme::Light => EguiTheme::Light,
        };
        let mut style = (*ctx.style_of(egui_theme)).clone();
        style.text_styles.insert(
            TextStyle::Small,
            FontId::proportional(tokens::typography::sizes::SM as f32),
        );
        style.text_styles.insert(
            TextStyle::Body,
            FontId::proportional(tokens::typography::sizes::MD as f32),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::proportional(tokens::typography::sizes::MD as f32),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::proportional(tokens::typography::sizes::LG as f32),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::monospace(tokens::typography::sizes::SM as f32),
        );
        ctx.set_style_of(egui_theme, style);
        ctx.set_visuals_of(egui_theme, visuals);
        ctx.set_theme(egui_theme);
    }

    /// Отрисовывает интерфейс; используется и окном, и headless-рендером.
    pub fn draw(&mut self, ui: &mut Ui) {
        let nav_len = Screen::ALL.len();
        let screen_index = self.focus.saturating_sub(nav_len);
        let text_focused = match self.screen {
            Screen::Wallet => self.wallet.focus_slot(screen_index).is_some_and(|slot| {
                matches!(slot, FocusSlot::Password | FocusSlot::ConfirmPassword)
            }),
            Screen::NewTransaction => tx_builder::FOCUS_TARGETS
                .get(screen_index)
                .copied()
                .is_some_and(tx_builder::FocusSlot::is_text_input),
            Screen::NodeDashboard => {
                node_dashboard::FOCUS_TARGETS.get(screen_index).copied()
                    == Some(node_dashboard::FocusSlot::Lookup)
            }
            _ => false,
        };
        let (tab, enter, escape) = Self::keyboard_input(ui, !text_focused);
        if escape {
            self.set_screen(Screen::Home);
        }
        if tab != 0 {
            self.focus = self.next_focus(tab);
        }
        if enter {
            if self.focus < nav_len {
                self.set_screen(Screen::ALL[self.focus]);
            } else {
                let locale = self.locale();
                match self.screen {
                    Screen::Wallet => {
                        if let Some(slot) = self.wallet.focus_slot(self.focus - nav_len) {
                            self.wallet.activate(slot, locale);
                        }
                    }
                    Screen::NewTransaction => {
                        if let Some(slot) = tx_builder::FOCUS_TARGETS.get(self.focus - nav_len) {
                            self.tx_builder.activate(*slot, locale);
                        }
                    }
                    Screen::NodeDashboard => {
                        if let Some(slot) = node_dashboard::FOCUS_TARGETS.get(self.focus - nav_len)
                        {
                            self.node.activate(*slot, &self.wallet, &self.tx_builder);
                            self.sync_node_network();
                        }
                    }
                    Screen::Settings => match self.focus - nav_len {
                        0 => {
                            let next = match self.locale() {
                                Locale::En => Locale::Ru,
                                Locale::Ru => Locale::Zh,
                                Locale::Zh => Locale::En,
                            };
                            self.set_locale(next);
                        }
                        1 => {
                            let next = match self.theme() {
                                Theme::Dark => Theme::Light,
                                Theme::Light => Theme::Dark,
                            };
                            self.set_theme(next);
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
        self.sync_panels();

        let locale = self.locale();
        let colors = match self.theme() {
            Theme::Dark => tokens::DARK,
            Theme::Light => tokens::LIGHT,
        };
        ui.painter()
            .rect_filled(ui.max_rect(), CornerRadius::ZERO, token_color(colors.bg));
        ui.vertical(|ui| {
            ui.heading(lookup(locale, Key::AppTitle));
            ui.label(lookup(locale, Key::AppStage0));
            ui.separator();
            ui.horizontal(|ui| {
                for (index, screen) in Screen::ALL.iter().copied().enumerate() {
                    let response = ui.button(lookup(locale, screen.nav_key()));
                    if index == self.focus {
                        paint_focus(colors, ui, &response);
                    }
                    if response.clicked() {
                        self.set_screen(screen);
                    }
                }
            });
            ui.separator();
            self.render_screen(ui, colors);
        });
    }

    /// Перемещает фокус между пунктами навигации и контролами активного экрана.
    fn next_focus(&self, tab: i32) -> usize {
        let nav_len = i32::try_from(Screen::ALL.len()).unwrap_or(0);
        let active_len = match self.screen {
            Screen::Wallet => i32::try_from(self.wallet.focus_targets().len()).unwrap_or(0),
            Screen::NewTransaction => i32::try_from(tx_builder::FOCUS_TARGETS.len()).unwrap_or(0),
            Screen::NodeDashboard => {
                i32::try_from(node_dashboard::FOCUS_TARGETS.len()).unwrap_or(0)
            }
            Screen::Settings => 2,
            _ => 0,
        };
        let total = nav_len + active_len;
        let current = i32::try_from(self.focus).unwrap_or(0);
        let next = if active_len == 0 {
            current + tab
        } else if tab > 0 {
            match current {
                x if x == nav_len - 1 => nav_len,
                x if x == total - 1 => 0,
                x => x + 1,
            }
        } else {
            match current {
                x if x == 0 || x == nav_len => nav_len - 1,
                x => x - 1,
            }
        };
        next.rem_euclid(total.max(1)) as usize
    }

    /// Обрабатывает Tab/Shift+Tab/Enter/Esc. Возвращает сдвиг фокуса, флаг
    /// активации и флаг отмены (возврат на Home с затиранием секретов).
    /// `consume_activation = false` оставляет Enter/Space полям ввода текста.
    fn keyboard_input(ui: &mut Ui, consume_activation: bool) -> (i32, bool, bool) {
        let mut tab = 0;
        let mut enter = false;
        let mut escape = false;
        ui.input_mut(|input| {
            input.events.retain(|event| {
                if let Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } = event
                {
                    match key {
                        EguiKey::Tab => {
                            tab = if modifiers.shift { -1 } else { 1 };
                            return false;
                        }
                        EguiKey::Enter | EguiKey::Space if consume_activation => {
                            enter = true;
                            return false;
                        }
                        EguiKey::Escape => {
                            escape = true;
                            return false;
                        }
                        _ => {}
                    }
                }
                true
            });
        });
        (tab, enter, escape)
    }

    fn sync_panels(&mut self) {
        self.tx_builder.set_network(self.wallet.network);
        self.tx_builder.set_keystore_path(self.wallet.path.clone());
        if self.node.is_running() && !self.wallet.accounts.is_empty() {
            self.node.sync_dev_funding(&self.wallet.accounts, 0);
        }
    }

    fn sync_node_network(&mut self) {
        if let Some(network) = self.node.network() {
            self.wallet.set_network(network);
            self.tx_builder.set_network(network);
        }
    }

    fn render_screen(&mut self, ui: &mut Ui, colors: tokens::ColorTokens) {
        self.sync_panels();
        let locale = self.locale();
        match self.screen {
            Screen::Settings => self.render_settings(ui),
            Screen::Wallet => {
                let focused = if self.focus >= Screen::ALL.len() {
                    self.wallet.focus_slot(self.focus - Screen::ALL.len())
                } else {
                    None
                };
                self.wallet.draw(ui, locale, colors, focused);
                if self.node.is_running() {
                    if let Some(account) = self.wallet.accounts.first() {
                        if let Ok(Some(balance)) = self.node.balance(&account.address) {
                            ui.label(lookup(locale, Key::DashboardBalance));
                            ui.monospace(format::format_integer(balance, locale));
                        }
                        match self.node.history(&account.address) {
                            Ok(entries) => {
                                ui.label(lookup(locale, Key::WalletHistory));
                                for (tx_hash, receipt) in entries {
                                    ui.horizontal(|ui| {
                                        ui.monospace(hex::encode(tx_hash));
                                        ui.monospace(receipt.status.to_string());
                                        ui.monospace(format::format_integer(
                                            u128::from(receipt.gas_used),
                                            locale,
                                        ));
                                    });
                                }
                            }
                            Err(error) => self.node.record_error(error),
                        }
                    }
                }
            }
            Screen::NewTransaction => {
                let focused = if self.focus >= Screen::ALL.len() {
                    tx_builder::FOCUS_TARGETS
                        .get(self.focus - Screen::ALL.len())
                        .copied()
                } else {
                    None
                };
                self.tx_builder.draw(ui, locale, colors, focused);
            }
            Screen::NodeDashboard => {
                let focused = if self.focus >= Screen::ALL.len() {
                    node_dashboard::FOCUS_TARGETS
                        .get(self.focus - Screen::ALL.len())
                        .copied()
                } else {
                    None
                };
                self.node
                    .draw(ui, locale, colors, focused, &self.wallet, &self.tx_builder);
            }
            screen => self.render_unavailable(ui, screen),
        }
        if self.config_error
            && state_view::draw_state(
                ui,
                self.locale(),
                colors,
                StateKind::Error { retry: true },
                None,
                false,
            )
        {
            self.persist();
        }
    }

    fn render_unavailable(&self, ui: &mut Ui, screen: Screen) {
        let locale = self.locale();
        let colors = match self.theme() {
            Theme::Dark => tokens::DARK,
            Theme::Light => tokens::LIGHT,
        };
        ui.heading(lookup(locale, screen.title_key()));
        let mut shown = std::collections::HashSet::new();
        for key in screen.content_keys() {
            if *key == Key::CommonUnavailable || *key == Key::CommonStageNote {
                continue;
            }
            if shown.insert(*key) {
                ui.label(lookup(locale, *key));
            }
        }
        state_view::draw_state(
            ui,
            locale,
            colors,
            StateKind::Unavailable,
            Some(Key::CommonStageNote),
            false,
        );
    }

    fn render_settings(&mut self, ui: &mut Ui) {
        let locale = self.locale();
        let colors = match self.theme() {
            Theme::Dark => tokens::DARK,
            Theme::Light => tokens::LIGHT,
        };
        let focused = self.focus.saturating_sub(Screen::ALL.len());
        ui.heading(lookup(locale, Key::SettingsTitle));
        ui.label(lookup(locale, Key::SettingsLanguage));
        ui.horizontal(|ui| {
            for available in Locale::ALL {
                let response = ui.button(available.code());
                if focused == 0 && *available == locale {
                    paint_focus(colors, ui, &response);
                }
                if response.clicked() {
                    self.set_locale(*available);
                }
            }
        });
        ui.label(lookup(locale, Key::SettingsTheme));
        ui.horizontal(|ui| {
            for theme in Theme::ALL {
                let key = match theme {
                    Theme::Dark => Key::SettingsThemeDark,
                    Theme::Light => Key::SettingsThemeLight,
                };
                let response = ui.button(lookup(locale, key));
                if focused == 1 && *theme == self.theme() {
                    paint_focus(colors, ui, &response);
                }
                if response.clicked() {
                    self.set_theme(*theme);
                }
            }
        });
    }
}

/// Рисует видимый focus ring из токенов темы на активном интерактиве.
pub(crate) fn paint_focus(colors: tokens::ColorTokens, ui: &Ui, response: &egui::Response) {
    ui.painter().rect_stroke(
        response.rect,
        CornerRadius::same(u8::try_from(tokens::radius::SM).unwrap_or(u8::MAX)),
        Stroke::new(2.0, token_color(colors.focus_ring)),
        egui::StrokeKind::Outside,
    );
}

impl eframe::App for LauncherApp {
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.apply_visuals(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

/// Преобразует hex-токен в `Color32`. Ошибка токена видна как debug-цвет.
pub(crate) fn token_color(hex: &'static str) -> Color32 {
    Color32::from_hex(hex).unwrap_or(Color32::DEBUG_COLOR)
}
