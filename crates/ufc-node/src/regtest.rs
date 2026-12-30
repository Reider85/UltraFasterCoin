//! Embedded single-validator регтест-узел как библиотека (P1-13, UFC-180).
//!
//! Собирает `RegtestExecutor` поверх проверенного regtest-генезиса
//! (`config/genesis.regtest.json`, `chain_id = 3`, `EXPECTED_REGTEST_GENESIS_HASH`)
//! и предоставляет UI in-process источник данных:
//! статус, receipt'ы, балансы и историю по адресу. Никакой сети и DAG до
//! Stage 2; персистентности нет (RocksDB — Stage 4), при остановке состояние
//! теряется — UI показывает это явным предупреждением (инвариант #29).
//!
//! События ноды публикуются типизированным `EventBus` (канал, без
//! Mutex-polling, ARCHITECT §13) и параллельно структурированным
//! `tracing::info!` — без парсинга stdout.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{self, Receiver, Sender};

use thiserror::Error;
use tracing::info;
use ufc_core::serialize::{
    encode_transaction, txid, Genesis, Receipt, Transaction, RECEIPT_STATUS_FAILURE,
    RECEIPT_STATUS_SUCCESS,
};
use ufc_core::state::Hash;
use ufc_core::tx_types::{account_key, TxPayload};
use ufc_wallet::address::{decode_address, encode_address, AddressNetwork};

use crate::error::Error;
use crate::executor::{ExecutorError, RegtestExecutor};
use crate::genesis::{hash_of, verify_regtest_genesis, verify_startup_regtest_genesis};

/// Сумма локальной dev-аллокации регтеста (базисные единицы).
/// `TODO(ADR-0019 amendment)`: параметр не зафиксирован ADR, константа для
/// in-process регтеста, не эмиссия сети.
pub const DEV_FUND_AMOUNT: u128 = 1_000_000;

/// Типизированные ошибки embedded-ноды.
#[derive(Debug, Error)]
pub enum RegtestNodeError {
    /// Ошибка загрузки/сверки генезиса.
    #[error("genesis: {0}")]
    Genesis(#[from] Error),
    /// Ошибка executor'а регтеста.
    #[error("executor: {0}")]
    Executor(#[from] ExecutorError),
    /// Ошибка bech32-адреса.
    #[error("address: {0}")]
    Address(#[from] ufc_wallet::error::Error),
    /// Некорректный hex txid при поиске receipt'а.
    #[error("invalid txid hex")]
    InvalidTxid,
    /// Нода не запущена.
    #[error("regtest node is not running")]
    NotRunning,
    /// `chain_id` транзакции не совпадает с генезисом ноды (инвариант #2).
    #[error("chain id mismatch: node {expected}, tx {got}")]
    ChainMismatch {
        /// `chain_id` ноды.
        expected: u16,
        /// `chain_id` транзакции.
        got: u16,
    },
    /// Адрес belongs to another network (HRP не совпадает с `chain_id` ноды).
    #[error("address network mismatch: expected {expected}, got {got}")]
    AddressNetworkMismatch {
        /// Ожидаемый HRP.
        expected: &'static str,
        /// Фактический HRP.
        got: &'static str,
    },
}

/// Структурированное событие регтест-ноды (EventBus / tracing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeEvent {
    /// Нода запущена после успешной сверки `EXPECTED_REGTEST_GENESIS_HASH`.
    Started {
        /// `chain_id` из генезиса.
        chain_id: u16,
        /// Хэш проверенного генезиса.
        genesis_hash: Hash,
    },
    /// Явная dev-аллокация в регтесте (не эмиссия, не фиктивный баланс UI).
    DevFunded {
        /// 32-байтовый ключ SMT аккаунта.
        address: Hash,
        /// Аллоцированная сумма.
        amount: u128,
        /// Корень состояния после аллокации.
        state_root: Hash,
    },
    /// Транзакция применена, порождён неизменяемый receipt.
    TxApplied {
        /// `blake3(canonical)` транзакции.
        txid: Hash,
        /// `RECEIPT_STATUS_SUCCESS` / `RECEIPT_STATUS_FAILURE`.
        status: u8,
        /// Потраченный gas.
        gas_used: u64,
        /// Число логов receipt'а.
        log_count: usize,
        /// Корень состояния после применения.
        state_root: Hash,
    },
    /// Нода остановлена (graceful, состояние не сохраняется).
    Stopped {
        /// Число применённых блоков.
        blocks: u64,
        /// Число применённых транзакций.
        txs: u64,
    },
}

/// Снимок статуса ноды для Node Dashboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeStatus {
    /// Запущена ли нода.
    pub running: bool,
    /// `chain_id` из генезиса.
    pub chain_id: u16,
    /// Хэш проверенного генезиса (`EXPECTED_GENESIS_HASH`).
    pub genesis_hash: Hash,
    /// Число применённых регтест-блоков (включая dev-аллокации).
    pub blocks: u64,
    /// Число применённых транзакций.
    pub txs: u64,
    /// Текущий корень SMT state.
    pub state_root: Hash,
}

/// In-process регтест-нода: проверенный генезис + `RegtestExecutor` + EventBus.
pub struct RegtestNode {
    executor: RegtestExecutor,
    genesis: Genesis,
    genesis_hash: Hash,
    events_tx: Sender<NodeEvent>,
    events_rx: Receiver<NodeEvent>,
    tx_index: BTreeMap<Hash, Transaction>,
    dev_funded: BTreeSet<Hash>,
    running: bool,
}

impl std::fmt::Debug for RegtestNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegtestNode")
            .field("genesis_hash", &self.genesis_hash)
            .field("chain_id", &self.genesis.chain_id)
            .field("running", &self.running)
            .field("txs", &self.tx_index.len())
            .field("dev_funded", &self.dev_funded.len())
            .finish_non_exhaustive()
    }
}

