# ADR-0004: zk-rollup на zkVM с DA через Narwhal-сертификаты

- **Статус:** Accepted (design) — ключевая развилка Stage 8, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 8 (`crates/ufc-rollup/`, `tools/prover/`)
- **Связи:** ARCHITECT.md §3.7; ADR-0001 (DA через сертификаты), ADR-0007
  (VM-семантика), ADR-0008 (SMT/witness); ROADMAP Этап 8; инварианты 17, 18

## Контекст

Масштаб сверх L1 нужен прежде всего для agent-to-agent ACP-расчётов, где
критичны скорость вывода средств и низкая задержка расчёта. Кандидаты:
zk-rollup (validity proofs), optimistic rollup (fraud proofs, challenge-
окна), plasma/validium (off-chain DA). Дополнительно нужно решить: где
проживает zkVM (какая ISA), как обеспечивается data availability, как
секвенируются rollup-батчи.

## Решение

**zk-rollup на zkVM с общей WASM-семантикой и DA через DAG-сертификаты.**

- **Исполнение:** та же WASM-семантика, что на L1 (ADR-0007); zkVM
  RISC-V-based prover (класс SP1/RISC Zero) доказывает корректное исполнение
  `RollupBatch`; L1-контракт (precompile + WASM bridge) верифицирует proof —
  инвариант 17: исполнение батча доказано validity proof до изменения
  L1-моста.
- **DA:** данные rollup-батчей публикуются как `blob`-транзакции в Narwhal-
  слой; доступность через сертификат кворума `2f+1` («blobs as first-class») —
  инвариант 18. Тарификация blob'ов — отдельный data-fee market
  (multidimensional fees v1: compute + data, ADR-0019).
- **Секвенирование v1:** одиночный секвенсор (own risk) с обязательной
  публикацией ordering-обязательства (commitment) в DAG до исполнения;
  нарушение → slash. Anti-censoring: forced-inclusion exit hatch через L1.
- **Секвенирование v2:** shared sequencing через DAG-сертификаты
  (rollup-транзакции включаются в DAG как blob-транзакции) — отдельный UFIP.
- **Мост:** deposit мгновенно (`BridgeDeposit`), вывод — по proof
  (`BridgeWithdraw`); challenge-окон нет.

## Альтернативы

**Optimistic rollup — отклонено.** 7-дневные challenge-окна вывода
конфликтуют с agent-micropayments-сценарием: агентский расчёт должен
завершаться в секундах, а не неделях. Также optimistic-модель переносит
безопасность на watchers (liveness-зависимость).

**Validium / off-chain DA — отклонено.** Availability без `2f+1` сертификата
нарушает инвариант 18; оператор DA становится доверенной стороной. Нарушает
аксиому «вся валидность выводится из финализированного DAG».

**zkVM с WASM-native ISA (доказывать wasmi-исполнение напрямую) — отложено.**
WASM-гаджеты дороже и хуже аудированы, чем RISC-V-стек (SP1-класс);
продолжение наблюдения: если RISC-V-мост WASM→zkVM даст неприемлемый overhead,
вопрос переоткрывается (open question ARCHITECT §12.3).

## Последствия

Позитивные:
- вывод средств по proof без challenge-окон — совместимо с micropayments;
- одна VM-семантика на L1, в шардах и в rollup — дифференциальное
  тестирование zkVM vs wasmi (same result) дёшево;
- DA наследует безопасность консенсуса, отдельный DA-комитет не нужен;
- DA-fee стимулирует вынос объёма из L1 (экономика ARCHITECT §7.5).

Негативные / риски:
- cost/latency доказательств (mitigation: инкрементальные proofs, batching,
  prover marketplace — research);
- prover unavailable — DoS (mitigation: forced-inclusion queue + несколько
  независимых provers + fallback на L1-исполнение батча);
- секвенсор v1 — центральная точка censoring (mitigation: ordering-
  обязательство + slash + forced inclusion; v2 закрывает полностью).

Нейтральные: параметры rollup-моста и включение shared sequencing v2 —
consensus-изменения, UFIP + activation epoch (инвариант 22).
