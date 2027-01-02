//! Чистое состояние: Sparse Merkle Tree и применение блоков (ARCHITECT §3.2, ADR-0008).
//!
//! Все функции чистые: исходное состояние не мутируется, I/O отсутствует.
//! Единая хэш-функция consensus-пути вынесена за трейт `StateHasher`:
//! через него вычисляются и узлы SMT, и L1-идентификаторы (`txid`,
//! `genesis_hash`, `receipt_hash`, `account_key`). Формат узлов фиксирован в
//! `serialize::NodeWire` и не меняется при смене хэшера (ADR-0008 amendment).

use crate::serialize::{self, AccountWire, NodeWire, Receipt, SerializeError, FORMAT_VERSION};
use std::collections::{BTreeMap, BTreeSet};
use std::convert::TryInto;
use std::fmt;
use std::marker::PhantomData;
use thiserror::Error;

/// 256-битный хэш узла или корень дерева.
pub type Hash = [u8; 32];
/// 256-битный ключ SMT: адрес аккаунта или слот storage.
pub type Key = [u8; 32];
/// Значение слота storage (одно 32-байтовое слово).
pub type Value = [u8; serialize::MAX_STORAGE_VALUE_LEN];

/// Маркер пустого поддерева; корень пустого дерева фиксирован.
pub const EMPTY_HASH: Hash = [0u8; 32];
/// Число уровней SMT (256-битные ключи).
pub const DEPTH: usize = 256;

/// Единый хэш-трейт consensus-пути: узлы SMT и 256-битные L1-идентификаторы.
/// Смена реализации для rollup-SMT — ADR-0008 amendment, не смена формата;
/// L1-идентификаторы остаются на `Blake3Hasher` (ADR-0008 Amendment 1).
pub trait StateHasher {
    /// Хэширует канонические байты (узла SMT или L1-структуры).
    fn hash(bytes: &[u8]) -> Hash;
}

/// Хэшер blake3 по ADR-0006/0008; нормативная реализация для L1-консенсуса.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Blake3Hasher;

impl StateHasher for Blake3Hasher {
    fn hash(bytes: &[u8]) -> Hash {
        *blake3::hash(bytes).as_bytes()
    }
}

/// Аккаунт в state: `{ nonce, balance, code_hash, storage_root }` (ADR-0008).
pub type Account = AccountWire;

/// Изменение состояния с до-/после-значениями для обратного хода.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateOp {
    /// Изменение аккаунта по адресу.
    Account {
        /// Адрес аккаунта (256-битный ключ SMT).
        address: Key,
        /// Значение до применения; `None` — аккаунт отсутствовал.
        old: Option<Account>,
        /// Значение после применения; `None` — удаление.
        new: Option<Account>,
    },
    /// Изменение слота storage контракта.
    Storage {
        /// Адрес контракта.
        address: Key,
        /// Ключ слота в отдельном поддереве контракта.
        slot: Key,
        /// Значение до применения.
        old: Option<Value>,
        /// Значение после применения; `None` — удаление.
        new: Option<Value>,
    },
}

/// Регтест-блок: набор изменений и корень после их применения.
///
/// Это не консенсусный блок DAG (Stage 2+), а конструкция для check `apply/verify`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// Версия формата.
    pub format_version: u16,
    /// Ожидаемый корень состояния после применения `ops`.
    pub state_root: Hash,
    /// Изменения состояния.
    pub ops: Vec<StateOp>,
    /// Receipts исполнения; проверка gas — P1-05 (UFC-030).
    pub receipts: Vec<Receipt>,
}

/// Результат чистого применения блока.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateResult<H: StateHasher = Blake3Hasher> {
    /// Новое состояние; исходное не мутировано.
    pub state: State<H>,
    /// Корень нового состояния.
    pub state_root: Hash,
}

