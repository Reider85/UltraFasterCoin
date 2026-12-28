//! Witness v2: компактные доказательства доступа к SMT и stateless-верификация
//! блока без полного состояния (ADR-0008, ARCHITECT §3.2, инвариант #11).
//!
//! Все хэши вычисляются исключительно через [`StateHasher`], поэтому формат
//! пригоден для смены хэшера (ADR-0008 amendment) и ZK-пути. Формат witness
//! версионируется и кодируется каноническим кодеком `ufc-core/serialize`.
//! VM-исполнение `call` появится в P1-03 (UFC-028); здесь эффекты call
//! проверяются как объявленные `StateOp` плюс code preimage.

use crate::serialize::{
    self, CodePreimageWire, NodeWire, Receipt, StorageNodeWire, StorageProofWire, WitnessWire,
    FORMAT_VERSION, MAX_CODE_LEN, MAX_CODE_PREIMAGES, MAX_PROOF_KEYS, MAX_RECEIPTS_PER_BLOCK,
    MAX_WITNESS_NODES, WITNESS_FORMAT_VERSION,
};
use crate::state::{
    self, Account, Hash, Key, Smt, State, StateError, StateHasher, StateOp, Value, EMPTY_HASH,
};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Ключ storage: адрес контракта и слот в его поддереве.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct StorageKey {
    /// Адрес контракта.
    pub address: Key,
    /// Ключ слота.
    pub slot: Key,
}

/// Типизированные ошибки witness v2 (никогда не panic).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WitnessError {
    /// Неподдерживаемая версия формата witness.
    #[error("invalid witness format version: {0}")]
    InvalidVersion(u16),
    /// Неподдерживаемая версия формата блока.
    #[error("invalid block format version: {0}")]
    InvalidBlockVersion(u16),
    /// Лимит превышен до аллокации.
    #[error("limit exceeded for {field}: len {len}, max {max}")]
    LimitExceeded {
        /// Поле.
        field: &'static str,
        /// Заявленная длина.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Узел на пути отсутствует в witness'е.
    #[error("missing {domain} proof node")]
    MissingNode {
        /// Домен дерева: `account` или `storage`.
        domain: &'static str,
    },
    /// Один хэш узла соответствует разным узлам.
    #[error("contradictory proof")]
    ContradictoryProof,
    /// Недопустимая глубина пути.
    #[error("proof depth exceeded for {domain}")]
    DepthExceeded {
        /// Домен дерева.
        domain: &'static str,
    },
    /// Значение слота не является 32-байтовым словом.
    #[error("invalid storage value length: {0}")]
    InvalidValueLen(usize),
    /// Недопустимый статус receipt.
    #[error("invalid receipt status: {0}")]
    InvalidReceiptStatus(u8),
    /// blake3-хэш предоставленного кода не совпадает с `code_hash`.
    #[error("code hash mismatch: expected {expected:?}, got {actual:?}")]
    CodeHashMismatch {
        /// Ожидаемый хэш из аккаунта.
        expected: Hash,
        /// Фактический хэш предоставленного кода.
        actual: Hash,
    },
    /// Для контракта (в пре-стейте или созданного/изменённого блоком, BF-04)
    /// нет кода в witness'е.
    #[error("missing code preimage for {hash:?}")]
    MissingCodePreimage {
        /// Хэш отсутствующего кода.
        hash: Hash,
    },
    /// `StateOp.old` не совпадает с верифицированным pre-state из proof (BF-03).
    #[error("state op old value mismatch: {domain} at {address:?} (slot {slot:?})")]
    OldValueMismatch {
        /// Домен дерева: `account` или `storage`.
        domain: &'static str,
        /// Адрес аккаунта или контракта.
        address: Key,
        /// Слот storage (`None` для операций над аккаунтом).
        slot: Option<Key>,
    },
    /// Пост-стейт корень не совпадает с корнем блока.
    #[error("state root mismatch: expected {expected:?}, got {actual:?}")]
    RootMismatch {
        /// Корень из блока.
        expected: Hash,
        /// Полученный корень.
        actual: Hash,
    },
    /// Ошибка канонического декодера.
    #[error("invalid witness encoding: {0}")]
    Encoding(#[from] serialize::SerializeError),
    /// Ошибка чистого состояния.
    #[error("state error: {0}")]
    State(#[from] StateError),
}

/// Компактный multi-proof по затронутым ключам.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageProof {
    wire: StorageProofWire,
}

impl StorageProof {
    /// Создаёт proof из канонического представления, проверяя лимиты.
    pub fn from_wire(wire: StorageProofWire) -> Result<Self, WitnessError> {
        if wire.account_nodes.len() > MAX_WITNESS_NODES {
            return Err(WitnessError::LimitExceeded {
                field: "witness.account_nodes.len",
                len: wire.account_nodes.len(),
                max: MAX_WITNESS_NODES,
            });
        }
        if wire.storage_nodes.len() > MAX_WITNESS_NODES {
            return Err(WitnessError::LimitExceeded {
                field: "witness.storage_nodes.len",
                len: wire.storage_nodes.len(),
                max: MAX_WITNESS_NODES,
            });
        }
        Ok(Self { wire })
    }

    /// Узлы на путях к аккаунтам.
    pub fn account_nodes(&self) -> &[NodeWire] {
        &self.wire.account_nodes
    }

    /// Узлы на путях к слотам storage.
    pub fn storage_nodes(&self) -> &[StorageNodeWire] {
        &self.wire.storage_nodes
    }

    /// Общее число узлов proof'а.
    pub fn node_count(&self) -> usize {
        self.wire.account_nodes.len() + self.wire.storage_nodes.len()
    }
}

/// Witness v2: multi-proof и коды контрактов.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Witness {
    /// Версия формата (независим от `FORMAT_VERSION`).
    pub format_version: u16,
    /// Доказательства доступа к ключам.
    pub storage: StorageProof,
    /// Байты кода контрактов.
    pub code_preimages: Vec<CodePreimageWire>,
}

