# ADR-0019: Fee market — EIP-1559-аналог per shard + multidimensional fees v1

- **Статус:** Accepted (design) — Stage 6 (фаза 1: фикс. fee — Stage 1)
- **Дата:** 2026-12-10
- **Реализация:** Stage 1 (`ufc-core/economics.rs` фаза 0), Stage 6 (полная
  модель)
- **Связи:** ARCHITECT.md §3.15, §7.2; ADR-0003 (per-shard), ADR-0004 (blob
  DA-fee), ADR-0014 (gas); ROADMAP Этап 1/6; инвариант 12

## Контекст

Фе должны (а) предотвращать спам (threat 18), (б) регулировать загрузку блока,
(в) поддерживать security budget валидаторов (tail emission + fees, ADR-0018).
Шардированная цепь добавляет измерение: каждый шард имеет свою нагрузку; blob-
транзакции (rollup DA) имеют другую экономику, чем compute. Кандидаты:
фиксированный fee, чистый аукцион, EIP-1559-аналог, multidim fees.

## Решение

**Поэтапный fee market.**

- **Фаза 0 (Stage 1, до шардов):** фиксированный block gas limit +
  `min_relay_fee` — простота до появления шардов;
- **Фаза 1 (Stage 6): EIP-1559-аналог per shard:** `base_fee` корректируется
  по `gas_used/target` шарда; инвариант `fee_burned + fee_to_validator =
  total_fees`; beacon-транзакции (checkpoint, receipts root) — фикс fee;
- **multidimensional fees v1 (Stage 6/8):** compute-gas + data-gas (blobs) —
  два независимых маркета; blob-тарификация по размеру (ADR-0004);
- fee burned частично (deflationary-компонент) — параметр UFIP.

## Альтернативы

**Чистый аукцион (first-price) — отклонено.** Непредсказуемость fee для
агентов — micropayments требуют предсказуемости; overbidding-войны.

**Только фиксированный fee навсегда — отклонено.** Не регулирует загрузку
шардов: при перегрузке одного шарда нет механизма выталкивания спроса в
другие шарды/rollup.

**Полный multidim (N измерений: state, memory) сразу — отклонено.**
Калибровка нескольких маркетов без данных нагрузки — спекуляция; v1
(compute+data) покрывает реальные два ресурса, расширение — отдельный UFIP
по данным benchmarks.

## Последствия

Позитивные:
- предсказуемая base_fee — критично для agent-экономики (estimateTaskCost);
- per-shard base_fee балансирует нагрузку между шардами;
- DA-fee стимулирует вынос объёма в rollup (экономика §7.5 ARCHITECT).

Негативные / риски:
- резонанс base_fee между шардами (mitigation: независимые кривые, мониторинг);
- fee burn снижает доход валидаторов (mitigation: tail emission 0.6%/год —
  базовый security budget, параметр burn — UFIP);
- blob-market злоупотребление дешёвыми данными (mitigation: data-fee отдельно
  от compute-fee, min price floor).

Нейтральные: base_fee/лимиты — consensus-параметры, изменение через UFIP +
activation epoch (инвариант 22).
