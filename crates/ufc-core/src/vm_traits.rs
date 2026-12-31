//! Трейты VM-инверсии зависимостей (`ufc-core`, 0 I/O; ARCHITECT §3.2, §9.1).
//!
//! [`Host`] — доступ контракта к storage/логам/контексту блока и вложенным
//! вызовам. [`Executor`] — точка входа в VM. Оба трейта живут в ядре: будущий
//! executor (`ufc-node`) зависит от [`Executor`], а не от `wasmi`; `ufc-vm-wasm`
//! зависит от [`Host`], а не от `state`. Это разрывает цикл по ARCHITECT §9.1.
//!
//! Ни один тип здесь не знает о персистентности, сети или партicular-рантайме.
//! Лимиты и режимы, отсутствующие в ADR, FIXED как константы с пометкой
//! `TODO(ADR-xxxx amendment)` (правило 10 контекст-промпта Stage 1).

use thiserror::Error;

/// TODO(ADR-0001): номер раунда — концепция DAG (Stage 2+); в regtest Stage 1
/// контракт видит явно помеченный placeholder.
pub const ROUND_PLACEHOLDER: u64 = 0;

/// Контекст блока, доступный контракту через host-функцию `block_context`.
///
/// TODO(ADR-0007 amendment): бинарный layout host-ABI (не consensus-кодировка):
/// `chain_id: u16 LE | round: u64 LE | block_gas_limit: u64 LE | sender: [u8;32]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockContext {
    /// `chain_id` из replay protection (1/2/3).
    pub chain_id: u16,
    /// Номер раунда (placeholder до Stage 2).
    pub round: u64,
    /// Предел gas блока (`ufc_core::economics::BLOCK_GAS_LIMIT`, P1-09).
    pub block_gas_limit: u64,
    /// Отправитель транзакции (сырые 32 байта).
    pub sender: [u8; 32],
}

/// Лог, испущенный контрактом (`emit_log`; инвариант #13 — попадает в Receipt).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    /// Адрес контракта-источника.
    pub address: [u8; 32],
    /// Неиндексируемые данные события.
    pub data: Vec<u8>,
}

/// Вид вложенного вызова (`call` / `delegatecall` / `staticcall`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    /// Обычный вызов: storage вызываемого контракта.
    Call,
    /// Вызов с storage-контекстом вызывающего (ADR-0007).
    DelegateCall,
    /// read-only вызов: любая запись или лог → контролируемый reject.
    StaticCall,
}

/// Запрос вложенного вызова, передаваемый через [`Host::call`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallRequest {
    /// Вид вызова.
    pub kind: CallKind,
    /// Адрес вызываемого контракта (для `delegatecall` — источник кода).
    pub callee: [u8; 32],
    /// Входные данные вызова.
    pub input: Vec<u8>,
    /// Остаток gas вызывающего кадра, передаваемый во вложенный вызов
    /// (P1-05/UFC-030); вложенный кадр не может потратить больше.
    pub gas_limit: u64,
    /// Глубина вложенного кадра (0 для корневого вызова). Хост обязан
    /// передать это значение в `ExecutionParams.call_depth` вложенного
    /// исполнения (P1-06/UFC-031).
    pub call_depth: u32,
}

/// Результат вложенного вызова.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallOutcome {
    /// `RECEIPT_STATUS_SUCCESS` / `RECEIPT_STATUS_FAILURE` (инвариант #13).
    pub status: u8,
    /// Возвращённые данные (могут быть пустыми).
    pub output: Vec<u8>,
    /// Логи вложенного вызова.
    pub logs: Vec<Log>,
    /// Gas, реально израсходованный вложенным вызовом (P1-05/UFC-030);
    /// вычитается из gas вызывающего кадра.
    pub gas_used: u64,
}

/// Параметры одного исполнения контракта.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionParams {
    /// Лимит gas вызывающей стороны: источник топлива для metering (P1-05).
    pub gas_limit: u64,
    /// Имя экспортируемой entry-функции WASM-модуля.
    pub entry: String,
    /// Признак статического (read-only) контекста.
    pub static_context: bool,
    /// Глубина текущего кадра в стеке вызовов: 0 для корневого вызова,
    /// увеличивается хостом на 1 для каждого вложенного `call` (P1-06/UFC-031).
    pub call_depth: u32,
}

