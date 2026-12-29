//! Исполнитель транзакций single-validator регтеста (P1-08, UFC-033/UFC-034).
//!
//! Последовательное in-process исполнение поверх `ufc-core::state` и
//! `ufc-vm-wasm` (ARCHITECT §9.1: `ufc-node` компонует крейты, `ufc-vm-wasm`
//! не знает про state). Receipts и blobs хранятся in-memory (RocksDB — Stage 4).
//! Нереализованные механики Stage 6/8 не выдумываются (инвариант #29).

use std::collections::BTreeMap;

use thiserror::Error;
use ufc_core::consensus_rules::{check_replay, check_tx_shape, ChainId, RulesError};
use ufc_core::economics::{check_block_gas, EconomicsError, BLOCK_GAS_LIMIT};
use ufc_core::serialize::{
    encode_transaction, signed_bytes, txid, AccountWire, Genesis, Receipt, SerializeError,
    Transaction, FORMAT_VERSION, MAX_CODE_LEN, RECEIPT_STATUS_FAILURE, RECEIPT_STATUS_SUCCESS,
};
use ufc_core::state::{
    Blake3Hasher, Block, Hash, State, StateError, StateHasher, StateOp, EMPTY_HASH,
};
use ufc_core::tx_types::{account_key, TxPayload, STAKE_SLOT_KEY};
use ufc_core::vm_traits::{
    BlockContext, CallKind, CallOutcome, CallRequest, ExecutionParams, Executor, Host, HostError,
    Log, VmError, VmFailure, ROUND_PLACEHOLDER,
};
use ufc_vm_wasm::WasmExecutor;