/// Типизированные ошибки состояния (никогда не panic).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StateError {
    /// Корень состояния не совпадает с ожидаемым при обратном ходе.
    #[error("state root mismatch: expected {expected:?}, got {actual:?}")]
    RootMismatch {
        /// Ожидаемый корень.
        expected: Hash,
        /// Фактический корень.
        actual: Hash,
    },
    /// Некорректная кодировка аккаунта.
    #[error("invalid account encoding: {0}")]
    InvalidAccount(#[from] SerializeError),
    /// `StateOp.old` не совпадает с текущим состоянием перед применением op (BF-03).
    #[error("state op old value mismatch: {domain} at {address:?} (slot {slot:?})")]
    OldValueMismatch {
        /// Домен дерева: `account` или `storage`.
        domain: &'static str,
        /// Адрес аккаунта или контракта.
        address: Key,
        /// Слот storage (`None` для операций над аккаунтом).
        slot: Option<Key>,
    },
    /// Неподдерживаемая версия формата блока.
    #[error("invalid block format version: {0}")]
    InvalidBlockVersion(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    Leaf { key: Key, value: Vec<u8> },
    Branch { left: Hash, right: Hash },
}

fn bit(key: &Key, depth: usize) -> bool {
    let byte = key.get(depth / 8).copied().unwrap_or(0);
    ((byte >> (7 - (depth % 8))) & 1) == 1
}

/// Направление пути в SMT на заданной глубине (для proof-верификации).
pub(crate) fn bit_at(key: &Key, depth: usize) -> bool {
    bit(key, depth)
}

fn hash_node<H: StateHasher>(node: &Node) -> Hash {
    let wire = match node {
        Node::Leaf { key, value } => NodeWire::Leaf {
            key: *key,
            value: value.clone(),
        },
        Node::Branch { left, right } => NodeWire::Branch {
            left: *left,
            right: *right,
        },
    };
    H::hash(&serialize::encode_node(&wire))
}

fn new_leaf<H: StateHasher>(key: &Key, value: &[u8], nodes: &mut BTreeMap<Hash, Node>) -> Hash {
    let node = Node::Leaf {
        key: *key,
        value: value.to_vec(),
    };
    let hash = hash_node::<H>(&node);
    nodes.insert(hash, node);
    hash
}

fn make_branch<H: StateHasher>(left: Hash, right: Hash, nodes: &mut BTreeMap<Hash, Node>) -> Hash {
    if left == EMPTY_HASH && right == EMPTY_HASH {
        return EMPTY_HASH;
    }
    let node = Node::Branch { left, right };
    let hash = hash_node::<H>(&node);
    nodes.insert(hash, node);
    hash
}

fn collapse<H: StateHasher>(left: Hash, right: Hash, nodes: &mut BTreeMap<Hash, Node>) -> Hash {
    if left == EMPTY_HASH && right == EMPTY_HASH {
        return EMPTY_HASH;
    }
    if left == EMPTY_HASH && matches!(nodes.get(&right), Some(Node::Leaf { .. })) {
        return right;
    }
    if right == EMPTY_HASH && matches!(nodes.get(&left), Some(Node::Leaf { .. })) {
        return left;
    }
    make_branch::<H>(left, right, nodes)
}

fn split_leaves<H: StateHasher>(
    first: (Key, Vec<u8>),
    second: (Key, Vec<u8>),
    depth: usize,
    nodes: &mut BTreeMap<Hash, Node>,
) -> Hash {
    if depth >= DEPTH {
        return new_leaf::<H>(&second.0, &second.1, nodes);
    }
    let first_bit = bit(&first.0, depth);
    if first_bit == bit(&second.0, depth) {
        let child = split_leaves::<H>(first, second, depth + 1, nodes);
        if first_bit {
            make_branch::<H>(EMPTY_HASH, child, nodes)
        } else {
            make_branch::<H>(child, EMPTY_HASH, nodes)
        }
    } else {
        let first_hash = new_leaf::<H>(&first.0, &first.1, nodes);
        let second_hash = new_leaf::<H>(&second.0, &second.1, nodes);
        if bit(&first.0, depth) {
            make_branch::<H>(second_hash, first_hash, nodes)
        } else {
            make_branch::<H>(first_hash, second_hash, nodes)
        }
    }
}

fn insert_at<H: StateHasher>(
    current: Hash,
    key: &Key,
    value: &[u8],
    depth: usize,
    nodes: &mut BTreeMap<Hash, Node>,
) -> Hash {
    if current == EMPTY_HASH {
        return new_leaf::<H>(key, value, nodes);
    }
    match nodes.get(&current).cloned() {
        Some(Node::Leaf {
            key: existing,
            value: existing_value,
        }) => {
            if existing == *key {
                new_leaf::<H>(key, value, nodes)
            } else {
                split_leaves::<H>(
                    (existing, existing_value),
                    (*key, value.to_vec()),
                    depth,
                    nodes,
                )
            }
        }
        Some(Node::Branch { left, right }) => {
            if bit(key, depth) {
                let new_right = insert_at::<H>(right, key, value, depth + 1, nodes);
                collapse::<H>(left, new_right, nodes)
            } else {
                let new_left = insert_at::<H>(left, key, value, depth + 1, nodes);
                collapse::<H>(new_left, right, nodes)
            }
        }
        None => new_leaf::<H>(key, value, nodes),
    }
}

fn remove_at<H: StateHasher>(
    current: Hash,
    key: &Key,
    depth: usize,
    nodes: &mut BTreeMap<Hash, Node>,
) -> Hash {
    if current == EMPTY_HASH || depth >= DEPTH {
        return current;
    }
    match nodes.get(&current).cloned() {
        Some(Node::Leaf { key: existing, .. }) => {
            if existing == *key {
                EMPTY_HASH
            } else {
                current
            }
        }
        Some(Node::Branch { left, right }) => {
            if bit(key, depth) {
                let new_right = remove_at::<H>(right, key, depth + 1, nodes);
                collapse::<H>(left, new_right, nodes)
            } else {
                let new_left = remove_at::<H>(left, key, depth + 1, nodes);
                collapse::<H>(new_left, right, nodes)
            }
        }
        None => current,
    }
}

/// Sparse Merkle Tree in-memory: узлы content-addressed, корень детерминирован.
pub struct Smt<H: StateHasher = Blake3Hasher> {
    nodes: BTreeMap<Hash, Node>,
    root: Hash,
    _hasher: PhantomData<H>,
}

impl<H: StateHasher> Smt<H> {
    /// Пустое дерево с фиксированным корнем.
    pub fn empty() -> Self {
        Self {
            nodes: BTreeMap::new(),
            root: EMPTY_HASH,
            _hasher: PhantomData,
        }
    }

    /// Корень дерева.
    pub fn root(&self) -> Hash {
        self.root
    }

    /// Читает 32-байтовое значение storage по 256-битному ключу.
    pub fn get(&self, key: &Key) -> Option<Value> {
        let bytes = self.get_bytes(key)?;
        bytes.as_slice().try_into().ok()
    }

    /// Читает произвольные канонические байты (аккаунт) по ключу.
    pub fn get_bytes(&self, key: &Key) -> Option<Vec<u8>> {
        let mut current = self.root;
        let mut depth = 0usize;
        while current != EMPTY_HASH && depth < DEPTH {
            match self.nodes.get(&current) {
                Some(Node::Leaf {
                    key: existing,
                    value,
                }) => {
                    return if existing == key {
                        Some(value.clone())
                    } else {
                        None
                    };
                }
                Some(Node::Branch { left, right }) => {
                    current = if bit(key, depth) { *right } else { *left };
                    depth += 1;
                }
                None => return None,
            }
        }
        None
    }

    /// Собирает узлы на пути к ключу, включая конечный лист.
    pub(crate) fn collect_path(&self, key: &Key) -> Vec<NodeWire> {
        let mut path = Vec::new();
        let mut current = self.root;
        let mut depth = 0usize;
        while current != EMPTY_HASH && depth < DEPTH {
            match self.nodes.get(&current) {
                Some(Node::Leaf {
                    key: existing,
                    value,
                }) => {
                    path.push(NodeWire::Leaf {
                        key: *existing,
                        value: value.clone(),
                    });
                    break;
                }
                Some(Node::Branch { left, right }) => {
                    path.push(NodeWire::Branch {
                        left: *left,
                        right: *right,
                    });
                    current = if bit(key, depth) { *right } else { *left };
                    depth += 1;
                }
                None => break,
            }
        }
        path
    }

    /// Восстанавливает дерево из proof-узлов без полного state.
    pub(crate) fn from_proof_nodes(root: Hash, nodes: &[NodeWire]) -> Self {
        let mut tree = Self::empty();
        for wire in nodes {
            let node = match wire {
                NodeWire::Leaf { key, value } => Node::Leaf {
                    key: *key,
                    value: value.clone(),
                },
                NodeWire::Branch { left, right } => Node::Branch {
                    left: *left,
                    right: *right,
                },
            };
            let hash = hash_node::<H>(&node);
            tree.nodes.insert(hash, node);
        }
        tree.root = root;
        tree
    }

    /// Вставляет или обновляет 32-байтовое значение storage.
    pub fn set(&mut self, key: Key, value: Value) {
        self.set_bytes(key, value.to_vec());
    }

    /// Вставляет или обновляет произвольные канонические байты (аккаунт).
    pub fn set_bytes(&mut self, key: Key, value: Vec<u8>) {
        self.root = insert_at::<H>(self.root, &key, &value, 0, &mut self.nodes);
        self.prune();
    }

    /// Удаляет ключ; после удаления единственного ключа корень снова пустой.
    pub fn remove(&mut self, key: &Key) {
        self.root = remove_at::<H>(self.root, key, 0, &mut self.nodes);
        self.prune();
    }

    fn prune(&mut self) {
        let mut reachable = BTreeSet::new();
        let mut stack = vec![self.root];
        while let Some(hash) = stack.pop() {
            if hash == EMPTY_HASH || !reachable.insert(hash) {
                continue;
            }
            if let Some(Node::Branch { left, right }) = self.nodes.get(&hash) {
                stack.push(*left);
                stack.push(*right);
            }
        }
        self.nodes.retain(|hash, _| reachable.contains(hash));
    }
}

impl<H: StateHasher> Clone for Smt<H> {
    fn clone(&self) -> Self {
        Self {
            nodes: self.nodes.clone(),
            root: self.root,
            _hasher: PhantomData,
        }
    }
}

impl<H: StateHasher> fmt::Debug for Smt<H> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Smt")
            .field("root", &self.root)
            .field("nodes", &self.nodes)
            .finish()
    }
}

