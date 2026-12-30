//! Embedded regtest-режим клиента (P1-13, UFC-180; ARCHITECT §9.1, ADR-0013).
//!
//! `ufc-node` подключается как библиотека: single-validator регтест работает
//! in-process, сверяя `EXPECTED_REGTEST_GENESIS_HASH` при старте. Дашборд показывает
//! реальные статус, receipt'ы, балансы и историю из state ноды; DAG-раунды,
//! сертификаты и комитет честно помечены `unavailable` (Stage 2/3, инв. #29).
//! События приходят из типизированного EventBus / tracing, без парсинга stdout.

use egui::{CornerRadius, Response, Stroke, Ui};
use thiserror::Error;
use ufc_core::serialize::{Receipt, RECEIPT_STATUS_FAILURE, RECEIPT_STATUS_SUCCESS};
use ufc_core::state::Hash;
use ufc_node::regtest::{NodeEvent, NodeStatus, RegtestNode, RegtestNodeError, DEV_FUND_AMOUNT};

use crate::format;
use crate::i18n::{lookup, Key, Locale};
use crate::state_view::{self, StateKind};
use crate::tokens::{self, ColorTokens};
use crate::tx_builder::SignedTx;
use crate::wallet::{DerivedAccount, Network, WalletPanel};

const UNAVAILABLE_KEY: Key = Key::CommonUnavailable;

/// Элемент клавиатурной навигации Node Dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusSlot {
    /// Запуск / остановка локальной ноды.
    StartStop,
    /// Подача подписанной транзакции.
    Submit,
    /// Поиск receipt по txid.
    Lookup,
}

/// Порядок обхода элементов с клавиатуры.
pub const FOCUS_TARGETS: &[FocusSlot] =
    &[FocusSlot::StartStop, FocusSlot::Submit, FocusSlot::Lookup];

/// Типизированные ошибки embedded-режима (без паник и фиктивных данных).
#[derive(Debug, Error)]
pub enum NodeUiError {
    /// Ошибка библиотеки `ufc-node`.
    #[error("regtest node: {0}")]
    Node(#[from] RegtestNodeError),
    /// Нода не запущена.
    #[error("node not running")]
    NotRunning,
    /// Нет подписанной транзакции для подачи.
    #[error("no signed transaction")]
    NothingSigned,
    /// Неверный формат hex txid.
    #[error("invalid txid hex")]
    InvalidTxid,
}

impl NodeUiError {
    /// Ключ i18n для отображения ошибки в UI.
    pub const fn i18n_key(&self) -> Key {
        match self {
            Self::Node(RegtestNodeError::ChainMismatch { .. }) => Key::DashboardErrorChainMismatch,
            Self::Node(RegtestNodeError::AddressNetworkMismatch { .. }) => {
                Key::DashboardErrorAddressNetwork
            }
            Self::Node(RegtestNodeError::InvalidTxid) | Self::InvalidTxid => {
                Key::DashboardErrorInvalidTxid
            }
            Self::Node(RegtestNodeError::Address(_)) => Key::DashboardErrorInvalidAddress,
            Self::Node(RegtestNodeError::NotRunning) | Self::NotRunning => {
                Key::DashboardErrorNotRunning
            }
            Self::Node(_) => Key::DashboardErrorNode,
            Self::NothingSigned => Key::DashboardErrorNothingSigned,
        }
    }
}

/// Панель локальной регтест-ноды.
pub struct NodePanel {
    node: Option<RegtestNode>,
    status: Option<NodeStatus>,
    events: Vec<NodeEvent>,
    /// Поле ввода hex txid для lookup receipt'а.
    pub txid_query: String,
    /// Поле ввода adреса для баланса/истории (bech32).
    pub address_query: String,
    /// Последний применённый receipt (txid, receipt).
    pub last_receipt: Option<(Hash, Receipt)>,
    /// Результат поиска receipt по txid.
    pub lookup_result: Option<Option<Receipt>>,
    /// Типизированная ошибка операции.
    pub error: Option<NodeUiError>,
    /// Успешный статус (ключ i18n).
    pub status_message: Option<Key>,
}

impl std::fmt::Debug for NodePanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NodePanel")
            .field("status", &self.status)
            .field("events", &self.events.len())
            .field("last_receipt", &self.last_receipt)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

impl Default for NodePanel {
    fn default() -> Self {
        Self::new()
    }
}

impl NodePanel {
    /// Создаёт панель с остановленной нодой.
    pub fn new() -> Self {
        Self {
            node: None,
            status: None,
            events: Vec::new(),
            txid_query: String::new(),
            address_query: String::new(),
            last_receipt: None,
            lookup_result: None,
            error: None,
            status_message: None,
        }
    }