/// Результат stateless-верификации блока.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatelessResult {
    /// Корень состояния после применения блока.
    pub state_root: Hash,
    /// Неизменяемые receipts блока (газ ещё не пересчитывается, UFC-030).
    pub receipts: Vec<Receipt>,
}

impl Witness {
    /// Собирает witness из компонентов, проверяя версию и лимиты.
    pub fn new(
        storage: StorageProof,
        code_preimages: Vec<CodePreimageWire>,
    ) -> Result<Self, WitnessError> {
        if code_preimages.len() > MAX_CODE_PREIMAGES {
            return Err(WitnessError::LimitExceeded {
                field: "witness.code_preimages.len",
                len: code_preimages.len(),
                max: MAX_CODE_PREIMAGES,
            });
        }
        for preimage in &code_preimages {
            if preimage.code.len() > MAX_CODE_LEN {
                return Err(WitnessError::LimitExceeded {
                    field: "witness.code",
                    len: preimage.code.len(),
                    max: MAX_CODE_LEN,
                });
            }
        }
        Ok(Self {
            format_version: WITNESS_FORMAT_VERSION,
            storage,
            code_preimages,
        })
    }

    /// Каноническое представление witness'а.
    pub fn to_wire(&self) -> WitnessWire {
        WitnessWire {
            format_version: self.format_version,
            storage: self.storage.wire.clone(),
            code_preimages: self.code_preimages.clone(),
        }
    }

    /// Восстанавливает witness из канонического представления.
    pub fn from_wire(wire: WitnessWire) -> Result<Self, WitnessError> {
        if wire.format_version != WITNESS_FORMAT_VERSION {
            return Err(WitnessError::InvalidVersion(wire.format_version));
        }
        Self::new(StorageProof::from_wire(wire.storage)?, wire.code_preimages)
    }

    /// Кодирует witness в канонические байты.
    pub fn encode(&self) -> Vec<u8> {
        serialize::encode_witness(&self.to_wire())
    }

    /// Декодирует witness, проверяя версию и лимиты до аллокации.
    pub fn decode(bytes: &[u8]) -> Result<Self, WitnessError> {
        Self::from_wire(serialize::decode_witness(bytes)?)
    }