/// Типизированные ошибки executor'а (никогда не panic).
#[derive(Debug, Error)]
pub enum ExecutorError {
    /// Ошибки экономики контура (fixed block gas limit, фаза 0).
    #[error("economics: {0}")]
    Economics(#[from] EconomicsError),
    /// Ошибка правил консенсуса / валидации транзакции.
    #[error("rules: {0}")]
    Rules(#[from] RulesError),
    /// Ошибка канонического кодера.
    #[error("serialize: {0}")]
    Serialize(#[from] SerializeError),
    /// Ошибка проверки secp256k1-подписи.
    #[error("signature: {0}")]
    Signature(#[from] ufc_wallet::error::Error),
    /// Ошибка применения блока к состоянию.
    #[error("state: {0}")]
    State(#[from] StateError),
    /// Контракт не найден по адресу.
    #[error("contract not found at {0:?}")]
    ContractNotFound([u8; 32]),
    /// Байткод контракта не найден по `code_hash` (in-memory реестр Stage 1).
    #[error("code not found for hash {0:?}")]
    CodeNotFound([u8; 32]),
    /// Честная typed-заглушка functionalности Stage 6/8.
    #[error("not implemented: {feature} (issue {issue})")]
    NotImplemented {
        /// Название функциональности.
        feature: &'static str,
        /// Ссылка на задачу BACKLOG.
        issue: &'static str,
    },
}

struct PendingWrite {
    address: [u8; 32],
    slot: [u8; 32],
    old: Option<[u8; 32]>,
    new: [u8; 32],
}

/// Побочные записи блока вне SMT (BF-05): индекс blob и previous-значение
/// реестра кода, чтобы `unapply_last` восстанавливал их точно так же, как state.
struct BlockSide {
    blob_index: Option<usize>,
    code_hash: Option<Hash>,
    code_previous: Option<Vec<u8>>,
}

impl BlockSide {
    fn empty() -> Self {
        Self {
            blob_index: None,
            code_hash: None,
            code_previous: None,
        }
    }
}

struct StateHost<'a> {
    state: &'a State<Blake3Hasher>,
    codes: &'a BTreeMap<Hash, Vec<u8>>,
    executor: &'a WasmExecutor,
    block: BlockContext,
    address: [u8; 32],
    static_ctx: bool,
    writes: Vec<PendingWrite>,
    logs: Vec<Log>,
}

impl<'a> StateHost<'a> {
    fn new(
        state: &'a State<Blake3Hasher>,
        codes: &'a BTreeMap<Hash, Vec<u8>>,
        executor: &'a WasmExecutor,
        block: BlockContext,
        address: [u8; 32],
    ) -> Self {
        Self {
            state,
            codes,
            executor,
            block,
            address,
            static_ctx: false,
            writes: Vec::new(),
            logs: Vec::new(),
        }
    }

    fn mark(&self) -> usize {
        self.writes.len()
    }

    fn rollback_to(&mut self, writes_mark: usize, logs_mark: usize) {
        self.writes.truncate(writes_mark);
        self.logs.truncate(logs_mark);
    }
}

impl Host for StateHost<'_> {
    fn contract_address(&self) -> [u8; 32] {
        self.address
    }

    fn block_context(&self) -> &BlockContext {
        &self.block
    }

    fn storage_read(&self, key: &[u8; 32]) -> Option<Vec<u8>> {
        self.state
            .storage(&self.address, key)
            .map(|value| value.to_vec())
    }

    fn storage_write(&mut self, key: [u8; 32], value: &[u8]) -> Result<(), HostError> {
        if value.len() > ufc_core::serialize::MAX_STORAGE_VALUE_LEN {
            return Err(HostError::Other(String::from(
                "storage value exceeds 32-byte SMT slot",
            )));
        }
        // TODO(ADR-0008 amendment): короткие значения дополняются нулями справа;
        // Storage-слот SMT фиксированной ширины 32 байта.
        let mut padded = [0u8; ufc_core::serialize::MAX_STORAGE_VALUE_LEN];
        padded[..value.len()].copy_from_slice(value);
        if let Some(write) = self
            .writes
            .iter_mut()
            .find(|w| w.address == self.address && w.slot == key)
        {
            write.new = padded;
        } else {
            let old = self.state.storage(&self.address, &key);
            self.writes.push(PendingWrite {
                address: self.address,
                slot: key,
                old,
                new: padded,
            });
        }
        Ok(())
    }

    fn emit_log(&mut self, log: Log) -> Result<(), HostError> {
        self.logs.push(log);
        Ok(())
    }

    fn code_at(&self, address: &[u8; 32]) -> Option<Vec<u8>> {
        let code_hash = self.state.account(address)?.code_hash;
        self.codes.get(&code_hash).cloned()
    }

    fn call(&mut self, request: CallRequest) -> Result<CallOutcome, HostError> {
        let code = self
            .code_at(&request.callee)
            .ok_or(HostError::CodeNotFound(request.callee))?;
        let previous_address = self.address;
        let previous_static = self.static_ctx;
        let writes_mark = self.mark();
        let logs_mark = self.logs.len();
        if request.kind != CallKind::DelegateCall {
            self.address = request.callee;
        }
        self.static_ctx = previous_static || request.kind == CallKind::StaticCall;
        let params = ExecutionParams {
            gas_limit: request.gas_limit,
            entry: "invoke".to_string(),
            static_context: self.static_ctx,
            call_depth: request.call_depth,
        };
        let executor = self.executor;
        let outcome = executor.execute(self, &code, &request.input, &params);
        self.address = previous_address;
        self.static_ctx = previous_static;
        match outcome {
            Ok(result) => Ok(CallOutcome {
                status: result.status,
                output: result.output,
                logs: result.logs,
                gas_used: result.gas_used,
            }),
            Err(VmError::OutOfGas { .. }) => {
                self.rollback_to(writes_mark, logs_mark);
                Err(HostError::OutOfGas)
            }
            Err(_) => {
                self.rollback_to(writes_mark, logs_mark);
                Ok(CallOutcome {
                    status: RECEIPT_STATUS_FAILURE,
                    output: Vec::new(),
                    logs: Vec::new(),
                    gas_used: request.gas_limit,
                })
            }
        }
    }
}

fn u128_to_slot(value: u128) -> [u8; 32] {
    let mut out = [0u8; 32];
    out[..16].copy_from_slice(&value.to_le_bytes());
    out
}

fn slot_to_u128(slot: [u8; 32]) -> u128 {
    let mut buf = [0u8; 16];
    buf.copy_from_slice(&slot[..16]);
    u128::from_le_bytes(buf)
}

fn updated_account(old: Option<AccountWire>, balance: u128, nonce: u64) -> AccountWire {
    let mut account = old.unwrap_or(AccountWire {
        nonce: 0,
        balance: 0,
        code_hash: EMPTY_HASH,
        storage_root: EMPTY_HASH,
    });
    account.balance = balance;
    account.nonce = nonce;
    account
}

fn account_op(address: [u8; 32], old: Option<AccountWire>, new: AccountWire) -> StateOp {
    StateOp::Account {
        address,
        old,
        new: Some(new),
    }
}

/// Receipt проваленного VM-вызова (BF-11): `gas_used` берётся из фактического
/// расхода кадра, переданного executor'ом. `0` возможен только если расход
/// действительно неизмерим (fallback в `Executor::execute_with_failure`).
fn vm_failure_receipt(failure: &VmFailure) -> Receipt {
    Receipt {
        status: RECEIPT_STATUS_FAILURE,
        gas_used: failure.gas_used,
        logs: Vec::new(),
    }
}

/// Single-validator регтест-исполнитель: state, receipts, blobs и реестр кода.
pub struct RegtestExecutor {
    state: State<Blake3Hasher>,
    vm: WasmExecutor,
    receipts: BTreeMap<Hash, Receipt>,
    blobs: Vec<Vec<u8>>,
    codes: BTreeMap<Hash, Vec<u8>>,
    blocks: Vec<(Hash, Block)>,
    /// Параллелен `blocks`: по одной записи на каждый применённый блок.
    side_index: Vec<BlockSide>,
    round: u64,
}

impl RegtestExecutor {
    /// Пустой исполнитель для заданного `chain_id`.
    pub fn new(chain_id: u16) -> Result<Self, ExecutorError> {
        ChainId::from_u16(chain_id)?;
        Ok(Self {
            state: State::empty(),
            vm: WasmExecutor::new(),
            receipts: BTreeMap::new(),
            blobs: Vec::new(),
            codes: BTreeMap::new(),
            blocks: Vec::new(),
            side_index: Vec::new(),
            round: ROUND_PLACEHOLDER,
        })
    }

    /// Исполнитель с аллокациями генезиса (адреса → 32-байтовые ключи SMT).
    pub fn from_genesis(genesis: &Genesis) -> Result<Self, ExecutorError> {
        let mut executor = Self::new(genesis.chain_id)?;
        let mut ops = Vec::new();
        for allocation in &genesis.allocations {
            let address = account_key(&allocation.address);
            let old = executor.state.account(&address);
            let balance = old
                .as_ref()
                .map(|a| a.balance)
                .unwrap_or(0)
                .checked_add(allocation.amount)
                .ok_or(RulesError::ArithmeticOverflow {
                    field: "genesis.balance",
                })?;
            let nonce = old.as_ref().map(|a| a.nonce).unwrap_or(0);
            ops.push(account_op(
                address,
                old.clone(),
                updated_account(old, balance, nonce),
            ));
        }
        let block = Block {
            format_version: FORMAT_VERSION,
            state_root: EMPTY_HASH,
            ops,
            receipts: Vec::new(),
        };
        executor.state = executor.state.apply_block(&block)?.state;
        Ok(executor)
    }

    /// Текущее состояние.
    pub fn state(&self) -> &State<Blake3Hasher> {
        &self.state
    }

    /// Корень состояния.
    pub fn root(&self) -> Hash {
        self.state.root()
    }

    /// Аккаунт по 32-байтовому ключу SMT.
    pub fn account(&self, address: &Hash) -> Option<AccountWire> {
        self.state.account(address)
    }

    /// Слот storage контракта.
    pub fn storage(&self, address: &Hash, slot: &Hash) -> Option<[u8; 32]> {
        self.state.storage(address, slot)
    }

    /// Байткод по `code_hash`.
    pub fn code(&self, code_hash: &Hash) -> Option<&[u8]> {
        self.codes.get(code_hash).map(Vec::as_slice)
    }

    /// Receipt по `txid` (только чтение, инвариант #13).
    pub fn receipt(&self, txid: &Hash) -> Option<&Receipt> {
        self.receipts.get(txid)
    }

    /// Все receipts (txid → immutable Receipt).
    pub fn receipts(&self) -> &BTreeMap<Hash, Receipt> {
        &self.receipts
    }

    /// Blob-данные регтест-батча (DA-механизм — Stage 8).
    pub fn blobs(&self) -> &[Vec<u8>] {
        &self.blobs
    }

    /// Применённые регтест-блоки (для apply/unapply roundtrip).
    pub fn blocks(&self) -> &[(Hash, Block)] {
        &self.blocks
    }

    /// Регтест-фикстура: явная dev-аллокация баланса на адрес аккаунта.
    ///
    /// Применяется отдельным блоком (аналог `fixture_genesis` в интеграционных
    /// тестах P1-10), чтобы локальный кошелёк клиента мог подписывать
    /// транзакции в in-process регтесте без сети. Экономика стейкинга/эмиссии
    /// и faucet — Stage 6 (`TODO(ADR-0019 amendment)`, инвариант #29).
    pub fn allocate_dev_funds(
        &mut self,
        address: &Hash,
        amount: u128,
    ) -> Result<Hash, ExecutorError> {
        let old = self.state.account(address);
        let balance = old
            .as_ref()
            .map(|account| account.balance)
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(RulesError::ArithmeticOverflow {
                field: "dev_allocation.balance",
            })?;
        let nonce = old.as_ref().map(|account| account.nonce).unwrap_or(0);
        let mut block = Block {
            format_version: FORMAT_VERSION,
            state_root: EMPTY_HASH,
            ops: vec![account_op(
                *address,
                old.clone(),
                updated_account(old, balance, nonce),
            )],
            receipts: Vec::new(),
        };
        let applied = self.state.apply_block(&block)?;
        block.state_root = applied.state_root;
        self.state = applied.state;
        self.blocks.push((EMPTY_HASH, block));
        self.side_index.push(BlockSide::empty());
        Ok(self.state.root())
    }

    /// Обратный ход последнего блока (state, receipts, blobs и codes — BF-05).
    pub fn unapply_last(&mut self) -> Result<(), ExecutorError> {
        let (txid, block) = self.blocks.pop().ok_or(ExecutorError::NotImplemented {
            feature: "unapply on empty regtest",
            issue: "UFC-033",
        })?;
        self.state = self.state.unapply_block(&block)?;
        let side = self.side_index.pop().ok_or(ExecutorError::NotImplemented {
            feature: "missing side index on unapply",
            issue: "UFC-033",
        })?;
        self.receipts.remove(&txid);
        if let Some(index) = side.blob_index {
            debug_assert_eq!(self.blobs.len(), index + 1);
            self.blobs.truncate(index);
        }
        if let Some(hash) = side.code_hash {
            match side.code_previous {
                Some(previous) => {
                    self.codes.insert(hash, previous);
                }
                None => {
                    self.codes.remove(&hash);
                }
            }
        }
        Ok(())
    }

    /// Проверяет и исполняет одну транзакцию, возвращая неизменяемый Receipt.
    pub fn apply_transaction(&mut self, tx: &Transaction) -> Result<Receipt, ExecutorError> {
        let payload = check_tx_shape(tx)?;
        let sender = account_key(&tx.sender_pubkey);
        let old_sender = self.state.account(&sender);
        let expected_nonce = old_sender.as_ref().map(|a| a.nonce).unwrap_or(0);
        check_replay(tx, expected_nonce)?;
        ufc_wallet::crypto::verify(&signed_bytes(tx), &tx.signature, &tx.sender_pubkey)?;

        let tx_hash = txid(&encode_transaction(tx));
        let nonce_in_ops = matches!(
            tx.tx_type,
            ufc_core::serialize::TX_TYPE_TRANSFER
                | ufc_core::serialize::TX_TYPE_STAKE_DEPOSIT
                | ufc_core::serialize::TX_TYPE_STAKE_WITHDRAW
        );
        let next_nonce = expected_nonce
            .checked_add(1)
            .ok_or(RulesError::ArithmeticOverflow {
                field: "sender.nonce",
            })?;
        let mut ops: Vec<StateOp> = Vec::new();
        let mut new_code: Option<(Hash, Vec<u8>)> = None;
        let mut new_blob: Option<Vec<u8>> = None;

        let receipt = match payload {
            TxPayload::Transfer { to, amount } => {
                let balance = old_sender.as_ref().map(|a| a.balance).unwrap_or(0);
                let remaining =
                    balance
                        .checked_sub(amount)
                        .ok_or(RulesError::InsufficientBalance {
                            available: balance,
                            required: amount,
                        })?;
                let old_to = self.state.account(&to);
                let to_balance = old_to.as_ref().map(|a| a.balance).unwrap_or(0);
                let credited =
                    to_balance
                        .checked_add(amount)
                        .ok_or(RulesError::ArithmeticOverflow {
                            field: "recipient.balance",
                        })?;
                ops.push(account_op(
                    sender,
                    old_sender.clone(),
                    updated_account(old_sender.clone(), remaining, next_nonce),
                ));
                let to_nonce = old_to.as_ref().map(|a| a.nonce).unwrap_or(0);
                ops.push(account_op(
                    to,
                    old_to.clone(),
                    updated_account(old_to, credited, to_nonce),
                ));
                Receipt {
                    status: RECEIPT_STATUS_SUCCESS,
                    gas_used: 0,
                    logs: Vec::new(),
                }
            }
            TxPayload::Create { code } => {
                if code.len() > MAX_CODE_LEN {
                    return Err(RulesError::CodeTooLarge {
                        len: code.len(),
                        max: MAX_CODE_LEN,
                    }
                    .into());
                }
                // TODO(ADR-0007 amendment): адрес контракта = blake3(sender || nonce).
                let mut material = Vec::with_capacity(40);
                material.extend_from_slice(&sender);
                material.extend_from_slice(&expected_nonce.to_le_bytes());
                let contract = account_key(&material);
                let code_hash = Blake3Hasher::hash(&code);
                let created = AccountWire {
                    nonce: 0,
                    balance: 0,
                    code_hash,
                    storage_root: EMPTY_HASH,
                };
                ops.push(StateOp::Account {
                    address: contract,
                    old: self.state.account(&contract),
                    new: Some(created),
                });
                new_code = Some((code_hash, code));
                Receipt {
                    status: RECEIPT_STATUS_SUCCESS,
                    gas_used: 0,
                    logs: Vec::new(),
                }
            }
            TxPayload::Call {
                contract,
                input,
                gas_limit,
            } => {
                check_block_gas(gas_limit)?;
                let contract_account = self
                    .state
                    .account(&contract)
                    .ok_or(ExecutorError::ContractNotFound(contract))?;
                let code = self
                    .codes
                    .get(&contract_account.code_hash)
                    .ok_or(ExecutorError::CodeNotFound(contract_account.code_hash))?
                    .clone();
                let block = BlockContext {
                    chain_id: tx.chain_id,
                    round: self.round,
                    block_gas_limit: BLOCK_GAS_LIMIT,
                    sender,
                };
                let params = ExecutionParams {
                    gas_limit,
                    entry: "invoke".to_string(),
                    static_context: false,
                    call_depth: 0,
                };
                let (result, writes) = {
                    let mut host =
                        StateHost::new(&self.state, &self.codes, &self.vm, block, contract);
                    let outcome = self
                        .vm
                        .execute_with_failure(&mut host, &code, &input, &params);
                    (outcome, host.writes)
                };
                match result {
                    Ok(outcome) => {
                        for write in writes {
                            ops.push(StateOp::Storage {
                                address: write.address,
                                slot: write.slot,
                                old: write.old,
                                new: Some(write.new),
                            });
                        }
                        Receipt {
                            status: outcome.status,
                            gas_used: outcome.gas_used,
                            logs: outcome.logs.iter().map(|log| log.data.clone()).collect(),
                        }
                    }
                    Err(failure) => vm_failure_receipt(&failure),
                }
            }
            TxPayload::Blob { data } => {
                // TODO(ADR-0004/0019): DA-механизм и data-fee market — Stage 8;
                // здесь только валидация размера и сохранение в регтест-батче
                // (фиксация в реестре — после успешного apply_block, BF-05).
                new_blob = Some(data);
                Receipt {
                    status: RECEIPT_STATUS_SUCCESS,
                    gas_used: 0,
                    logs: Vec::new(),
                }
            }
            TxPayload::StakeDeposit { validator, amount } => {
                let balance = old_sender.as_ref().map(|a| a.balance).unwrap_or(0);
                let remaining =
                    balance
                        .checked_sub(amount)
                        .ok_or(RulesError::InsufficientBalance {
                            available: balance,
                            required: amount,
                        })?;
                let locked = self.stake_of(&validator);
                let next_locked =
                    locked
                        .checked_add(amount)
                        .ok_or(RulesError::ArithmeticOverflow {
                            field: "stake.locked",
                        })?;
                ops.push(account_op(
                    sender,
                    old_sender.clone(),
                    updated_account(old_sender.clone(), remaining, next_nonce),
                ));
                // BF-03: `old`/`new` обязаны отражать реальное наличие слота
                // (отсутствующий слот — `None`, а не нулевое слово), иначе
                // `unapply_block` не восстановит исходный root.
                ops.push(StateOp::Storage {
                    address: validator,
                    slot: STAKE_SLOT_KEY,
                    old: (locked != 0).then(|| u128_to_slot(locked)),
                    new: Some(u128_to_slot(next_locked)),
                });
                self.ensure_stake_account(&mut ops, &validator)?;
                Receipt {
                    status: RECEIPT_STATUS_SUCCESS,
                    gas_used: 0,
                    logs: Vec::new(),
                }
            }
            TxPayload::StakeWithdraw { validator, amount } => {
                // TODO(ADR-0018 amendment): Stage 1 — только self-custody вывод;
                // делегирование и per-staker реестр — Stage 6 (UFC-103).
                if validator != sender {
                    return Err(RulesError::StakeOwnerMismatch { sender, validator }.into());
                }
                let locked = self.stake_of(&validator);
                if amount > locked {
                    return Err(RulesError::StakeExceedsLocked {
                        requested: amount,
                        locked,
                    }
                    .into());
                }
                let next_locked = locked - amount;
                let balance = old_sender.as_ref().map(|a| a.balance).unwrap_or(0);
                let credited =
                    balance
                        .checked_add(amount)
                        .ok_or(RulesError::ArithmeticOverflow {
                            field: "sender.balance",
                        })?;
                ops.push(account_op(
                    sender,
                    old_sender.clone(),
                    updated_account(old_sender.clone(), credited, next_nonce),
                ));
                ops.push(StateOp::Storage {
                    address: validator,
                    slot: STAKE_SLOT_KEY,
                    old: (locked != 0).then(|| u128_to_slot(locked)),
                    new: (next_locked != 0).then(|| u128_to_slot(next_locked)),
                });
                Receipt {
                    status: RECEIPT_STATUS_SUCCESS,
                    gas_used: 0,
                    logs: Vec::new(),
                }
            }
        };

        // Для create/call/blob отсутствует отдельное списание баланса, но nonce
        // отправителя обязан монотонно расти (инвариант #2).
        if !nonce_in_ops {
            ops.insert(
                0,
                account_op(
                    sender,
                    old_sender.clone(),
                    updated_account(
                        old_sender.clone(),
                        old_sender.as_ref().map(|a| a.balance).unwrap_or(0),
                        next_nonce,
                    ),
                ),
            );
        }

        let mut block = Block {
            format_version: FORMAT_VERSION,
            state_root: EMPTY_HASH,
            ops,
            receipts: vec![receipt.clone()],
        };
        let applied = self.state.apply_block(&block)?;
        block.state_root = applied.state_root;
        self.state = applied.state;
        let mut side = BlockSide::empty();
        if let Some((hash, code)) = new_code {
            side.code_hash = Some(hash);
            side.code_previous = self.codes.insert(hash, code);
        }
        if let Some(data) = new_blob {
            self.blobs.push(data);
            side.blob_index = Some(self.blobs.len() - 1);
        }
        self.blocks.push((tx_hash, block));
        self.side_index.push(side);
        self.receipts.insert(tx_hash, receipt.clone());
        Ok(receipt)
    }

    fn stake_of(&self, validator: &Hash) -> u128 {
        self.state
            .storage(validator, &STAKE_SLOT_KEY)
            .map(slot_to_u128)
            .unwrap_or(0)
    }

    fn ensure_stake_account(
        &self,
        ops: &mut Vec<StateOp>,
        validator: &Hash,
    ) -> Result<(), ExecutorError> {
        if self.state.account(validator).is_none() {
            ops.push(StateOp::Account {
                address: *validator,
                old: None,
                new: Some(AccountWire {
                    nonce: 0,
                    balance: 0,
                    code_hash: EMPTY_HASH,
                    storage_root: EMPTY_HASH,
                }),
            });
        }
        Ok(())
    }
}
