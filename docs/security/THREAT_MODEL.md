# THREAT_MODEL.md — Модель угроз UltraFasterCoin (STRIDE)

**Версия:** 0.1 (черновик Stage 0, требует ревью человеком)
**Дата:** 2026-12-13
**Источник:** `analytics/ARCHITECT.md` §6 (STRIDE, векторы 1–28), §5 (инварианты 1–30),
§3.17 (security: threat model и verification); `analytics/ROADMAP.md` (Этап 0);
`analytics/BACKLOG.md` (ID задач и статусы).

Статусы в таблице отражают **фактическое состояние кода на дату документа**, а не
целевую архитектуру. Большинство митигаций относится к будущим стадиям — это
честно (инвариант #29 Honesty): «не реализовано» не означает «не запланировано».
Задача `UFC-015` остаётся `IN PROGRESS` до завершения человеческого ревью.

## STRIDE-таблица (векторы 1–28)

Нумерация сохранена один-в-один с `analytics/ARCHITECT.md` §6. Текст митигаций
приведён по §6 без изменений; колонки «Подсистемы», «Инвариант» и «Статус Stage 0»
добавлены для ревью и составлены по §3, §5 и `analytics/BACKLOG.md`.

| # | Вектор атаки | Категория STRIDE | Подсистемы | Митигация (ARCHITECT §6) | Инвариант (§5) | Статус на Stage 0 |
|---|--------------|------------------|------------|--------------------------|----------------|-------------------|
| 1 | Eclipse/partition attack | Spoofing/DoS | `ufc-net` (discovery, peer scoring), `ufc-node` (sync) | seed-ноды + addr gossip, ≥8 outgoing, peer scoring, cross-check beacon tips ≥3 пиров | — (связан #9) | Не реализовано — Stage 2/3 (UFC-044, UFC-045, UFC-059) |
| 2 | Primary equivocation (два DagBlock в раунде) | Tampering | `ufc-dag` (primary, equivocation_guard), `ufc-core` (consensus-rules) | equivocation_guard, BLS-доказательство → slash | #4 | Не реализовано — Stage 2 (UFC-043) |
| 3 | Invalid certificate spread | Tampering/DoS | `ufc-dag` (cert_store, primary), `ufc-net` (codec) | BLS-верификация до принятия; peer penalty за invalid cert | #3 | Не реализовано — Stage 2 (UFC-040, UFC-044) |
| 4 | Leader censorship (лидер игнорирует cert'ы) | DoS | `ufc-bft` (ordering, finality), `ufc-core` (consensus-rules) | slow path commit + whistleblower-аттестации; ротация лидеров VRF | #5 | Не реализовано — Stage 3 (UFC-053, UFC-054) |
| 5 | MEV: reordering/frontrunning | Elevation | `ufc-bft` (ordering), `ufc-core` (economics) | leaderless-упорядочивание раундов; threshold encryption (SCIP-gated); batch auctions | #5 | Не реализовано — Stage 3 (UFC-053); threshold encryption — UFIP/UFC-109 |
| 6 | MEV: censoring | DoS | `ufc-dag` (availability), `ufc-bft` (ordering) | DAG-availability гарантирует relay; inclusion-обязательства лидера | #3 | Не реализовано — Stage 2/3 (UFC-039, UFC-040) |
| 7 | Long-range / epoch-граница | Spoofing | `ufc-node` (genesis/checkpoint), `ufc-bft` (committee), `ufc-storage` | weak subjectivity beacon-чекпоинт; ротация комитета; история финализированных эпох не переигрывается | — (связан #1) | Не реализовано — Stage 3+ (UFC-055, UFC-110, UFC-158) |
| 8 | Nothing-at-stake (fork валидаторов) | Tampering | `ufc-core` (committee-rules), `ufc-bft` (finality) | slash за подпись конкурирующего fork; финальность через commit-rule | #16 | Не реализовано — Stage 6 (UFC-104) |
| 9 | Cross-shard deadlock/starvation | DoS | `ufc-shard`, `ufc-core` (shard-rules), `ufc-node` (beacon) | receipt-счётчики в beacon; принудительное включение pending receipts; лимит на глубину receipt-цепочек | #6 | Не реализовано — Stage 7 (UFC-116, UFC-118) |
| 10 | Receipt replay/duplication | Spoofing | `ufc-core` (shard-rules), `ufc-shard`, `ufc-storage` | `receipt_id` per (src,dst), инвариант #7 | #7 | Не реализовано — Stage 7 (UFC-117) |
| 11 | Hidden-shard (валидатор лжёт о чужом шарде) | Elevation | `ufc-shard` (beacon re-validation), `ufc-core` (shard-rules) | beacon re-validation sampling; slash | #27 | Не реализовано — Stage 7 (UFC-119) |
| 12 | Rollup sequencer censoring | DoS | `ufc-rollup` (sequencer), `ufc-core` (rollup-rules) | v2: shared sequencing через DAG; v1: exit-hatch (forced inclusion через L1) | — (связан #18) | Не реализовано — Stage 8 (UFC-134, UFC-137) |
| 13 | Rollup invalid state transition | Tampering | `ufc-core` (rollup-rules), `ufc-rollup` (prover client) | validity proof enforced консенсусом (инвариант #17) | #17 | Не реализовано — Stage 8 (UFC-133) |
| 14 | Prover unavailable | DoS | `tools/prover`, `ufc-rollup`, `ufc-core` (rollup-rules) | forced-inclusion queue + несколько независимых prover-ов; fallback на L1-исполнение батча | — (связан #17) | Не реализовано — Stage 8 (UFC-132, UFC-137) |
| 15 | Channel stale-state dispute | Tampering | `ufc-channels`, `ufc-core` (channel-rules) | seq-монотонность, подписи обеих сторон, challenge period | #19 | Не реализовано — Stage 8 (UFC-140) |
| 16 | Channel double-close | Spoofing | `ufc-channels`, `ufc-core` (channel-rules) | dispute: единственный settle по max-seq; инвариант #19 | #19 | Не реализовано — Stage 8 (UFC-141) |
| 17 | DoS: OOM через wire length | DoS | `ufc-net` (framing, limits) | framing с cap до аллокации (наследование) | #8 | **Реализовано — Stage 0** (P0-06, UFC-013): `crates/ufc-net/src/limits.rs`, `crates/ufc-net/src/framing.rs`; golden-векторы + fuzz-таргет `framing_decode` |
| 18 | DoS: spam tx/batches | DoS | `ufc-dag` (worker), `ufc-core` (economics), `ufc-net` (rate limiting) | min_relay_fee, per-sender quota, batch size limits, DA-fee на blobs | #12 (связан #9) | Не реализовано — Stage 1/6 (UFC-035, UFC-045, UFC-106) |
| 19 | Sybil/DNS poisoning | Spoofing | `ufc-net` (discovery), `ufc-node` (config) | hard-coded seed IPs, DNSSEC, ban list | — (связан #9) | Не реализовано — Stage 2 (UFC-044) |
| 20 | Reentrancy/overflow в WASM | Tampering | `ufc-vm-wasm`, `ufc-core` (vm-traits) | reentrant guard, checked arithmetic, gas metering (наследование Strangecoin VM) | — (связан #12) | **Частично реализовано — Stage 1** (P1-03/P1-05/P1-06, UFC-028/030/031): gas metering, глубина 1024, checked arithmetic, reentrancy EIP-150-стиль (gas-limited, режим — TODO(ADR-0007 amendment)); полный per-contract storage-учёт — Stage 4 |
| 21 | Storage exhaustion | DoS | `ufc-vm-wasm`, `ufc-storage`, `ufc-core` (economics) | max_storage_per_contract, state expiry (SCIP), shard quotas | — (связан #12) | **Частично реализовано — Stage 1** (P1-06, UFC-031): лимит 1 МиБ на кадр до аллокации; state expiry — Stage 4 (UFC-070), shard quotas — Stage 7 (UFC-118) |
| 22 | Network MITM | Spoofing | `ufc-net` (Noise XX), `ufc-wallet` (ephemeral keys) | Noise XX, ephemeral keys, forward secrecy | — | Не реализовано — Stage 2 (UFC-044; ADR-0009 зафиксирован в Stage 0) |
| 23 | Key compromise | Elevation | `ufc-wallet` (keystore), `ufc-mcp`/`ufc-acp` (изоляция ключей), `ufc-api` | keystore AES-GCM/PBKDF2, Ledger, AA social recovery (Stage 5+), agent key isolation | #15, #24 | **Частично реализовано — Stage 0** (P0-04, UFC-009): keystore AES-256-GCM + PBKDF2 210k, `OperatorKeystore` ≠ `AgentKeystore`; Ledger/AA и изоляция MCP/ACP — Stage 5 (UFC-085, UFC-086) |
| 24 | Validator collusion | Elevation | `ufc-bft` (committee), `ufc-core` (committee-rules), `ufc-node` | max stake 5%, VRF rotation, whistleblower rewards, slash | #21 | Не реализовано — Stage 6 (UFC-104, UFC-105) |
| 25 | MCP tool poisoning | Information Disclosure | `ufc-mcp` | determinism + подпись ответов node-identity | #23 | Не реализовано — Stage 5 (UFC-086) |
| 26 | ACP spam/fraud | DoS/Spoofing | `ufc-net` (acp), `ufc-api`, `ufc-core` (escrow) | rate limit, nonce-window, escrow txid/seq verification, ban | #25, #26 | Не реализовано — Stage 5/8 (UFC-087, UFC-088, UFC-143) |
| 27 | Sponsor paymaster DoS | DoS | `ufc-api` (`agent_sponsorTx`), `ufc-core` (economics), `ufc-channels` | per-agent quota, channel-backed sponsor | — (связан #9) | Не реализовано — Stage 5/6 (UFC-083, UFC-106, UFC-144) |
| 28 | Compromised build | Tampering | CI/CD (release workflow), `docs/ops/REPRODUCIBLE.md` | reproducible builds, cosign, SLSA | #14 | **Реализовано — Stage 0** (P0-08, UFC-017): `.github/workflows/release.yml` (repro-check, keyless cosign, SLSA generic provenance, verify), `docs/ops/REPRODUCIBLE.md` |

Строки `—` в колонке «Инвариант» означают отсутствие прямого пронумерованного
инварианта в ARCHITECT §5; указан лишь близкий по смыслу инвариант (связан).

## Покрытие Stage 0 (факт)

| Вектор | Что сделано | Доказательство |
|--------|-------------|----------------|
| 17 | Лимиты размера сообщений и length-prefixed framing с проверкой длины **до аллокации**; golden-векторы; fuzz-таргет | `crates/ufc-net/src/limits.rs`, `crates/ufc-net/src/framing.rs`, `crates/ufc-net/tests/golden/`, `fuzz/` (UFC-013, UFC-018) |
| 23 (часть) | Keystore AES-256-GCM + PBKDF2 ≥210k; compile-time split `OperatorKeystore` / `AgentKeystore`; секреты только в keystore | `crates/ufc-wallet/src/keystore.rs`, compile-fail doctest (UFC-009; инв. #15/#24) |
| 28 | **Реализовано — Stage 0** (P0-08, UFC-017): две сборки с равным SHA256, keyless cosign, SLSA provenance и verify-job в CI | `.github/workflows/release.yml`, `docs/ops/REPRODUCIBLE.md`; `analytics/BACKLOG.md`: UFC-017 = DONE (P0-08) |

## Ревью

Документ является черновиком: DoD `UFC-015` формулируется как «ревьюнуты».
Статус меняется с `IN PROGRESS` на `DONE` **ревьюером отдельным коммитом**
(правило commit-linked в `analytics/BACKLOG.md`). Связанный `UFC-016` —
TLA+-скелет `docs/spec/dag_consensus.tla` — проходит то же человеческое ревью.
