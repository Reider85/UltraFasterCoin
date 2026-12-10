# ADR-0016: Storage — RocksDB с column families и versioned schema

- **Статус:** Accepted (design) — Stage 4, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 4 (`crates/ufc-storage/`)
- **Связи:** ARCHITECT.md §3.9; наследование Strangecoin (RocksDB); ADR-0003
  (шардовые CF), ADR-0017 (snapshots); ROADMAP Этап 4; инварианты 10, 13, 15

## Контекст

Узлу нужно хранить: beacon, DAG (batches, certs), shard state (K шардов),
blob'ы, каналы, rollup, транзакции, nonces, peer-данные, keystore. Требования:
across-restart consistency (crash-recovery kill -9), snapshot sync, pruning,
archival-режим. Кандидаты: RocksDB, sled/redb, PostgreSQL.

## Решение

**RocksDB, embedded, column families:**

- CF: `beacon`, `shard_0..K`, `dag`, `batches`, `certs`, `blobs`, `channels`,
  `rollup`, `transactions`, `nonces`, `meta`, `peers`, `mempool_cache`;
- `schema.rs`: `KeyPrefix` enum — единый источник кодировки ключей; versioning
  значений; `migrations.rs` — versioned миграции с dry-run;
- snapshot sync per beacon (+ per shard placeholder) — ADR-0017;
- pruning: state старше N эпох удаляется (EIP-4444 analog); archival-ноды
  держат всё;
- инварианты: генезис-валидация при старте (инв. 10), receipts неизменны
  (инв. 13), секреты не в DB (keystore — инв. 15);
- crash-recovery: последовательный flush всех CF по SIGTERM; kill -9 между
  commit и persist тестируется (UFC-073).

## Альтернативы

**sled / redb / custom LSM — отклонено.** Менее зрелые под много-CF-нагрузку
и батч-записи консенсусного масштаба; RocksDB проверен индустрией
(Ethereum-клиенты) и Strangecoin.

**PostgreSQL/внешняя СУБД — отклонено.** Дополнительный процесс и
эксплуатация для валидатора; транзакционная модель не нужна — узел сам
управляет порядком записей через финализированный DAG (единственный источник
истины, принцип 4 ARCHITECT).

**Много-файловая схема (файл на структуру) — отклонено.** Нет атомарности
между структурами, нет компакшена; crash-recovery становится ручным.

## Последствия

Позитивные:
- CF-изоляция shard/beacon/dag даёт независимые компакшены и точечные
  снапшоты;
- versioned schema + migrations позволяют hard fork'ам мигрировать state
  (UFIP-процесс, ADR-0012);
- проверенное наследование из Strangecoin/Ethereum-экосистемы.

Негативные / риски:
- RocksDB — тяжёлая C++-зависимость (mitigation: фиксация версии,
  cross-platform CI);
- write-amp при интенсивном DAG-потоке (mitigation: тюнинг компакшена,
  batched writes);
- миграции shard_0..K при resharding — операции с даунтаймом окна
  (mitigation: ADR-0022 протокол через beacon-чекпоинт).

Нейтральные: indexer (GraphQL) — отдельный процесс, не в валидаторной БД.
