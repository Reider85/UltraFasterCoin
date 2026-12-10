# ADR-0002: BFT-упорядочивание Bullshark (fallback Jolteon/HotStuff)

- **Статус:** Accepted (design) — ключевая развилка Stage 3, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 3 (`crates/ufc-bft/`)
- **Связи:** ARCHITECT.md §3.4; ADR-0001 (DAG-слой); ROADMAP Этап 3;
  инварианты 3, 5; `docs/spec/dag_consensus.tla`

## Контекст

Слой ADR-0001 выдаёт DAG сертификатов по раундам. Нужен детерминированный,
безопасный и живучий порядок certified-блоков с финальностью за минимальное
число раундов и стойкостью к асинхронным периодам (partial synchrony).
Требование инварианта 5: все честные валидаторы получают byte-identical
линейный лог `(round, commit_rule, dag_block_id)`.

Кандидаты: Bullshark (fast/slow path над DAG), Jolteon/HotStuff-only (линейная
цепь), Tusk (leaderless ordering).

## Решение

Принять **Bullshark**:

- **fast path:** лидер раунда `r+1` (VRF, пропорционально стейку) находится
  «над» `2f+1` сертификатами раунда `r` → упорядочивает все certified-блоки
  `r`, достижимые от лидера; финальность — 2 DAG-раунда;
- **slow path (асинхронные периоды):** если fast path невозможен, лидер `r+1`
  коммитится при `2f+1` сертификатах раунда `r+1`;
- порядок детерминирован: `(round, leader_rule, dag_block_id)`;
- `finality.rs` публикует `FinalizedEvent` в EventBus; light-client proof
  format — beacon headers + certificate;
- **fallback Jolteon/HotStuff** (линейный режим без DAG) — за feature flag,
  только для катастрофической деградации DAG-консенсуса (не основной режим).

Коммит-правило фиксируется в TLA+ до реализации (Stage 0 skeleton → Stage 3
TLC model-checking на малых моделях).

## Альтернативы

**Jolteon/HotStuff-only — отклонено как основной.** Линейная цепь голосований
лишает преимуществ DAG-мемпула ADR-0001: блоки упорядочиваются по одному,
latency выше, bandwidth сертификатного слоя используется не полностью. Оставлен
только как fallback-режим деградации.

**Tusk (полностью leaderless) — отклонено.** Сложнее в верификации и отладке;
финальность хуже детерминируется; VRF-лидеры дают предсказуемую нагрузку и
простую light-client логику. MEV-минимизация решается структурно: валидатор
не может переупорядочивать чужие сертификаты, лидер работает с уже
certified-блоками.

## Последствия

Позитивные:
- финальность ≤ 2 раундов (typ. < 1 сек на healthy сети);
- стойкость к асинхронным периодам через slow path;
- детерминированный порядок инвариантен между честными узлами (инвариант 5);
- VRF-ротация лидеров + whistleblower-аттестации против censorship (threat 4).

Негативные / риски:
- баг commit-rule критичен — mitigation: TLA+ до кода, differential fuzz между
  реализацией и reference-моделью (mini-interpreter, UFC-061);
- leader rotation атаки (mitigation: мониторинг stale/timeout rate);
- fallback-режим — вторая реализация commit-rule, которую тоже нужно
  тестировать (ограничена feature flag'ом, не участвует в happy path).

Нейтральные: выбор точного варианта fast/slow path (Bullshark-1 vs Jolteon
hybrid) — открытый вопрос ARCHITECT §12.1; финальная формулировка фиксируется
в ADR-0002 amendment при закрытии Stage 3.
