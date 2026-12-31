# ADR-0014: Gas metering — instruction counting + host weights

- **Статус:** Accepted (design) — Stage 1, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 1 (`ufc-vm-wasm/gas.rs`)
- **Связи:** ARCHITECT.md §3.2; ADR-0007 (wasmi), ADR-0019 (fee market);
  ROADMAP Этап 1; инварианты 12, 13

## Контекст

Нужен детерминированный, устойчивый к DoS учет стоимости исполнения
контрактов: WASM-код исполняется на L1, в шардах и (в будущем) в zkVM —
метринг обязан быть одинаковым во всех средах. Кандидаты: instruction counting
(на уровне WASM-инструкций), ERC-51-style pre-charged blocks, purely
host-weighted.

## Решение

**Instruction counting + host weights.**

- каждая WASM-инструкция имеет фикс. вес; счётчик уменьшается перед исполнением
  (детерминизм: не зависит от скорости железа);
- host functions тарифицируются отдельно фиксированными весами
  (`gas_weights.rs`, versioned); storage_read/write, crypto-verify, emit_log
  — самые дорогие;
- charges списываются заранее (pre-charge) для host calls с динамической
  частью (размер входа);
- лимиты контекста: code 24KB, storage 1MB, depth 1024; исчерпание gas →
  typed trap, состояние отката (revert) без частичных эффектов;
- golden-векторы: известные контракты → фикс. gas-числа в тестах; изменение
  весов — consensus-изменение (UFIP).

## Альтернативы

**Only host-weighted (без instruction counting) — отклонено.** Позволяет
программам с плотными вычислительными циклами исполняться почти бесплатно:
DoS-вектор; инвариант 12 требует per-block gas limit, который бессмыслен без
инструкционного метринга.

**Wasmtime fuel / ready-made metering — отклонено.** Привязывает модель gas к
стороннему runtime, чьи версии меняют семантику; wasmi как референс (ADR-0007)
позволяет держать метринг полностью своим и верифицируемым.

**Time-based метринг (как реальный EVM на клиентах) — отклонено.**
Недетерминизм: разные машины дают разные результаты — нарушает аксиому 1.

## Последствия

Позитивные:
- полный детерминизм: gas — чистая функция от (code, input, state);
- переносимость в zkVM: те же веса доказуемы в proof-системе;
- простая калибровка: weights — данные, а не код.

Негативные / риски:
- калибровка весов относительно реальной стоимости — непрерывная работа
  (mitigation: benchmarks, regression gate UFC-169);
- изменение весов — hard fork для контрактов, исчерпавших лимит иначе
  (mitigation: активация через activation epoch, запас gas);
- pre-charge динамических host calls может переоценивать стоимость.

Нейтральные: per-shard gas limit и EIP-1559-поверх метринга — ADR-0019.

## Amendment 1 (2026-12-31, Stage 1 / BF-16)

- **Статус:** Accepted (уточнение реализации, решение не меняется)
- **Связь:** BF-16 (`analytics/BUGFIXES-stage1.md`), чек #6
  `analytics/stage1_dod_audit.md`; реализация —
  `crates/ufc-vm-wasm/src/{gas.rs,gas_weights.rs,executor.rs,precompiles.rs}`.
- **Мотивация:** раздел «Альтернативы» отклоняет привязку модели gas к версиям
  стороннего runtime; при этом Stage 1 (P1-05/UFC-030) использует встроенный
  fuel-счётчик `wasmi`. Amendment снимает противоречие, не переписывая принятый
  ADR задним числом.

**Normative-источник инструкционных весов — fuel-счётчик `wasmi 2.0.6`**
(`Config::consume_fuel(true)`), с конверсией `FUEL_PER_GAS = 1` (1 fuel = 1 gas).
Запрет на «ready-made metering» относится к нефиксированной версии рантайма:
допустимо использовать fuel wasmi только при жёстко закреплённой версии и
фиксированной таблице весов, описанной ниже. Замена счётчика на собственный
или обновление `wasmi` могут изменить семантику инструкционных весов и
требуют ревью как consensus-изменение (UFIP + activation epoch,
ADR-0012/0020); до вступления изменений в консенсус они недопустимы.

**Веса host functions (`GAS_WEIGHTS_VERSION = 1`, `gas_weights.rs`),
списываемые ДО операции:**

| Host function | Gas |
|---|---:|
| `ufc.secp256k1_verify` | 1 000 |
| `ufc.bls_verify` | 1 500 |
| `ufc.blake3`, `ufc.keccak` | 30 |
| `ufc.storage_read` | 100 |
| `ufc.storage_write` | 200 |
| `ufc.call`, `ufc.delegatecall`, `ufc.staticcall` | 700 |
| `ufc.block_context` | 10 |
| `ufc.gas_left` | 2 |
| `ufc.emit_log` | 50 |
| `ufc.precompile_call` (базовый вес диспетчеризации) | 10 |

Веса прекомпайлов `0x01..0x06` (`precompiles.rs`, в порядке `PRECOMPILE_IDS`,
добавляются к базовому весу `ufc.precompile_call`): `[3 000, 60, 30, 30,
1 500, 1 000]`. Форматы входа/выхода прекомпайлов и лимиты агрегации/modexp
остаются на ревью по ADR-0015.

**Инварианты метринга:** `gas_to_fuel` — checked-умножение, `fuel_to_gas` —
деление; при `FUEL_PER_GAS = 1` преобразование точное, без округления;
списание host-весов идёт до выполнения операции; лимит вложенного кадра
(EIP-150, `nested_limit`) резервируется авансом до `Host::call`, а
неиспользованная часть возвращается после возврата (BF-19; при `OutOfGas` во
вложенном кадре резерв не возвращается); при нехватке топлива выставляется
типизированный `VmError::OutOfGas` и кадр откатывается без частичных эффектов;
`gas_left` возвращает реальный остаток; `gas_used` —
детерминированная функция от `(code, input, state)` и версии весов. Предел gas
блока фазы 0 —
`BLOCK_GAS_LIMIT = 30_000_000` (`ufc-core/src/economics.rs`, ADR-0019),
`check_block_gas` отклоняет `gas_limit > BLOCK_GAS_LIMIT`.

**Consensus-стабильность:** конкретные значения `FUEL_PER_GAS`, таблица весов
host functions и веса прекомпайлов объявляются normative для Stage 1 и
защищены golden-вектором `crates/ufc-vm-wasm/tests/golden/gas.json` и
proptest-ом детерминизма `gas_used`. Любая их правка, как и обновление версии
`wasmi`, — consensus-изменение (UFIP + activation epoch, инвариант 22).
Калибровка весов относительно реальной стоимости (benchmarks, регрессионный
gate UFC-169) остаётся открытой работой и не отменяет фиксацию текущих весов.
