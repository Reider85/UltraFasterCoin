# ADR-0012: Governance — UFIP + activation epoch

- **Статус:** Accepted (design) — Stage 0 (формат), Stage 6 (on-chain signaling)
- **Дата:** 2026-12-10
- **Реализация:** Stage 0 (`ufc-core/governance.rs`), Stage 6 (signaling)
- **Связи:** ARCHITECT.md §3.16, §8; наследование Strangecoin §8 (UFIP по
  образцу SCIP); ROADMAP Этап 0/6; инвариант 22; ADR-0020 (signaling)

## Контекст

После genesis freeze (Stage 0) любые изменения правил консенсуса должны
проходить предсказуемый, верифицируемый процесс с координированной активацией
по всей шардированной цепи. Проблема высот: шардированная цепь не имеет
единого «height» — нумеруются глобально эпохи. Кандидаты: soft fork политика,
высотные активации, governance-контракт с голосованием токенов.

## Решение

**UFIP (UltraFasterCoin Improvement Proposal) + activation epoch.**

- Формат UFIP наследует SCIP (Strangecoin): Idea → Draft → Review → On-chain
  signaling → Activation threshold → Activation epoch → Finalized;
- on-chain signaling: BLS-аттестация UFIP-hash валидаторами в DAG-блоках
  (детали — ADR-0020); threshold ≥75% стейка за 2 эпохи → activation epoch
  фиксируется;
- все beacon-блоки содержат `consensus_version` (инвариант 22); узел
  отказывается валидировать чужую версию — форк виден мгновенно;
- **hard fork предпочтительнее soft fork** (наследование §8.3 Strangecoin):
  явная координация вместо перегрузки правил валидности;
- перечень изменений, требующих UFIP: число шардов K, включение фазы B
  (Cerberus), параметры rollup-моста, threshold encryption, смена curve/VM,
  размер комитета, slashing-таблица, state expiry.

## Альтернативы

**Активация по высоте блока — отклонено.** В шардированной цепи высота
не глобальна (beacon и шарды идут в разных темпах); epoch — единственная
координата, одинаково видимая всем подсистемам и light-клиентам.

**On-chain governance-контракт с голосованием токенов — отклонено на старте.**
Вводит контрактивную атаку (vote buying), отдает консенсус программе вместо
валидаторов, и требует зрелого AA-слоя на Stage 0, которого нет. BLS-аттестация
валидаторами — честный сигнал с прямой skin-in-the-game (slash за fork-signing).

**Soft fork политика (ужесточение правил без координации) — отклонено.**
Скрытые soft fork'ы фрагментируют сеть молча; hard fork с публичным UFIP и
activation epoch координирует всех явно.

## Последствия

Позитивные:
- предсказуемая координация апгрейдов во всей шардированной системе;
- `consensus_version` в beacon даёт мгновенную детектируемость несовместимости;
- наследованный формат SCIP уже проверен в Strangecoin.

Негативные / риски:
- 75%-порог за 2 эпохи даёт крупным валидаторам вес (mitigation: max stake 5%
  per validator, инвариант 21);
- hard fork'ы требуют миграций state (mitigation: versioned schema,
  ADR-0016, shadow-net rehearsal — Stage 9).

Нейтральные: Stage 0 реализует только `consensus_version`, activation epoch
механизм и UFIP struct; on-chain signaling — Stage 6 (ADR-0020).