    /// Запуск из `UFC_REGTEST_GENESIS_PATH` / `config/genesis.regtest.json`
    /// со сверкой `EXPECTED_REGTEST_GENESIS_HASH`. Возвращает сеть, на которую
    /// нужно переключить кошелёк и tx-builder для совпадения `chain_id` и HRP.
    pub fn start(&mut self) -> Result<Network, NodeUiError> {
        let node = RegtestNode::start()?;
        self.attach(node)
    }

    /// Запуск из строки JSON (для интеграционных тестов).
    pub fn start_from_json(&mut self, json: &str) -> Result<Network, NodeUiError> {
        let node = RegtestNode::start_from_json(json)?;
        self.attach(node)
    }

    fn attach(&mut self, mut node: RegtestNode) -> Result<Network, NodeUiError> {
        let chain_id = node.chain_id();
        let network = Network::from_chain_id(chain_id).ok_or(NodeUiError::Node(
            RegtestNodeError::Address(ufc_wallet::error::Error::InvalidChainId { chain_id }),
        ))?;
        self.status = Some(node.status());
        self.events = node.drain_events();
        self.node = Some(node);
        self.error = None;
        self.status_message = Some(Key::DashboardStatusRunning);
        Ok(network)
    }

    /// Останавливает ноду graceful (переход в `Stopped`, состояние не персистится).
    pub fn stop(&mut self) {
        if let Some(node) = self.node.as_mut() {
            node.stop();
            self.events.extend(node.drain_events());
        }
        self.status = self.node.as_ref().map(RegtestNode::status);
        self.status_message = Some(Key::DashboardStatusStopped);
        self.error = None;
    }

    /// Признак работающей ноды.
    pub fn is_running(&self) -> bool {
        self.node.as_ref().is_some_and(RegtestNode::is_running)
    }

    /// Сеть запущенной ноды.
    pub fn network(&self) -> Option<Network> {
        self.node
            .as_ref()
            .and_then(|node| Network::from_chain_id(node.chain_id()))
    }

    /// Текущий статус для отображения.
    pub fn status(&self) -> Option<&NodeStatus> {
        self.status.as_ref()
    }

    /// Накопленные структурированные события EventBus.
    pub fn events(&self) -> &[NodeEvent] {
        &self.events
    }

    /// Синхронизирует dev-аллокацию для выбранного аккаунта кошелька.
    /// Вызывается при появлении деривированных аккаунтов, если нода запущена.
    pub fn sync_dev_funding(&mut self, accounts: &[DerivedAccount], index: usize) {
        let Some(node) = self.node.as_mut() else {
            return;
        };
        if !node.is_running() {
            return;
        }
        let Some(account) = accounts.get(index) else {
            return;
        };
        match node.fund_dev_account(&account.pubkey, DEV_FUND_AMOUNT) {
            Ok(Some(_)) => {
                self.events.extend(node.drain_events());
                self.status = Some(node.status());
            }
            Ok(None) => {}
            Err(error) => self.error = Some(error.into()),
        }
    }

    /// Подаёт подписанную tx-builder транзакцию в регтест-ноду.
    pub fn submit_signed(&mut self, signed: &SignedTx) -> Result<Receipt, NodeUiError> {
        let node = self.node.as_mut().ok_or(NodeUiError::NotRunning)?;
        if !node.is_running() {
            return Err(NodeUiError::NotRunning);
        }
        let receipt = node.submit(&signed.tx)?;
        let tx_hash = ufc_core::serialize::txid(&signed.canonical);
        self.last_receipt = Some((tx_hash, receipt.clone()));
        self.lookup_result = Some(Some(receipt.clone()));
        self.txid_query = signed.txid_hex.clone();
        self.events.extend(node.drain_events());
        self.status = Some(node.status());
        self.status_message = Some(Key::DashboardSubmitted);
        self.error = None;
        Ok(receipt)
    }

    /// Receipt по hex txid из state регтеста.
    pub fn lookup(&mut self, txid_hex: &str) -> Result<Option<Receipt>, NodeUiError> {
        let node = self.node.as_ref().ok_or(NodeUiError::NotRunning)?;
        let found = node.receipt_by_hex(txid_hex)?;
        self.lookup_result = Some(found.clone());
        self.error = None;
        Ok(found)
    }