impl<H: StateHasher> PartialEq for Smt<H> {
    fn eq(&self, other: &Self) -> bool {
        self.root == other.root && self.nodes == other.nodes
    }
}

impl<H: StateHasher> Eq for Smt<H> {}

/// Состояние: основное дерево аккаунтов и storage-поддеревья по адресам.
pub struct State<H: StateHasher = Blake3Hasher> {
    accounts: Smt<H>,
    storages: BTreeMap<Key, Smt<H>>,
    _hasher: PhantomData<H>,
}

impl<H: StateHasher> State<H> {
    /// Пустое состояние.
    pub fn empty() -> Self {
        Self {
            accounts: Smt::empty(),
            storages: BTreeMap::new(),
            _hasher: PhantomData,
        }
    }

    /// Корень состояния (корень дерева аккаунтов).
    pub fn root(&self) -> Hash {
        self.accounts.root()
    }

    /// Основное дерево аккаунтов (для построения witness).
    pub(crate) fn account_tree(&self) -> &Smt<H> {
        &self.accounts
    }

    /// Поддерево storage контракта (для построения witness).
    pub(crate) fn storage_tree(&self, address: &Key) -> Option<&Smt<H>> {
        self.storages.get(address)
    }

    /// Собирает состояние из восстановленных деревьев proof'ов.
    pub(crate) fn from_parts(accounts: Smt<H>, storages: BTreeMap<Key, Smt<H>>) -> Self {
        Self {
            accounts,
            storages,
            _hasher: PhantomData,
        }
    }