impl RegtestNode {
    /// Запуск из `UFC_REGTEST_GENESIS_PATH` / `config/genesis.regtest.json`
    /// со сверкой `EXPECTED_REGTEST_GENESIS_HASH` (инвариант #10).
    pub fn start() -> Result<Self, RegtestNodeError> {
        let genesis = verify_startup_regtest_genesis()?;
        Self::from_verified_genesis(genesis)
    }

    /// Запуск из строки JSON regtest-генезиса (для тестов и встроенного профиля).
    pub fn start_from_json(json: &str) -> Result<Self, RegtestNodeError> {
        let genesis = verify_regtest_genesis(json)?;
        Self::from_verified_genesis(genesis)
    }

    fn from_verified_genesis(genesis: Genesis) -> Result<Self, RegtestNodeError> {
        let genesis_hash = hash_of(&genesis);
        let executor = RegtestExecutor::from_genesis(&genesis)?;
        let (events_tx, events_rx) = mpsc::channel();
        let mut node = Self {
            executor,
            genesis,
            genesis_hash,
            events_tx,
            events_rx,
            tx_index: BTreeMap::new(),
            dev_funded: BTreeSet::new(),
            running: true,
        };
        let chain_id = node.chain_id();
        info!(
            chain_id,
            genesis_hash = %hex::encode(node.genesis_hash),
            "regtest node started"
        );
        node.publish(NodeEvent::Started {
            chain_id,
            genesis_hash: node.genesis_hash,
        });
        Ok(node)
    }

    fn publish(&mut self, event: NodeEvent) {
        let _ = self.events_tx.send(event);
    }

    /// `chain_id` из проверенного генезиса.
    pub fn chain_id(&self) -> u16 {
        self.genesis.chain_id
    }

    /// Хэш проверенного генезиса.
    pub fn genesis_hash(&self) -> Hash {
        self.genesis_hash
    }

    /// Сеть адресов, соответствующая `chain_id` генезиса.
    pub fn address_network(&self) -> Result<AddressNetwork, RegtestNodeError> {
        Ok(AddressNetwork::from_chain_id(self.chain_id())?)
    }