    /// Баланс адреса из state регтеста (`None`, если адрес отсутствует в state).
    pub fn balance(&self, address: &str) -> Result<Option<u128>, NodeUiError> {
        let node = self.node.as_ref().ok_or(NodeUiError::NotRunning)?;
        Ok(node.balance(address)?)
    }

    /// История receipt'ов по адресу (только реальные данные).
    pub fn history(&self, address: &str) -> Result<Vec<(Hash, Receipt)>, NodeUiError> {
        let node = self.node.as_ref().ok_or(NodeUiError::NotRunning)?;
        Ok(node.history(address)?)
    }

    /// Активирует элемент клавиатурной навигации.
    pub fn activate(
        &mut self,
        slot: FocusSlot,
        wallet: &WalletPanel,
        tx_builder: &crate::tx_builder::TxBuilderPanel,
    ) {
        match slot {
            FocusSlot::StartStop => {
                if self.is_running() {
                    self.stop();
                } else {
                    if let Err(error) = self.start() {
                        self.error = Some(error);
                    }
                }
            }
            FocusSlot::Submit => {
                let result = tx_builder
                    .last_signed
                    .as_ref()
                    .ok_or(NodeUiError::NothingSigned)
                    .and_then(|signed| self.submit_signed(signed));
                self.record_result(result);
            }
            FocusSlot::Lookup => {
                let result = self.lookup(&self.txid_query.clone());
                self.record_result(result.map(|_| ()));
            }
        }
        let _ = wallet;
    }

    /// Записывает результат операции в статус/ошибку.
    pub fn record_result<T>(&mut self, result: Result<T, NodeUiError>) {
        match result {
            Ok(_) => self.error = None,
            Err(error) => self.record_error(error),
        }
    }

    /// Записывает типизированную ошибку операции.
    pub fn record_error(&mut self, error: NodeUiError) {
        self.error = Some(error);
        self.status_message = None;
    }