    /// Возвращает аккаунт по адресу.
    pub fn account(&self, address: &Key) -> Option<Account> {
        let bytes = self.accounts.get_bytes(address)?;
        serialize::decode_account(&bytes).ok()
    }

    /// Возвращает значение storage-слота.
    pub fn storage(&self, address: &Key, slot: &Key) -> Option<Value> {
        self.storages.get(address)?.get(slot)
    }

    /// Чистое применение блока: новое состояние, исходное не мутировано.
    pub fn apply_block(&self, block: &Block) -> Result<StateResult<H>, StateError> {
        if block.format_version != FORMAT_VERSION {
            return Err(StateError::InvalidBlockVersion(block.format_version));
        }
        let mut next = self.clone();
        apply_ops::<H>(&mut next, &block.ops, false)?;
        let state_root = next.root();
        Ok(StateResult {
            state: next,
            state_root,
        })
    }

    /// Обратный ход: восстанавливает состояние до применения блока.
    pub fn unapply_block(&self, block: &Block) -> Result<State<H>, StateError> {
        let actual = self.root();
        if actual != block.state_root {
            return Err(StateError::RootMismatch {
                expected: block.state_root,
                actual,
            });
        }
        let mut previous = self.clone();
        apply_ops::<H>(&mut previous, &block.ops, true)?;
        Ok(previous)
    }