    /// Фактический HRP адресов ноды.
    pub fn hrp(&self) -> Result<&'static str, RegtestNodeError> {
        Ok(self.address_network()?.hrp())
    }

    /// Текущий статус для дашборда.
    pub fn status(&self) -> NodeStatus {
        NodeStatus {
            running: self.running,
            chain_id: self.chain_id(),
            genesis_hash: self.genesis_hash,
            blocks: u64::try_from(self.executor.blocks().len()).unwrap_or(u64::MAX),
            txs: u64::try_from(self.tx_index.len()).unwrap_or(u64::MAX),
            state_root: self.executor.root(),
        }
    }

    /// Только для чтения: доступ к executor'у (балансы, storage, receipts).
    pub fn executor(&self) -> &RegtestExecutor {
        &self.executor
    }

    /// Считывает все накопленные события EventBus (не блокирует).
    pub fn drain_events(&mut self) -> Vec<NodeEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.events_rx.try_recv() {
            events.push(event);
        }
        events
    }

    /// Явная dev-аллокация регтеста для публичного ключа клиентского кошелька.
    ///
    /// Повторный вызов для того же ключа не меняет баланс. Сумма проходит через
    /// checked-арифметику executor'а и порождает реальный `StateOp`, а не
    /// декоративное значение в UI.
    pub fn fund_dev_account(
        &mut self,
        pubkey: &[u8],
        amount: u128,
    ) -> Result<Option<Hash>, RegtestNodeError> {
        if !self.running {
            return Err(RegtestNodeError::NotRunning);
        }
        let address = account_key(pubkey);
        if self.dev_funded.contains(&address) {
            return Ok(None);
        }
        let state_root = self.executor.allocate_dev_funds(&address, amount)?;
        self.dev_funded.insert(address);
        let hrp = self.hrp()?;
        let bech32 = encode_address(self.address_network()?, pubkey)?;
        info!(
            %bech32,
            hrp,
            amount,
            state_root = %hex::encode(state_root),
            "regtest dev allocation applied"
        );
        self.publish(NodeEvent::DevFunded {
            address,
            amount,
            state_root,
        });
        Ok(Some(state_root))
    }

    /// Принимает подписанную транзакцию из tx-builder и возвращает receipt.
    pub fn submit(&mut self, tx: &Transaction) -> Result<Receipt, RegtestNodeError> {
        if !self.running {
            return Err(RegtestNodeError::NotRunning);
        }
        if tx.chain_id != self.chain_id() {
            return Err(RegtestNodeError::ChainMismatch {
                expected: self.chain_id(),
                got: tx.chain_id,
            });
        }
        let receipt = self.executor.apply_transaction(tx)?;
        let tx_hash = txid(&encode_transaction(tx));
        self.tx_index.insert(tx_hash, tx.clone());
        let state_root = self.executor.root();
        info!(
            txid = %hex::encode(tx_hash),
            status = receipt.status,
            gas_used = receipt.gas_used,
            logs = receipt.logs.len(),
            state_root = %hex::encode(state_root),
            "regtest transaction applied"
        );
        self.publish(NodeEvent::TxApplied {
            txid: tx_hash,
            status: receipt.status,
            gas_used: receipt.gas_used,
            log_count: receipt.logs.len(),
            state_root,
        });
        Ok(receipt)
    }

    /// Receipt по hex `txid` (immuatable, инвариант #13).
    pub fn receipt_by_hex(&self, txid_hex: &str) -> Result<Option<Receipt>, RegtestNodeError> {
        let bytes = hex::decode(txid_hex.trim()).map_err(|_| RegtestNodeError::InvalidTxid)?;
        let hash: Hash = bytes
            .try_into()
            .map_err(|_| RegtestNodeError::InvalidTxid)?;
        Ok(self.executor.receipt(&hash).cloned())
    }

    /// Баланс валидного bech32-адреса из state регтеста.
    pub fn balance(&self, address: &str) -> Result<Option<u128>, RegtestNodeError> {
        let key = self.address_key(address)?;
        Ok(self.executor.account(&key).map(|account| account.balance))
    }

    /// История receipt'ов по адресу (только реальные применённые транзакции;
    /// пустой список означает отсутствие операций, а не фиктивные записи).
    pub fn history(&self, address: &str) -> Result<Vec<(Hash, Receipt)>, RegtestNodeError> {
        let target = self.address_key(address)?;
        let mut out = Vec::new();
        for (tx_hash, receipt) in self.executor.receipts() {
            let Some(tx) = self.tx_index.get(tx_hash) else {
                continue;
            };
            if account_key(&tx.sender_pubkey) == target
                || payload_mentions(&self.executor_payload(tx), &target)
            {
                out.push((*tx_hash, receipt.clone()));
            }
        }
        Ok(out)
    }

    fn executor_payload(&self, tx: &Transaction) -> Option<TxPayload> {
        ufc_core::tx_types::decode_tx_payload(tx.tx_type, &tx.payload).ok()
    }

    fn address_key(&self, address: &str) -> Result<Hash, RegtestNodeError> {
        let (network, pubkey) = decode_address(address)?;
        let expected = self.address_network()?;
        if network != expected {
            return Err(RegtestNodeError::AddressNetworkMismatch {
                expected: expected.hrp(),
                got: network.hrp(),
            });
        }
        Ok(account_key(&pubkey))
    }

    /// Graceful остановка: дренирует EventBus и фиксирует событие `Stopped`.
    /// На Stage 1 состояния не персистятся и при закрытии клиента теряются.
    pub fn stop(&mut self) {
        if !self.running {
            return;
        }
        let status = self.status();
        self.running = false;
        info!(
            blocks = status.blocks,
            txs = status.txs,
            "regtest node stopped (in-memory state dropped)"
        );
        self.publish(NodeEvent::Stopped {
            blocks: status.blocks,
            txs: status.txs,
        });
    }

    /// Признак работающей ноды.
    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Drop for RegtestNode {
    fn drop(&mut self) {
        self.stop();
    }
}

fn payload_mentions(payload: &Option<TxPayload>, target: &Hash) -> bool {
    match payload {
        Some(TxPayload::Transfer { to, .. })
        | Some(TxPayload::StakeDeposit { validator: to, .. })
        | Some(TxPayload::StakeWithdraw { validator: to, .. })
        | Some(TxPayload::Call { contract: to, .. }) => to == target,
        _ => false,
    }
}

/// Классифицирует статус receipt'а для отображения в UI.
pub const fn receipt_status_label(status: u8) -> &'static str {
    match status {
        RECEIPT_STATUS_SUCCESS => "success",
        RECEIPT_STATUS_FAILURE => "failure",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_status_labels_are_stable() {
        assert_eq!(receipt_status_label(RECEIPT_STATUS_SUCCESS), "success");
        assert_eq!(receipt_status_label(RECEIPT_STATUS_FAILURE), "failure");
        assert_eq!(receipt_status_label(0x7f), "unknown");
    }
}
