//! `WasmExecutor` — реализация [`Executor`] на wasmi (ADR-0007).
//!
//! Загрузка байткода → валидация → линковка host functions → инстанциация →
//! вызов entry-функции. Эффекты кадра буферизуются и коммитятся только при
//! успехе, что даёт корректный revert-путь (ADR-0014, инвариант #13).

use ufc_core::{
    serialize::{RECEIPT_STATUS_FAILURE, RECEIPT_STATUS_SUCCESS},
    vm_traits::{ExecutionOutcome, ExecutionParams, Executor, Host, VmError, VmFailure},
};
use wasmi::{Config, Engine, Extern, Instance, Linker, Module, Store, TypedFunc};

use crate::{
    abi::{HostCtx, MAX_HOST_BUFFER},
    error::into_vm_error,
    gas::{fuel_to_gas, gas_to_fuel},
    host,
    limits::{self, MAX_CODE_LEN},
};

/// TODO(ADR-0007 amendment): смещение входных данных в linear memory контракта.
pub const INPUT_PTR: u32 = 0;

/// TODO(ADR-0007 amendment): входные данные передаются как `(ptr, len)`;
/// entry-функция возвращает `RECEIPT_STATUS_SUCCESS`/`FAILURE` как `i32`.
pub type EntryFunc = TypedFunc<(i32, i32), i32>;

/// Исполнитель контрактов; не знает о `state` и о конкретном хосте.
#[derive(Debug, Clone)]
pub struct WasmExecutor {
    engine: Engine,
}

impl Default for WasmExecutor {
    fn default() -> Self {
        Self::new()
    }
}

impl WasmExecutor {
    /// Создаёт движок с жёстко зафиксированной детерминированной конфигурацией.
    pub fn new() -> Self {
        let mut config = Config::default();
        config.floats(false);
        config.wasm_multi_memory(false);
        config.wasm_tail_call(false);
        config.wasm_reference_types(false);
        config.allow_start_fn(false);
        config.consume_fuel(true);
        Self {
            engine: Engine::new(&config),
        }
    }

    fn instantiate<'a>(
        &self,
        code: &[u8],
        host: &'a mut dyn Host,
        static_context: bool,
        gas_limit: u64,
        call_depth: u32,
    ) -> Result<(Store<HostCtx<'a>>, Instance, EntryFunc), VmError> {
        let module = Module::new(&self.engine, code)
            .map_err(|error| VmError::InvalidBytecode(error.to_string()))?;
        let mut linker = Linker::<HostCtx<'a>>::new(&self.engine);
        host::register(&mut linker)?;
        let context = HostCtx::new(host, static_context, gas_limit, call_depth);
        let mut store = Store::new(&self.engine, context);
        let instance = linker
            .instantiate_and_start(&mut store, &module)
            .map_err(|error| VmError::Instantiation(error.to_string()))?;
        let entry_name = "invoke";
        let entry = instance
            .get_export(&store, entry_name)
            .and_then(Extern::into_func)
            .ok_or_else(|| VmError::MissingImport {
                module: "contract".to_string(),
                name: entry_name.to_string(),
            })?;
        Self::contract_memory(&store, &instance)?;
        let typed: EntryFunc = entry
            .typed(&store)
            .map_err(|error| VmError::Instantiation(error.to_string()))?;
        Ok((store, instance, typed))
    }

    fn contract_memory(
        store: &Store<HostCtx<'_>>,
        instance: &Instance,
    ) -> Result<wasmi::Memory, VmError> {
        instance
            .get_export(store, "memory")
            .and_then(Extern::into_memory)
            .ok_or_else(|| VmError::MissingImport {
                module: "contract".to_string(),
                name: "memory".to_string(),
            })
    }
}

