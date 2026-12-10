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