/// Провал исполнения контракта вместе с фактически израсходованным gas
/// (BF-11): receipt обязан отражать расход и при trap/revert/лимитах,
/// а не только при `OutOfGas`.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("{error}")]
pub struct VmFailure {
    /// Типизированная причина провала.
    pub error: VmError,
    /// Gas, реально израсходованный кадром до провала (не превышает лимит).
    /// `0` допустим только если расход неизмерим (например, ошибка до
    /// инициализации счётчика топлива кадра).
    pub gas_used: u64,
}

impl From<VmError> for VmFailure {
    /// Fallback `gas_used: 0` для ошибок до начала metering (или когда расход
    /// неизмерим); metering-движки обязаны явно указать фактический расход.
    fn from(error: VmError) -> Self {
        Self { error, gas_used: 0 }
    }
}

/// Результат исполнения контракта.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionOutcome {
    /// `RECEIPT_STATUS_SUCCESS` / `RECEIPT_STATUS_FAILURE`.
    pub status: u8,
    /// Возвращённые данные.
    pub output: Vec<u8>,
    /// Зафиксированные логи (только при успехе).
    pub logs: Vec<Log>,
    /// Gas исполнения (P1-05/UFC-030); детерминированная функция от
    /// `(code, input, state)` и таблицы весов (ADR-0014).
    pub gas_used: u64,
}

/// Ошибки, которые VM получает от среды исполнения.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum HostError {
    /// Попытка записи из `staticcall` (read-only).
    #[error("storage write denied in static context")]
    StaticWriteDenied,
    /// Попытка испустить лог из `staticcall`.
    #[error("log emission denied in static context")]
    StaticLogDenied,
    /// Адрес контракта не найден в реестре среды.
    #[error("code not found for contract {0:?}")]
    CodeNotFound([u8; 32]),
    /// Прочая типизированная ошибка среды (используется тестовыми хостами).
    #[error("host error: {0}")]
    Other(String),
    /// Gas исчерпан во вложенном вызове: кадр хоста обязан прервать вызов,
    /// чтобы вызывающий кадр тоже откатил свои эффекты (P1-05/UFC-030).
    #[error("out of gas in nested call")]
    OutOfGas,
}