    /// Хэш witness'а через хэшер состояния (не вне трейта).
    pub fn hash<H: StateHasher>(&self) -> Hash {
        H::hash(&self.encode())
    }
}

fn node_hash<H: StateHasher>(node: &NodeWire) -> Hash {
    H::hash(&serialize::encode_node(node))
}

fn collect_proof<H: StateHasher>(
    state: &State<H>,
    addresses: &BTreeSet<Key>,
    slots: &BTreeMap<Key, BTreeSet<Key>>,
) -> Result<StorageProofWire, WitnessError> {
    if addresses.len() > MAX_PROOF_KEYS
        || slots.values().map(BTreeSet::len).sum::<usize>() > MAX_PROOF_KEYS
    {
        return Err(WitnessError::LimitExceeded {
            field: "witness.keys",
            len: addresses.len(),
            max: MAX_PROOF_KEYS,
        });
    }
    let mut account_nodes: BTreeMap<Hash, NodeWire> = BTreeMap::new();
    for address in addresses {
        for node in state.account_tree().collect_path(address) {
            account_nodes.insert(node_hash::<H>(&node), node);
        }
    }
    let mut storage_nodes: BTreeMap<(Key, Hash), NodeWire> = BTreeMap::new();
    for (address, address_slots) in slots {
        if let Some(tree) = state.storage_tree(address) {
            for slot in address_slots {
                for node in tree.collect_path(slot) {
                    storage_nodes.insert((*address, node_hash::<H>(&node)), node);
                }
            }
        }
    }
    if account_nodes.len() + storage_nodes.len() > MAX_WITNESS_NODES {
        return Err(WitnessError::LimitExceeded {
            field: "witness.nodes",
            len: account_nodes.len() + storage_nodes.len(),
            max: MAX_WITNESS_NODES,
        });
    }
    Ok(StorageProofWire {
        account_nodes: account_nodes.into_values().collect(),
        storage_nodes: storage_nodes
            .into_iter()
            .map(|((address, _), node)| StorageNodeWire { address, node })
            .collect(),
    })
}

fn block_keys(block: &state::Block) -> (BTreeSet<Key>, BTreeMap<Key, BTreeSet<Key>>) {
    let mut addresses = BTreeSet::new();
    let mut slots: BTreeMap<Key, BTreeSet<Key>> = BTreeMap::new();
    for op in &block.ops {
        match op {
            StateOp::Account { address, .. } => {
                addresses.insert(*address);
            }
            StateOp::Storage { address, slot, .. } => {
                addresses.insert(*address);
                slots.entry(*address).or_default().insert(*slot);
            }
        }
    }
    (addresses, slots)
}

/// Строит компактный proof для набора `(address, slot)` из полного состояния.
pub fn prove_storage<H: StateHasher>(
    state: &State<H>,
    keys: &[StorageKey],
) -> Result<StorageProof, WitnessError> {
    let mut addresses = BTreeSet::new();
    let mut slots: BTreeMap<Key, BTreeSet<Key>> = BTreeMap::new();
    for key in keys {
        addresses.insert(key.address);
        slots.entry(key.address).or_default().insert(key.slot);
    }
    StorageProof::from_wire(collect_proof::<H>(state, &addresses, &slots)?)
}

/// Строит witness для блока: все затронутые ключи и коды контрактов.
pub fn build_witness<H: StateHasher>(
    state: &State<H>,
    block: &state::Block,
    code_preimages: &[CodePreimageWire],
) -> Result<Witness, WitnessError> {
    if block.receipts.len() > MAX_RECEIPTS_PER_BLOCK {
        return Err(WitnessError::LimitExceeded {
            field: "block.receipts.len",
            len: block.receipts.len(),
            max: MAX_RECEIPTS_PER_BLOCK,
        });
    }
    let (addresses, slots) = block_keys(block);
    let storage = StorageProof::from_wire(collect_proof::<H>(state, &addresses, &slots)?)?;
    let mut ordered = code_preimages.to_vec();
    ordered.sort_by(|left, right| {
        left.code_hash
            .cmp(&right.code_hash)
            .then_with(|| left.code.cmp(&right.code))
    });
    Witness::new(storage, ordered)
}

