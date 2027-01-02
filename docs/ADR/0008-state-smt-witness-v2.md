# ADR-0008: State — Sparse Merkle Tree + witness v2 (Verkle — SCIP-gated research)

- **Статус:** Accepted (design) — Stage 1, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 1 (`ufc-core/state.rs`), Stage 4 (witness wire)
- **Связи:** ARCHITECT.md §3.9 (witness), §3.2; наследование Strangecoin
  S4-res-P03; ADR-0006 (blake3), ADR-0017 (witness wire); ROADMAP Этап 1/4;
  инварианты 1, 13

## Контекст

Нужно состояние: (а) с верификацией light-клиентами (witness по каждому
шарду); (б) ZK-friendly (rollup-трекинг, ADR-0004); (в) готовое к
statelessness-будущему (shard-валидация witnesses, ARCHITECT §3.6). Кандидаты:
Sparse Merkle Tree (SMT), MPT (Ethereum), Verkle trees.

## Решение

**Sparse Merkle Tree + witness v2, хэширование blake3 (ZK-friendly набор).**

- `ufc-core/state.rs`: SMT, `apply_block/unapply_block` — чистые функции;
  инвариант: `state.root_after(block) == block.state_root` (инвариант 1);
- witness v2: `prove_storage/verify_storage_proof`, code preimages
  (`blake3(code) == code_hash`); stateless verify (`verify_block_stateless`)
  тестируется light-клиентом уже на Stage 1;
- по каждому шарду — своё дерево; beacon содержит агрегат корней (ADR-0003);
- witness-репликация по сети — ADR-0017 (Stage 4);
- **Verkle trees — SCIP-gated research**, не фаза roadmap: включение только
  через UFIP при доказанном преимуществе.

## Альтернативы

**MPT (как Ethereum) — отклонено.** Witness'ы громоздки (доказательства
включают соседние узлы), ZK-гаджеты тяжёлые, вставки дороже. Совместимость с
Ethereum state не нужна — совместимость ограничена eth_*-RPC поверх.

**Verkle trees сразу — отклонено.** Промышленно незрелые (нет audited
Rust-реализаций, полином-коммитменты дороги без KZG-инфраструктуры);
безопасность важнее выигрыша по размеру witness. Статус: research через SCIP,
не blocker.

**Poseidon-дерево вместо blake3-SMT — отложено (amendment).** Если blake3-
гаджеты в zkVM окажутся дорогими для rollup-трекинга, вводится
Poseidon-friendly дерево для rollup-пути (не для L1-консенсуса).

## Последствия

Позитивные:
- компактные witness'ы → дешёвая stateless-валидация и light-клиенты;
- blake3-гаджеты доступны в SP1-классе provers — единый хэш-стек с ADR-0006;
- чистые `apply_block/unapply_block` — ядро без I/O (принцип 3 ARCHITECT).

Негативные / риски:
- SMT требует 256-уровневых доказательств по ключу (mitigation: сжатые
  witness'ы, кэш высоких уровней);
- witness v2 — собственный формат, совместимость поддерживается только в
  UFC (golden-векторы обязательны);
- zk-совместимость blake3 — резервный план Poseidon (amendment).

Нейтральные: state expiry (per-shard TTL) — открытый вопрос §12.6, решается
отдельным UFIP; statelessness + witnesses + pruning достаточно, state rent —
anti-goal.

## Amendment 1 (2027-01-02, Stage 1 / BF-23)

- **Статус:** Accepted (уточнение границы абстракции, решение не меняется)
- **Связь:** BF-23 (`analytics/BUGFIXES-stage1.md`); реализация —
  `crates/ufc-core/src/{state.rs,serialize.rs,tx_types.rs}`.
- **Мотивация:** хэш-трейт `StateHasher` (P1-01/UFC-025) вводился как точка
  готовности к Poseidon-амendment, но `txid`, `genesis_hash` и `account_key`
  вычисляли `blake3::hash` напрямую, вне трейта. Amendment фиксирует единый
  хэш-трейт consensus-пути и границу между L1-идентификаторами и хэшем
  состояния rollup-пути.

**Normative:** единственная точка вычисления 256-битных consensus-дайджестов в
`ufc-core` — трейт `StateHasher` (`state.rs`) с реализацией `Blake3Hasher`
(blake3, ADR-0006). Через него вычисляются `txid`, `genesis_hash`,
`receipt_hash` (через `txid`), `account_key`, а также узлы/корни SMT и witness
(`prove_storage`, `verify_block_stateless` параметризованы по `H: StateHasher`).
Прямой вызов `blake3::hash` в `ufc-core` вне `impl StateHasher for Blake3Hasher`
недопустим (BF-23).

**Граница Poseidon-амendment:** Poseidon-friendly `StateHasher`, если будет
введён по разделу «Альтернативы» для rollup-трекинга, применяется **только к
дереву состояния/witness rollup-пути**. L1-идентификаторы `txid`,
`genesis_hash`, `receipt_hash` и `account_key` остаются `Blake3Hasher`
(blake3): они зафиксированы ADR-0006 и инвариантами #10, #11, #13, входят в
подписываемый digest EOA и в golden-векторы. Смена L1-хэша — consensus-изменение
через UFIP + activation epoch (ADR-0012/0020), а не смена `StateHasher` в
отдельном компоненте.

**Вне скоупа:** `ufc.blake3` host function, прекомпайл `0x04` и 4-байтовые
селекторы ABI (`ufc-vm-wasm`) остаются фиксированным blake3 по ADR-0015/ABI-спецификации
и не являются частью хэш-трейта состояния.

**Consensus-стабильность:** Amendment не меняет канонические байты, `txid`,
`genesis_hash`, `receipt_hash`, `account_key` и golden-векторы; защищён
регрессионным тестом на границу абстракции в `ufc-core`.