/// Типизированные ошибки VM (маппинг `wasmi::Error` делает `ufc-vm-wasm`).
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum VmError {
    /// Байткод не прошёл валидацию загрузки модуля.
    #[error("invalid bytecode: {0}")]
    InvalidBytecode(String),
    /// Импорт, который не определён в host-окружении.
    #[error("missing import: {module}.{name}")]
    MissingImport {
        /// Имя модуля импорта.
        module: String,
        /// Имя функции импорта.
        name: String,
    },
    /// Экспорт, отсутствующий в инстанцированном модуле контракта
    /// (`invoke`, `memory`; BF-20).
    #[error("missing export: {name}")]
    MissingExport {
        /// Имя отсутствующего экспорта.
        name: String,
    },
    /// Ошибка инстанциации (линковка/старт-функция).
    #[error("instantiation failed: {0}")]
    Instantiation(String),
    /// Ошибка вызова entry-функции.
    #[error("invoke failed: {function}: {reason}")]
    Invoke {
        /// Имя entry-функции.
        function: String,
        /// Причина.
        reason: String,
    },
    /// Контракт завершился со статусом failure (revert).
    #[error("contract reverted")]
    ContractRevert,
    /// Некорректные размеры/формат входных данных host-функции.
    #[error("invalid input for {function}: {reason}")]
    InvalidInput {
        /// Имя host-функции.
        function: &'static str,
        /// Причина.
        reason: &'static str,
    },
    /// Выход за границы linear memory (проверено до чтения/записи).
    #[error("memory access out of bounds at {ptr}..{len}")]
    MemoryBounds {
        /// Начало запрошенного диапазона.
        ptr: u32,
        /// Длина запрошенного диапазона.
        len: u32,
    },
    /// Превышен лимит (размер входа/выхода, глубина и т.п.).
    #[error("limit exceeded: {field}: {len} > {max}")]
    LimitExceeded {
        /// Имя лимита.
        field: &'static str,
        /// Фактическое значение.
        len: usize,
        /// Предел.
        max: usize,
    },
    /// Байткод контракта превышает лимит (24 КБ, ROADMAP Этап 1).
    #[error("code too large: {len} > {max}")]
    CodeTooLarge {
        /// Фактический размер байткода.
        len: usize,
        /// Лимит (`ufc_core::serialize::MAX_CODE_LEN`).
        max: usize,
    },
    /// Суммарный объём storage контракта в кадре превышает лимит 1 МиБ
    /// (ADR-0007, ROADMAP Этап 1).
    #[error("storage limit exceeded: {len} > {max}")]
    StorageLimitExceeded {
        /// Фактическое число байт, которые пытались записать.
        len: usize,
        /// Лимит (1 МиБ).
        max: usize,
    },
    /// Глубина стека вызовов достигла предела (1024, ADR-0007).
    #[error("call depth limit exceeded: {depth} >= {max}")]
    DepthLimitExceeded {
        /// Глубина вложенного вызова.
        depth: u32,
        /// Предел глубины.
        max: u32,
    },
    /// Gas исчерпан: `used` равен лимиту кадра, эффекты откатываются
    /// (ADR-0014, инвариант #12; P1-05/UFC-030).
    #[error("out of gas: used {used} of {limit}")]
    OutOfGas {
        /// Лимит gas кадра.
        limit: u64,
        /// Израсходованный gas (не превышает лимит).
        used: u64,
    },
    /// Типизированная ошибка среды исполнения.
    #[error(transparent)]
    Host(#[from] HostError),
    /// Честная typed-заглушка нереализованной функциональности (инвариант #29).
    #[error("not implemented: {feature} (issue {issue})")]
    NotImplemented {
        /// Название функциональности.
        feature: &'static str,
        /// Ссылка на задачу BACKLOG.
        issue: &'static str,
    },
}

/// Среда исполнения контракта (реализуется `ufc-node` / тестовым хостом).
///
/// VM не знает о `state`: все эффекты идут через этот трейт, что позволяет
/// подменить хранилище, не меняя рантайм (ARCHITECT §9.1).
pub trait Host {
    /// Текущий адрес контракта (для `emit_log`).
    fn contract_address(&self) -> [u8; 32];

    /// Контекст блока, видимый контракту.
    fn block_context(&self) -> &BlockContext;

    /// Чтение 32-байтового слота storage; `None`, если слот не задан.
    fn storage_read(&self, key: &[u8; 32]) -> Option<Vec<u8>>;

    /// Запись слота storage (только после проверки лимитов вызывающей стороной).
    fn storage_write(&mut self, key: [u8; 32], value: &[u8]) -> Result<(), HostError>;

    /// Испускание лога (попадёт в Receipt при успехе вызова).
    fn emit_log(&mut self, log: Log) -> Result<(), HostError>;

    /// Код контракта по адресу — для `call` / `delegatecall` / `staticcall`.
    fn code_at(&self, address: &[u8; 32]) -> Option<Vec<u8>>;

    /// Вложенный вызов; `kind` выбирает `call`/`delegatecall`/`staticcall`.
    fn call(&mut self, request: CallRequest) -> Result<CallOutcome, HostError>;
}

/// Точка входа в VM (реализуется `ufc-vm-wasm`).
///
/// `ufc-node` будет хранить `dyn Executor` и получать конкретную реализацию
/// через композицию, не импортируя `wasmi` (ARCHITECT §9.1).
pub trait Executor {
    /// Исполнить `code` с входом `input` в окружении `host`.
    fn execute(
        &self,
        host: &mut dyn Host,
        code: &[u8],
        input: &[u8],
        params: &ExecutionParams,
    ) -> Result<ExecutionOutcome, VmError>;

    /// Исполнить то же, что [`Executor::execute`], но сохранить фактический
    /// расход gas и при провале кадра (BF-11, P1-05/UFC-030, P1-08/UFC-034).
    ///
    /// Реализация по умолчанию возвращает `gas_used: 0`: fallback `0`
    /// допустим только для executor'ов, где расход действительно неизмерим
    /// (тестовые/кастомные хосты без metering). Metering-движки обязаны
    /// переопределить метод и отчитать израсходованный gas.
    fn execute_with_failure(
        &self,
        host: &mut dyn Host,
        code: &[u8],
        input: &[u8],
        params: &ExecutionParams,
    ) -> Result<ExecutionOutcome, VmFailure> {
        self.execute(host, code, input, params)
            .map_err(|error| VmFailure { error, gas_used: 0 })
    }
}