fn node_map<H: StateHasher>(nodes: &[NodeWire]) -> Result<BTreeMap<Hash, &NodeWire>, WitnessError> {
    let mut map = BTreeMap::new();
    for node in nodes {
        let hash = node_hash::<H>(node);
        if let Some(existing) = map.insert(hash, node) {
            if existing != node {
                return Err(WitnessError::ContradictoryProof);
            }
        }
    }
    Ok(map)
}

fn walk<'a>(
    root: Hash,
    key: &Key,
    nodes: &BTreeMap<Hash, &'a NodeWire>,
    domain: &'static str,
) -> Result<Option<&'a NodeWire>, WitnessError> {
    let mut current = root;
    for depth in 0..state::DEPTH {
        if current == EMPTY_HASH {
            return Ok(None);
        }
        let node = nodes
            .get(&current)
            .ok_or(WitnessError::MissingNode { domain })?;
        match node {
            NodeWire::Leaf { key: existing, .. } => {
                return Ok(if existing == key { Some(node) } else { None });
            }
            NodeWire::Branch { left, right } => {
                current = if state::bit_at(key, depth) {
                    *right
                } else {
                    *left
                };
            }
        }
    }
    Err(WitnessError::DepthExceeded { domain })
}

fn verify_account(
    root: Hash,
    address: &Key,
    nodes: &BTreeMap<Hash, &NodeWire>,
) -> Result<Option<Account>, WitnessError> {
    match walk(root, address, nodes, "account")? {
        Some(NodeWire::Leaf { value, .. }) => Ok(Some(serialize::decode_account(value)?)),
        Some(_) => Err(WitnessError::ContradictoryProof),
        None => Ok(None),
    }
}

fn verify_slots(
    root: Hash,
    slots: &BTreeSet<Key>,
    nodes: &BTreeMap<Hash, &NodeWire>,
) -> Result<BTreeMap<Key, Option<Value>>, WitnessError> {
    let mut values = BTreeMap::new();
    for slot in slots {
        match walk(root, slot, nodes, "storage")? {
            Some(NodeWire::Leaf { value, .. }) => {
                let word: Value = value
                    .as_slice()
                    .try_into()
                    .map_err(|_| WitnessError::InvalidValueLen(value.len()))?;
                values.insert(*slot, Some(word));
            }
            Some(_) => return Err(WitnessError::ContradictoryProof),
            None => {
                values.insert(*slot, None);
            }
        }
    }
    Ok(values)
}

struct VerifiedProof {
    account_nodes: Vec<NodeWire>,
    accounts: BTreeMap<Key, Account>,
    storages: BTreeMap<Key, Vec<NodeWire>>,
    slots: BTreeMap<StorageKey, Option<Value>>,
}

fn verify_proof<H: StateHasher>(
    root: Hash,
    proof: &StorageProof,
    addresses: &BTreeSet<Key>,
    slots: &BTreeMap<Key, BTreeSet<Key>>,
) -> Result<VerifiedProof, WitnessError> {
    if addresses.len() > MAX_PROOF_KEYS
        || slots.values().map(BTreeSet::len).sum::<usize>() > MAX_PROOF_KEYS
    {
        return Err(WitnessError::LimitExceeded {
            field: "witness.keys",
            len: addresses.len(),
            max: MAX_PROOF_KEYS,
        });
    }
    let account_nodes = node_map::<H>(&proof.wire.account_nodes)?;
    let mut storages: BTreeMap<Key, BTreeMap<Hash, &NodeWire>> = BTreeMap::new();
    for entry in &proof.wire.storage_nodes {
        let hash = node_hash::<H>(&entry.node);
        let map = storages.entry(entry.address).or_default();
        if let Some(existing) = map.insert(hash, &entry.node) {
            if existing != &entry.node {
                return Err(WitnessError::ContradictoryProof);
            }
        }
    }

    let mut verified_accounts = BTreeMap::new();
    let mut verified_storages = BTreeMap::new();
    let mut verified_slots = BTreeMap::new();
    let empty_nodes = BTreeMap::new();
    let empty_slots = BTreeSet::new();
    for address in addresses {
        let account = verify_account(root, address, &account_nodes)?;
        if let Some(account) = account {
            verified_accounts.insert(*address, account);
        }
        let storage_root = verified_accounts
            .get(address)
            .map(|account| account.storage_root)
            .unwrap_or(EMPTY_HASH);
        let nodes = storages.get(address).unwrap_or(&empty_nodes);
        let slots = slots.get(address).unwrap_or(&empty_slots);
        for (slot, value) in verify_slots(storage_root, slots, nodes)? {
            verified_slots.insert(
                StorageKey {
                    address: *address,
                    slot,
                },
                value,
            );
        }
        if nodes.is_empty() {
            verified_storages.insert(*address, Vec::new());
        } else {
            verified_storages.insert(
                *address,
                nodes.values().map(|node| (*node).clone()).collect(),
            );
        }
    }
    Ok(VerifiedProof {
        account_nodes: proof.wire.account_nodes.clone(),
        accounts: verified_accounts,
        storages: verified_storages,
        slots: verified_slots,
    })
}

