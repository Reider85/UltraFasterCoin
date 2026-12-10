# ADR-0001: DAG-mempool в стиле Narwhal (Hashgraph отклонён)

- **Статус:** Accepted (design) — ключевая развилка Stage 2, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 2 (`crates/ufc-dag/`)
- **Связи:** ARCHITECT.md §1.2, §3.3; ADR-0002 (ordering поверх этого DAG);
  ROADMAP Этап 2; инварианты 3, 4

## Контекст

UFC нуждается в слое dissemination + availability транзакций, отделённом от
упорядочивания (Availability ≠ Ordering). Требования:

- гарантия: любая tx, попавшая в батч хотя бы одному честному валидатору,
  попадает в certified-блок (availability через кворум `2f+1`);
- высокая пропускная способность (горизонтальное масштабирование по раундам);
- низкий overhead bandwidth и предсказуемый GC;
- комитет `3f+1`, BLS12-381 сертификаты кворума.

Кандидаты: (а) DAG-мемполовый слой Narwhal-style (workers/primary, батчи,
сертификаты, DAG раундов); (б) Hashgraph (gossip-about-gossip, virtual
voting); (в) классический per-validator mempool с блочной передачей.

## Решение

Принять **Narwhal-style DAG-mempool** с двухролёчной структурой: каждый
валидатор запускает primary + N воркеров. Воркеры принимают tx от клиентов,
формируют батчи и disseminate их; primary собирает хэши батчей в `DagBlock`
текущего раунда, вкладывает сертификаты предыдущего раунда и собирает
BLS-подписи валидаторов в `Certificate` (агрегат `2f+1`). Сертификаты образуют
DAG раундов, который является единственным входом слоя ordering (ADR-0002).

Ключевые компоненты: `worker.rs`, `primary.rs`, `round_manager.rs` (счётчик
раундов, тайм-ауты пустых раундов, GC после коммита + 3 раунда),
`cert_store.rs` (content-addressed, LRU + RocksDB), `equivocation_guard.rs`
(двойной propose одного primary в раунде → slash-сигнал).

## Альтернативы

**Hashgraph (gossip-about-gossip + virtual voting) — отклонено.** Gossip
дублирует сертификатную логику bandwidth-ом: каждый узел распространяет
историю ссылок, а не только данные. Virtual voting переносит вычисление
кворума в валидацию, что усложняет GC (история нужна вечно) и не даёт явного
разделения availability/ordering. Стоимость верификации растёт с длиной
истории.

**Классический mempool + блочная передача — отклонено.** Нет разделения
dissemination и ordering: блок целиком зависит от одного лидера, latency и
bandwidth хуже, нет content-addressed availability, MEV-поверхность больше
(сильная власть лидера над содержимым блока).

## Последствия

Позитивные:
- availability гарантируется кворум-сертификатом независимо от ordering;
- пустые блоки легальны (тайм-аут раунда) — liveness при спаде трафика;
- bandwidth предсказуем: disseminate только батчи и сертификаты, история
  ссылок ограничена окном GC;
- leaderless-свойство межраундового упорядочивания снижает MEV-поверхность.

Негативные / риски:
- bandwidth-рост при больших батчах (mitigation: adaptive batch size,
  erasure-coded dissemination — research, не blocker);
- стоимость BLS-агрегации (mitigation: caching, batch verify — UFC-051);
- нужен отдельный слой ordering (ADR-0002) — двухкомпонентная сложность.

Нейтральные: слэшинг-сигналы из `equivocation_guard` исполняются только после
Stage 6 (staking/slashing) — до этого они логируются и накапливаются.