    /// Корень после применения блока (чистая функция без мутации).
    pub fn root_after(&self, block: &Block) -> Result<Hash, StateError> {
        Ok(self.apply_block(block)?.state_root)
    }
}

impl<H: StateHasher> Clone for State<H> {
    fn clone(&self) -> Self {
        Self {
            accounts: self.accounts.clone(),
            storages: self.storages.clone(),
            _hasher: PhantomData,
        }
    }
}

impl<H: StateHasher> fmt::Debug for State<H> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("State")
            .field("accounts", &self.accounts)
            .field("storages", &self.storages)
            .finish()
    }
}

impl<H: StateHasher> PartialEq for State<H> {
    fn eq(&self, other: &Self) -> bool {
        self.accounts == other.accounts && self.storages == other.storages
    }
}

impl<H: StateHasher> Eq for State<H> {}

fn apply_ops<H: StateHasher>(
    state: &mut State<H>,
    ops: &[StateOp],
    undo: bool,
) -> Result<(), StateError> {
    // BF-01: при откате ops идут в обратном порядке, чтобы последний op по
    // ключу откатился первым (A→B, B→C => unapply восстанавливает A).
    if undo {
        for op in ops.iter().rev() {
            apply_one_op::<H>(state, op, true);
        }
    } else {
        // BF-03: при прямом ходе каждый `old` обязан совпадать с состоянием
        // непосредственно перед этим op (для первого op — с пре-стейтом блока),
        // иначе `unapply_block` не сможет восстановить исходное состояние.
        for op in ops {
            verify_op_old::<H>(state, op)?;
            apply_one_op::<H>(state, op, false);
        }
    }
    state
        .storages
        .retain(|_, storage| storage.root() != EMPTY_HASH);
    Ok(())
}

fn verify_op_old<H: StateHasher>(state: &State<H>, op: &StateOp) -> Result<(), StateError> {
    match op {
        StateOp::Account { address, old, .. } => {
            if old.as_ref() != state.account(address).as_ref() {
                return Err(StateError::OldValueMismatch {
                    domain: "account",
                    address: *address,
                    slot: None,
                });
            }
        }
        StateOp::Storage {
            address, slot, old, ..
        } => {
            if *old != state.storage(address, slot) {
                return Err(StateError::OldValueMismatch {
                    domain: "storage",
                    address: *address,
                    slot: Some(*slot),
                });
            }
        }
    }
    Ok(())
}

