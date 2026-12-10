# ADR-0009: P2P — собственный стек поверх TCP + Noise XX

- **Статус:** Accepted (design) — Stage 0 (решение), Stage 2 (код)
- **Дата:** 2026-12-10
- **Реализация:** Stage 2 (`crates/ufc-net/`)
- **Связи:** ARCHITECT.md §3.11; наследование Strangecoin Stage 2, ADR-0022
  (peer scoring); ROADMAP Этап 0/2; инварианты 8, 9

## Контекст

Нужен транспорт для: DAG-сообщений (batch/block/vote/cert), sharding-сообщений
(receipt/confirmation), gossip, sync (snapshot/witness), ACP-relay. Требования:
forward secrecy, защита от MITM, проверка длины сообщения до аллокации
(инвариант 8), rate limiting per peer per message-type (инвариант 9), peer
scoring. Кандидаты: libp2p, собственный стек TCP+Noise, QUIC.

## Решение

**Собственный стек поверх TCP + Noise XX (snow), length-prefixed framing.**

- Noise XX: ephemeral keys, forward secrecy, mutual auth (threat 22);
- framing: длина проверяется до аллокации, MAX_MESSAGE_SIZE — инвариант 8;
- message families: `DAG_*`, `SHARD_*`, `GOSSIP` (inv/addr), `SYNC`
  (headers/snapshot/witness), `ACP_*` (relay);
- peer scoring (наследование Strangecoin ADR-0022) + per-type rate limiting →
  penalty/ban (инвариант 9);
- discovery: hard-coded seed nodes + addr gossip; min 8 outgoing connections;
  DNSSEC + ban list (threat 19);
- шард-маршрутизация: валидатор подписывается только на шарды, где он в
  комитете; beacon-поток — всем.

## Альтернативы

**libp2p — отклонено.** Тяжёлая зависимость с частыми breaking-изменениями,
тащит стек протоколов, из которого нужно 20%. Strangecoin уже проверил
собственный стек в Stage 2 — перенос дешевле и предсказуемее, чем интеграция.

**QUIC — отклонено на v1.** Дает multiplexing и 0-RTT, но добавляет
userspace-UDP-стек и усложняет NAT/firewall-истории для операторов валидаторов;
TCP+Noise проще в эксплуатации. Переоценка — не раньше Stage 7 (нагрузка
шардовых потоков).

**gRPC поверх TCP — отклонено.** HTTP/2-стек и protobuf-схемы избыточны для
консенсусного трафика; кодеки и так свои (golden-векторы, канонические байты).

## Последствия

Позитивные:
- полный контроль над framing/лимитами — прямое выполнение инвариантов 8–9;
- audited примитивы (`snow` для Noise) без тяжёлых зависимостей;
- проверенное наследование: Strangecoin Stage 2 уже решил те же задачи.

Негативные / риски:
- собственный стек = собственные баги (mitigation: fuzz framing, golden-
  векторы кодеков, integration-тесты partition);
- нет ready-инструментов экосистемы libp2p (dht, nat-traversal) —
  компенсируется seed-нодами и addr gossip;
- QUIC-миграция в будущем потребует dual-stack периода.

Нейтральные: ACP wire-сообщения идут поверх этого же транспорта; relay через
RPC — альтернативный канал для агентов без P2P-доступа.
