# ADR-0017: Snapshot sync + witness wire relay

- **Статус:** Accepted (design) — Stage 4, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 4 (`ufc-net/sync.rs`, `ufc-storage/snapshot.rs`)
- **Связи:** ARCHITECT.md §3.9, §4.5; наследование Strangecoin S4-res-P01/P02;
  ADR-0008 (witness v2), ADR-0016 (RocksDB); ROADMAP Этап 4; инвариант 10

## Контекст

Новый узел не должен прогонять всю историю транзакций, чтобы начать
валидацию (DAG-цепь финализирована, история не переигрывается — threat 7);
light-клиент должен верифицировать финальность без полного state. Кандидаты:
block-replay sync, snapshot sync, witness-based stateless sync.

## Решение

**Snapshot sync + witness wire relay (наследование S4-res-P01/P02).**

- **Snapshot sync:** новый узел скачивает RocksDB-snapshot beacon (+ per shard,
  если член комитета) на финальном чекпоинте, сверяет `EXPECTED_GENESIS_HASH`
  и агрегированный root чекпоинта, докачивает DAG-сертификаты после чекпоинта
  (UFC-059);
- **witness wire:** сообщения `GET_WITNESS/WITNESS` с capability negotiation —
  witness v2 (ADR-0008) передаётся по сети; light client верифицирует
  финальность по beacon headers + witness (инвариант 10-совместимо);
- HELLO-handshake: `network_id, capabilities, epoch, shard_membership` —
  маршрутизация шардовых потоков (только свои шарды + beacon всем);
- разрыв цикла net↔ordering: sync — отдельная фаза узла, не блокирует
  консенсус.

## Альтернативы

**Только block-replay sync — отклонено.** Время синхронизации растёт линейно
с историей; для шардированной цепи умножается на K; финализированная история
не требует переигрывания для доверия.

**Stateless sync (только witnesses, без локального state) — отклонено на v1.**
Валидатору нужен локальный state для исполнения; witness-only — режим
light-клиента, не валидатора.

**Доверенные snapshot-сервисы (как checkpoint-sync у Eth2) — отклонено как
единственный путь.** Snapshot сверяется криптографически против beacon
чекпоинта с нескольких пиров (cross-check tips ≥3 пиров, threat 1); доверенный
сервер не требуется протоколом.

## Последствия

Позитивные:
- синхронизация — минуты, а не дни; масштабируется с шардированием (per-shard
  snapshots);
- light-клиенты получают верифицируемую финальность по сети;
- capability negotiation позволяет эволюцию wire-формата без форков клиентов.

Негативные / риски:
- snapshot-доставка — bandwidth-тяжёлая (mitigation: erasure-кодирование,
  peer scoring, лимиты);
- witness-формат versioned — совместимость старых узлов (mitigation:
  golden-векторы, capability negotiation);
- malicious snapshot (mitigation: сверка против агрегированных roots beacon
  чекпоинта, повтор с других пиров).

Нейтральные: спецификация wire — в `docs/spec/wire_format.md` (UFC-166).