impl Executor for WasmExecutor {
    fn execute(
        &self,
        host: &mut dyn Host,
        code: &[u8],
        input: &[u8],
        params: &ExecutionParams,
    ) -> Result<ExecutionOutcome, VmError> {
        self.execute_with_failure(host, code, input, params)
            .map_err(|failure| failure.error)
    }

    fn execute_with_failure(
        &self,
        host: &mut dyn Host,
        code: &[u8],
        input: &[u8],
        params: &ExecutionParams,
    ) -> Result<ExecutionOutcome, VmFailure> {
        if code.len() > MAX_CODE_LEN {
            return Err(VmFailure::from(VmError::CodeTooLarge {
                len: code.len(),
                max: MAX_CODE_LEN,
            }));
        }
        if params.call_depth >= limits::MAX_CALL_DEPTH {
            return Err(VmFailure::from(VmError::DepthLimitExceeded {
                depth: params.call_depth,
                max: limits::MAX_CALL_DEPTH,
            }));
        }
        if input.len() > MAX_HOST_BUFFER {
            return Err(VmFailure::from(VmError::LimitExceeded {
                field: "input",
                len: input.len(),
                max: MAX_HOST_BUFFER,
            }));
        }
        if params.entry != "invoke" {
            return Err(VmFailure::from(VmError::NotImplemented {
                feature: "custom entry function",
                issue: "UFC-028",
            }));
        }

        let (mut store, instance, entry) = self.instantiate(
            code,
            host,
            params.static_context,
            params.gas_limit,
            params.call_depth,
        )?;
        let memory = Self::contract_memory(&store, &instance)?;
        memory
            .write(&mut store, INPUT_PTR as usize, input)
            .map_err(|_| VmError::MemoryBounds {
                ptr: INPUT_PTR,
                len: u32::try_from(input.len()).unwrap_or(u32::MAX),
            })?;

        let initial_fuel = gas_to_fuel(params.gas_limit).ok_or(VmError::OutOfGas {
            limit: params.gas_limit,
            used: params.gas_limit,
        })?;
        store
            .set_fuel(initial_fuel)
            .map_err(|error| VmError::Invoke {
                function: "set_fuel".to_string(),
                reason: error.to_string(),
            })?;

        let call_result = entry.call(
            &mut store,
            (
                i32::try_from(INPUT_PTR).unwrap_or(i32::MAX),
                i32::try_from(input.len()).unwrap_or(i32::MAX),
            ),
        );
        // BF-11: расход кадра измеряется по remaining fuel до разрушения store
        // и пробрасывается для любого провала (trap, revert, лимиты, host error).
        let gas_used = params
            .gas_limit
            .saturating_sub(fuel_to_gas(store.get_fuel().unwrap_or(0)));
        let context = store.into_data();
        let failure = |error: VmError| VmFailure {
            gas_used: match &error {
                VmError::OutOfGas { used, .. } => (*used).min(params.gas_limit),
                _ => gas_used,
            },
            error,
        };
        if let Some(error) = context.error {
            return Err(failure(error));
        }
        let status = call_result.map_err(|error| {
            if error.as_trap_code() == Some(wasmi::TrapCode::OutOfFuel) {
                failure(VmError::OutOfGas {
                    limit: params.gas_limit,
                    used: gas_used,
                })
            } else {
                failure(into_vm_error(&params.entry, error))
            }
        })?;
        match status {
            s if s == i32::from(RECEIPT_STATUS_SUCCESS) => {
                let logs = context.commit().map_err(failure)?;
                Ok(ExecutionOutcome {
                    status: RECEIPT_STATUS_SUCCESS,
                    output: Vec::new(),
                    logs,
                    gas_used,
                })
            }
            s if s == i32::from(RECEIPT_STATUS_FAILURE) => Err(failure(VmError::ContractRevert)),
            other => Err(failure(VmError::InvalidInput {
                function: "invoke",
                reason: if other > 0 {
                    "unknown positive status"
                } else {
                    "unknown negative status"
                },
            })),
        }
    }
}
