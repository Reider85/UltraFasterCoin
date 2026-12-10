# ADR-0007: Смарт-контракты — WASM (wasmi) с единой семантикой L1/shard/rollup

- **Статус:** Accepted (design) — Stage 1, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 1 (`crates/ufc-vm-wasm/`)
- **Связи:** ARCHITECT.md §3.2, §3.7; наследование Strangecoin (WASM/wasmi);
  ADR-0004 (общая VM-семантика с zkVM), ADR-0014/0015; ROADMAP Этап 1;
  инвариант 1 (детерминизм)

## Контекст

Нужна среда исполнения смарт-контрактов: детерминированная, с gas-метрингом,
совместимая с zkVM-исполнением (ADR-0004) и с богатой Rust-экосистемой для
агентов. Кандидаты: WASM/wasmi, EVM (совместимость), RISC-V как ISA L1,
Move-семантика.

## Решение

**WASM как контрактный формат, wasmi как референс-рантайм L1.**

- `ufc-vm-wasm`: wasmi runtime + host functions (secp256k1_verify,
  bls_verify, blake3, keccak, storage_read/write, call/delegatecall/
  staticcall, block_context, gas_left, emit_log);
- precompiles — ADR-0015; gas metering — ADR-0014;
- limits: code 24KB, storage 1MB per contract, call depth 1024;
- reentrancy guard, checked arithmetic, gas metering — защита от
  reentrancy/overflow (threat 20);
- JSON ABI с заделом на WIT (component model);
- **та же семантика исполнения на L1, в шардах и в zk-rollup** — это
  обязательное свойство: differential testing wasmi vs wasmtime (Stage 1) и
  zkVM vs wasmi (Stage 8) обязаны давать identical result;
- никакого wall-clock, энтропии и недетерминизма в host functions
  (аксиома 1 ARCHITECT §1).

## Альтернативы

**EVM (как у Ethereum) — отклонено.** Максимальная совместимость контрактов,
но: недетерминизм в углах спецификации, устаревшая модель gas, худшая
ZK-совместимость и худшая безопасность Rust-инструментария. eth_*-совместимость
достигается на уровне JSON-RPC (не байткода), чего достаточно для MetaMask.

**RISC-V как L1 ISA (а не только zkVM) — отклонено.** RISC-V-гаджеты в zk
зрелее, но как L1-ISA не дают контрактного портабельного формата с богатой
экосистемой (WASM — стандарт блокчейнов: Polkadot, Near, CosmWasm); контракт
на RISC-V труднее sandboxировать.

**Move-семантика — отклонено.** Сильная модель ресурсов, но малая экосистема,
и портирование проверенных Rust-решений Strangecoin было бы полным переписыванием.

## Последствия

Позитивные:
- единственный рантайм для всех уровней исполнения — дешёвое дифференциальное
  тестирование и единый ABI;
- wasmi — интерпретатор без JIT-рисков, хорошо встроен в Rust-процесс узла;
- богатая экосистема Rust для агент-контрактов (наследование Strangecoin).

Негативные / риски:
- интерпретатор медленнее JIT — если throughput потребует, wasmtime-режим
  добавляется отдельным UFIP (differential harness уже обязателен);
- gas-модель instruction counting требует калибровки весов host functions
  (ADR-0014);
- WASM-спека шире необходимого — подмножество фиксируется валидатором
  импортов.

Нейтральные: смена VM — consensus-изменение через UFIP + activation epoch.