/// Верифицирует компактный proof без полного состояния.
pub fn verify_storage_proof<H: StateHasher>(
    pre_state_root: Hash,
    proof: &StorageProof,
    keys: &[StorageKey],
) -> Result<BTreeMap<StorageKey, Option<Value>>, WitnessError> {
    let mut addresses = BTreeSet::new();
    let mut slots: BTreeMap<Key, BTreeSet<Key>> = BTreeMap::new();
    for key in keys {
        addresses.insert(key.address);
        slots.entry(key.address).or_default().insert(key.slot);
    }
    Ok(verify_proof::<H>(pre_state_root, proof, &addresses, &slots)?.slots)
}

/// Проверяет все code preimages; хэш берётся только через `StateHasher`.
pub fn verify_code_preimages<H: StateHasher>(
    witness: &Witness,
) -> Result<BTreeMap<Hash, &[u8]>, WitnessError> {
    let mut by_hash = BTreeMap::new();
    for preimage in &witness.code_preimages {
        if preimage.code.len() > MAX_CODE_LEN {
            return Err(WitnessError::LimitExceeded {
                field: "witness.code",
                len: preimage.code.len(),
                max: MAX_CODE_LEN,
            });
        }
        let actual = H::hash(&preimage.code);
        if actual != preimage.code_hash {
            return Err(WitnessError::CodeHashMismatch {
                expected: preimage.code_hash,
                actual,
            });
        }
        if by_hash
            .insert(preimage.code_hash, preimage.code.as_slice())
            .is_some()
        {
            return Err(WitnessError::ContradictoryProof);
        }
    }
    Ok(by_hash)
}

/// Аутентифицирует `StateOp.old` верифицированным pre-state из proof (BF-03).
///
/// Каждый `old` обязан совпадать со значением в пре-стейте: `None` ↔ ключ
/// отсутствует, `Some` ↔ ключ присутствует с точно таким же значением.
/// Иначе блок с ложными `old` прошёл бы stateless-проверку (которая применяет
/// только `new`), но сломал бы `unapply_block`/reorg на полных узлах.
fn verify_ops_old_values(ops: &[StateOp], verified: &VerifiedProof) -> Result<(), WitnessError> {
    for op in ops {
        match op {
            StateOp::Account { address, old, .. } => {
                if old.as_ref() != verified.accounts.get(address) {
                    return Err(WitnessError::OldValueMismatch {
                        domain: "account",
                        address: *address,
                        slot: None,
                    });
                }
            }
            StateOp::Storage {
                address, slot, old, ..
            } => {
                let actual = verified
                    .slots
                    .get(&StorageKey {
                        address: *address,
                        slot: *slot,
                    })
                    .copied()
                    .flatten();
                if *old != actual {
                    return Err(WitnessError::OldValueMismatch {
                        domain: "storage",
                        address: *address,
                        slot: Some(*slot),
                    });
                }
            }
        }
    }
    Ok(())
}