    /// Отрисовывает Node Dashboard; `focus` — элемент под видимым focus ring.
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        locale: Locale,
        colors: ColorTokens,
        focus: Option<FocusSlot>,
        wallet: &WalletPanel,
        tx_builder: &crate::tx_builder::TxBuilderPanel,
    ) {
        ui.heading(lookup(locale, Key::DashboardTitle));
        ui.label(lookup(locale, Key::DashboardStatus));
        let status_text = if self.is_running() {
            lookup(locale, Key::DashboardStatusRunning)
        } else {
            lookup(locale, Key::DashboardStatusStopped)
        };
        ui.colored_label(
            token_color(if self.is_running() {
                colors.success
            } else {
                colors.warn
            }),
            status_text,
        );

        if let Some(status) = &self.status {
            ui.label(lookup(locale, Key::DashboardChainId));
            ui.monospace(status.chain_id.to_string());
            ui.label(lookup(locale, Key::DashboardGenesisHash));
            ui.monospace(hex::encode(status.genesis_hash));
            ui.label(lookup(locale, Key::DashboardBlocks));
            ui.monospace(format::format_integer(u128::from(status.blocks), locale));
            ui.label(lookup(locale, Key::DashboardTxs));
            ui.monospace(format::format_integer(u128::from(status.txs), locale));
            ui.label(lookup(locale, Key::DashboardStateRoot));
            ui.monospace(hex::encode(status.state_root));
        }

        let start_stop = ui.button(if self.is_running() {
            lookup(locale, Key::DashboardStop)
        } else {
            lookup(locale, Key::DashboardStart)
        });
        if focus == Some(FocusSlot::StartStop) {
            paint_focus(ui, &start_stop, colors);
        }
        if start_stop.clicked() {
            self.activate(FocusSlot::StartStop, wallet, tx_builder);
        }

        ui.separator();
        ui.label(lookup(locale, Key::DashboardDevAllocation));
        ui.label(lookup(locale, Key::DashboardDevAllocationNote));

        let submit = ui.button(lookup(locale, Key::DashboardSubmit));
        if focus == Some(FocusSlot::Submit) {
            paint_focus(ui, &submit, colors);
        }
        if submit.clicked() {
            self.activate(FocusSlot::Submit, wallet, tx_builder);
        }

        ui.label(lookup(locale, Key::DashboardTxidLookup));
        let txid_input = ui.add(
            egui::TextEdit::singleline(&mut self.txid_query)
                .desired_width(420.0)
                .font(egui::TextStyle::Monospace),
        );
        if focus == Some(FocusSlot::Lookup) {
            txid_input.request_focus();
            paint_focus(ui, &txid_input, colors);
        }
        let lookup_button = ui.button(lookup(locale, Key::CommonOk));
        if focus == Some(FocusSlot::Lookup) {
            paint_focus(ui, &lookup_button, colors);
        }
        if lookup_button.clicked() {
            if let Err(error) = self.lookup(&self.txid_query.clone()) {
                self.record_error(error);
            }
        }
        if let Some(receipt) = self.lookup_result.as_ref().and_then(|found| found.as_ref()) {
            self.render_receipt(ui, locale, receipt);
        } else if self.lookup_result == Some(None) {
            state_view::draw_state(
                ui,
                locale,
                colors,
                StateKind::Empty,
                Some(Key::DashboardReceiptNotFound),
                false,
            );
        }

        if let Some((txid, receipt)) = &self.last_receipt {
            ui.separator();
            ui.label(lookup(locale, Key::DashboardReceipt));
            ui.monospace(hex::encode(txid));
            self.render_receipt(ui, locale, receipt);
        }

        if self.is_running() && !wallet.accounts.is_empty() {
            let address = self.address_query.trim().to_string();
            let address = if address.is_empty() {
                wallet.accounts[0].address.clone()
            } else {
                address
            };
            ui.label(lookup(locale, Key::DashboardAddress));
            ui.monospace(&address);
            if let Ok(Some(balance)) = self.balance(&address) {
                ui.label(lookup(locale, Key::DashboardBalance));
                ui.monospace(format::format_integer(balance, locale));
            }
            ui.label(lookup(locale, Key::DashboardHistory));
            match self.history(&address) {
                Ok(entries) if entries.is_empty() => {
                    state_view::draw_state(
                        ui,
                        locale,
                        colors,
                        StateKind::Empty,
                        Some(Key::CommonEmpty),
                        false,
                    );
                }
                Ok(entries) => {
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
                Err(error) => self.record_error(error),
            }
        }

        debug_assert_eq!(UNAVAILABLE_KEY, StateKind::Unavailable.message_key());
        ui.separator();
        for key in [
            Key::DashboardRounds,
            Key::DashboardCertificates,
            Key::DashboardCommittee,
        ] {
            ui.label(lookup(locale, key));
        }
        state_view::draw_state(
            ui,
            locale,
            colors,
            StateKind::Unavailable,
            Some(Key::DashboardStageNote),
            false,
        );
        ui.colored_label(
            token_color(colors.warn),
            lookup(locale, Key::DashboardStateLossWarning),
        );

        if let Some(status) = self.status_message {
            ui.colored_label(token_color(colors.success), lookup(locale, status));
        }
        if let Some(error) = &self.error {
            let retry = !self.is_running();
            let detail = error.i18n_key();
            if state_view::draw_state(
                ui,
                locale,
                colors,
                StateKind::Error { retry },
                Some(detail),
                false,
            ) {
                self.activate(FocusSlot::StartStop, wallet, tx_builder);
            }
        }
    }

    fn render_receipt(&self, ui: &mut Ui, locale: Locale, receipt: &Receipt) {
        ui.label(lookup(locale, Key::DashboardReceiptStatus));
        let status_key = match receipt.status {
            RECEIPT_STATUS_SUCCESS => Key::TxVerified,
            RECEIPT_STATUS_FAILURE => Key::CommonError,
            _ => Key::CommonUnavailable,
        };
        ui.label(lookup(locale, status_key));
        ui.label(lookup(locale, Key::DashboardReceiptGas));
        ui.monospace(format::format_integer(u128::from(receipt.gas_used), locale));
        ui.label(lookup(locale, Key::DashboardReceiptLogs));
        for log in &receipt.logs {
            ui.monospace(hex::encode(log));
        }
    }
}

fn token_color(hex: &'static str) -> egui::Color32 {
    crate::launcher::token_color(hex)
}

fn paint_focus(ui: &Ui, response: &Response, colors: ColorTokens) {
    ui.painter().rect_stroke(
        response.rect,
        CornerRadius::same(u8::try_from(tokens::radius::SM).unwrap_or(u8::MAX)),
        Stroke::new(2.0, token_color(colors.focus_ring)),
        egui::StrokeKind::Outside,
    );
}
