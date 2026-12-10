# ADR-0021: Cross-shard receipt протокол — exactly-once через счётчики beacon

- **Статус:** Accepted (design) — Stage 7, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 7 (`ufc-core/shard-rules.rs`, `ufc-shard/`)
- **Связи:** ARCHITECT.md §3.6, §4.2; ADR-0003 (фаза A/B); ROADMAP Этап 7;
  инварианты 6, 7; threats 9, 10

## Контекст

Cross-shard транзакция в фазе A (ADR-0003) разбивается на локальное
исполнение в шардe-источнике и эффект в шардe-получателе. Критичные
свойства: ровно-однократное исполнение (инвариант 7), отсутствие
deadlock/starvation (threat 9), защита от replay/duplication (threat 10),
верифицируемость light-клиентом. Кандидаты: async receipts с счётчиками,
2-phase commit (lock), optimistic execution.

## Решение

**2-phase receipts, адресация через счётчики в beacon.**

1. tx адресуется в shard S → S исполняет локальный эффект и порождает
   `Receipt{dst, payload, receipt_id}` для каждого внешнего шарда;
2. шард S включает receipts_root в свой блок → beacon фиксирует
   `state_roots[S]` и счётчики потока receipts (инвариант 6);
3. target-шард B выбирает receipts из beacon/DAG, включает в свой блок и
   исполняет; confirmation (done_count) пишется в beacon;
4. **exactly-once:** `receipt_id` per (src_shard, dst_shard) монотонен;
   повторная доставка одного id отвергается (инвариант 7);
5. **анти-starvation:** валидаторы шарда B обязаны включать pending receipts
   до совпадения счётчиков; лимит глубины receipt-цепочек (A→B→C→...)
   защищает от каскадных deadlock'ов (threat 9);
6. light client читает статус по beacon: `state_roots` + receipt counters
   без опроса шардов.

## Альтернативы

**2-phase commit с lock-фазой — отклонено.** Замки между шардами
останавливают оба шарда при сбое одной стороны; liveness деградирует; это
модель, от которой фаза B уходит сознательно (ADR-0003).

**Optimistic cross-shard execution (исполнять до подтверждения, откатывать
при конфликте) — отклонено для фазы A.** Откаты нарушают финальность и
упрощают double-spend через гонку shard'ов; допускается только в фазе B
через confirmation certificates (там конфликты предотвращаются, а не
откатываются).

**Межшардовый messaging через отдельный relay-сеть — отклонено.** Доверенная
надстройка; receipts обязаны быть консенсусными данными (DAG/beacon), чтобы
верификация не зависела от внешней инфраструктуры.

## Последствия

Позитивные:
- exactly-once верифицируем локально по счётчикам beacon (property test
  UFC-124 с дублированием/потерей);
- light-клиенты видят статус cross-shard без доверия к шардам;
- простая спецификация (`shard_spec.md`) и TLA+ модель receipts.

Негативные / риски:
- двойная задержка финальности cross-shard tx (источник → beacon → target)
  (mitigation: batching receipts, optimistic co-location горячих пар — UFIP);
- лимит глубины цепочек ограничивает композицию (mitigation: параметр UFIP,
  пересмотр по данным);
- счётчики в beacon — новая консенсусная структура (mitigation: инвариант 6
  в чек-листе каждого PR).

Нейтральные: фаза B заменяет 2-phase ожидание на confirmation certificates,
сохраняя receipt-идентификацию (id-пространство совместимо).