fn apply_one_op<H: StateHasher>(state: &mut State<H>, op: &StateOp, undo: bool) {
    let address = match op {
        StateOp::Account { address, .. } | StateOp::Storage { address, .. } => *address,
    };
    match op {
        StateOp::Account { address, old, new } => {
            let chosen = if undo { old } else { new };
            match chosen {
                Some(account) => {
                    state
                        .accounts
                        .set_bytes(*address, serialize::encode_account(account));
                }
                None => state.accounts.remove(address),
            }
        }
        StateOp::Storage {
            address,
            slot,
            old,
            new,
        } => {
            let storage = state
                .storages
                .entry(*address)
                .or_insert_with(Smt::<H>::empty);
            let chosen = if undo { old } else { new };
            match chosen {
                Some(value) => storage.set(*slot, *value),
                None => storage.remove(slot),
            }
        }
    }
    // `storage_root` аккаунта обновляется сразу после каждого op, чтобы
    // последующие `old` в том же блоке видели согласованное состояние
    // (BF-01/BF-18: последовательное отслеживание `old`).
    if let Some(mut account) = state.account(&address) {
        account.storage_root = state
            .storages
            .get(&address)
            .map(Smt::root)
            .unwrap_or(EMPTY_HASH);
        state
            .accounts
            .set_bytes(address, serialize::encode_account(&account));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_has_fixed_root() {
        assert_eq!(State::<Blake3Hasher>::empty().root(), EMPTY_HASH);
        assert_eq!(Smt::<Blake3Hasher>::empty().root(), EMPTY_HASH);
    }

    #[test]
    fn insert_update_delete_restore_empty_root() {
        let key = [0x11u8; 32];
        let value = [0x22u8; 32];
        let mut tree = Smt::<Blake3Hasher>::empty();
        tree.set(key, value);
        assert_ne!(tree.root(), EMPTY_HASH);
        assert_eq!(tree.get(&key), Some(value));
        let root_after_insert = tree.root();
        tree.set(key, [0x33u8; 32]);
        assert_eq!(tree.get(&key), Some([0x33u8; 32]));
        assert_ne!(tree.root(), root_after_insert);
        tree.remove(&key);
        assert_eq!(tree.root(), EMPTY_HASH);
        assert_eq!(tree.get(&key), None);
    }

    #[test]
    fn different_keys_are_independent() {
        let mut tree = Smt::<Blake3Hasher>::empty();
        let first = [0x00u8; 32];
        let second = [0x80u8; 32];
        tree.set(first, [0x01u8; 32]);
        tree.set(second, [0x02u8; 32]);
        assert_eq!(tree.get(&first), Some([0x01u8; 32]));
        assert_eq!(tree.get(&second), Some([0x02u8; 32]));
        tree.remove(&first);
        assert_eq!(tree.get(&first), None);
        assert_eq!(tree.get(&second), Some([0x02u8; 32]));
    }

    #[test]
    fn unapply_rejects_wrong_root() {
        let block = Block {
            format_version: FORMAT_VERSION,
            state_root: [0xffu8; 32],
            ops: Vec::new(),
            receipts: Vec::new(),
        };
        assert!(matches!(
            State::<Blake3Hasher>::empty().unapply_block(&block),
            Err(StateError::RootMismatch { .. })
        ));
    }

    #[test]
    fn invalid_block_version_is_rejected() {
        let block = Block {
            format_version: 2,
            state_root: EMPTY_HASH,
            ops: Vec::new(),
            receipts: Vec::new(),
        };
        assert_eq!(
            State::<Blake3Hasher>::empty().apply_block(&block),
            Err(StateError::InvalidBlockVersion(2))
        );
    }
}