/// Собирает все `code_hash`, для которых блоку/пре-стейту нужен преимаж кода (BF-04).
///
/// Помимо аккаунтов пре-стейта (из верифицированного proof) проверяются
/// `new`-значения всех `StateOp::Account`: контракт, созданный или обновлённый
/// самим блоком, обязан подтвердить код в witness'е, иначе light-client не
/// сможет проверить `H::hash(code) == code_hash` (P1-02, ADR-0008).
fn required_code_hashes(block: &state::Block, verified: &VerifiedProof) -> BTreeSet<Hash> {
    let mut hashes = BTreeSet::new();
    for account in verified.accounts.values() {
        if account.code_hash != EMPTY_HASH {
            hashes.insert(account.code_hash);
        }
    }
    for op in &block.ops {
        if let StateOp::Account {
            new: Some(account), ..
        } = op
        {
            if account.code_hash != EMPTY_HASH {
                hashes.insert(account.code_hash);
            }
        }
    }
    hashes
}

/// Stateless-применение блока: только witness + code preimages.
///
/// Эффекты `call` проверяются как объявленные `StateOp` и code preimage;
/// исполнение байткода — P1-03 (UFC-028). Пересчёт gas — P1-05 (UFC-030).
pub fn verify_block_stateless<H: StateHasher>(
    block: &state::Block,
    witness: &Witness,
    pre_state_root: Hash,
) -> Result<StatelessResult, WitnessError> {
    if block.format_version != FORMAT_VERSION {
        return Err(WitnessError::InvalidBlockVersion(block.format_version));
    }
    if witness.format_version != WITNESS_FORMAT_VERSION {
        return Err(WitnessError::InvalidVersion(witness.format_version));
    }
    if block.receipts.len() > MAX_RECEIPTS_PER_BLOCK {
        return Err(WitnessError::LimitExceeded {
            field: "block.receipts.len",
            len: block.receipts.len(),
            max: MAX_RECEIPTS_PER_BLOCK,
        });
    }
    let (addresses, slots) = block_keys(block);
    let verified = verify_proof::<H>(pre_state_root, &witness.storage, &addresses, &slots)?;
    verify_ops_old_values(&block.ops, &verified)?;
    // Аутентификация кода до восстановления дерева и применения блока
    // (включая контракты, созданные/обновлённые этим блоком — BF-04).
    let preimages = verify_code_preimages::<H>(witness)?;
    for hash in required_code_hashes(block, &verified) {
        if !preimages.contains_key(&hash) {
            return Err(WitnessError::MissingCodePreimage { hash });
        }
    }
    let accounts = Smt::<H>::from_proof_nodes(pre_state_root, &verified.account_nodes);
    let storages = verified
        .storages
        .into_iter()
        .map(|(address, nodes)| {
            let root = verified
                .accounts
                .get(&address)
                .map(|account| account.storage_root)
                .unwrap_or(EMPTY_HASH);
            (address, Smt::<H>::from_proof_nodes(root, &nodes))
        })
        .collect();
    let restored = State::<H>::from_parts(accounts, storages);
    let applied = restored.apply_block(block)?;
    if applied.state_root != block.state_root {
        return Err(WitnessError::RootMismatch {
            expected: block.state_root,
            actual: applied.state_root,
        });
    }
    for receipt in &block.receipts {
        if receipt.status != serialize::RECEIPT_STATUS_SUCCESS
            && receipt.status != serialize::RECEIPT_STATUS_FAILURE
        {
            return Err(WitnessError::InvalidReceiptStatus(receipt.status));
        }
    }
    Ok(StatelessResult {
        state_root: applied.state_root,
        receipts: block.receipts.clone(),
    })
}

/// VM-исполнение `call` в stateless-пути (честная заглушка до P1-03).
pub fn vm_call_executor_stub() -> Result<(), crate::error::Error> {
    Err(crate::error::Error::NotImplemented {
        feature: "stateless VM call execution",
        issue: "UFC-028",
    })
}

/// Пересчёт gas при stateless-верификации (честная заглушка до P1-05).
pub fn verify_gas_stub() -> Result<(), crate::error::Error> {
    Err(crate::error::Error::NotImplemented {
        feature: "stateless gas verification",
        issue: "UFC-030",
    })
}
