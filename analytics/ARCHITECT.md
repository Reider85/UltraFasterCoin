# ARCHITECT.md — Целевая архитектура UltraFasterCoin

**Версия документа:** 1.0
**Дата:** 2026-12-10
**Цель:** зафиксировать целевую архитектуру UltraFasterCoin (UFC), к которой ведёт
`ROADMAP.md`.

## Введение

UltraFasterCoin (UFC) — новый Layer-1, проектирование ведётся «с чистого листа»
(greenfield), но с прямым наследованием проверенных решений Strangecoin
(`github.com/Reider85/strangecoin`): agent-native подход (ADR-0028..0030
Strangecoin), профессиональный UI (ADR-0031/0036), secp256k1 + BLS12-381,
WASM/wasmi, RocksDB, Noise-транспорт, Apache-2.0, UFIP-governance по образцу SCIP.

Не наследуется: PoW-консенсус, strangler-миграция (нет legacy-монолита),
одно-шардовые допущения state/mempool. UFC проектируется сразу под масштаб:

- **DAG-mempool** (Narwhal-style): dissemination и availability транзакций
  отделены от упорядочивания; батчи распространяются воркерами, сертификаты
  кворума образуют DAG раундов. Hashgraph-подход (gossip-about-gossip,
  virtual voting) рассмотрен и отклонён (см. ADR-0001).
- **BFT-упорядочивание** (Bullshark): детерминированное упорядочивание
  certified-блоков DAG; финальность за 2 DAG-раунда; стойкость к асинхронным
  периодам. Jolteon/HotStuff — fallback-вариант (ADR-0002).
- **Шардирование** (Cerberus/Nightshade): beacon-комитет + K шардов с
  собственными под-DAG, cross-shard receipts (фаза A, Nightshade-style) и
  равномерное исполнение с shard-confirmation certificates (фаза B,
  Cerberus-style, без блокировок) (ADR-0003).
- **Rollups/каналы**: zk-rollup на zkVM (валидность через proof, общая
  VM-семантика с L1 wasmi) + payment/state channels для micropayments — прежде
  всего для agent-to-agent ACP-расчётов (ADR-0004/0005).

**Ключевые стратегические решения** (обоснование — в `ANALYSIS.md` и `docs/ADR/`):

- **Консенсус:** BFT DAG-консенсус, комитет `3f+1` валидаторов, BLS12-381
  агрегация сертификатов. Без PoW, без bootstrapping-фазы.
- **Эмиссия:** pre-mint в генезисе (fixed cap) + tail emission 0.6%/год для
  security budget (наследовано у Strangecoin, Monero-style).
- **Криптография:** secp256k1 для EOA-подписей (совместимость с MetaMask/Ledger),
  BLS12-381 для консенсусных подписей и агрегации, blake3 + keccak.
- **Смарт-контракты:** WASM (wasmi) в отдельном крейте, JSON ABI с заделом на
  WIT; та же семантика исполнения на L1, в шардах и в zk-rollup.
- **State tree:** Sparse Merkle Tree + witness v2 (ZK-friendly хэши), по каждому
  шарду; Verkle — SCIP-gated research.
- **Storage:** RocksDB с column families, отдельные CF на shard/beacon.
- **P2P:** собственный стек поверх TCP + Noise XX (наследовано у Strangecoin
  Stage 2), peer scoring, rate limiting, gossip + DAG-broadcast.
- **Безопасность:** threat model (STRIDE) + TLA+ спецификация DAG-консенсуса с
  Stage 0; fuzzing с Stage 1.
- **Governance:** UFIP (UltraFasterCoin Improvement Proposal) + activation
  epoch (не height — шардированная цепь нумерует глобально эпохи).
- **AI-agent orientation:** идентичность агента = wallet identity, chain state
  экспонируется через MCP, agent-to-agent платежи и координация — через ACP,
  micropayments — через payment channels. Решения наследуются от ADR-0028/0029/
  0030 Strangecoin и фиксируются в UFC ADR-0010..0012.
- **UI:** профессиональный UI (design system + egui launcher + web-SPA: explorer,
  agent console, faucet, docs site) — наследование ADR-0031/0036 Strangecoin,
  фиксируется в UFC ADR-0013.
- **License:** Apache-2.0 (файл уже в репозитории).

Уровень абстракции: блоки/подсистемы и их связи, без деталей каждой функции.

---

## 1. Принципы архитектуры

1. **Три консенсусные аксиомы** (наследованы):
   - вся валидность выводится из финализированного DAG детерминированно,
     `balances` — только кэш;
   - криптографическая целостность: secp256k1 на каждую транзакцию EOA,
     BLS12-381 на каждый сертификат и аттестацию;
   - никакого недетерминизма: нет wall-clock в консенсусе, энтропия — только
     из commit-событий DAG и VRF валидаторов.

2. **Availability ≠ Ordering.** Двухфазная модель: (а) dissemination + availability
   — Narwhal-слой гарантирует, что данные батча доступны всем честным валидаторам
   через сертификат кворума `2f+1`; (б) ordering — Bullshark определяет
   детерминированный линейный порядок certified-блоков. Ни одна транзакция не
   исполняется до того, как её батч попал в certified-блок.

3. **Ядро без побочных эффектов** — `core` (serialize, state, vm-traits,
   economics, governance) — чистые функции, 0 I/O; сеть, DAG-мемпул, storage —
   периферия.

4. **Один источник истины** — финализированный DAG + beacon-цепочка. Мемпул,
   кэши, индексы — производные структуры.

5. **Жёсткие границы модулей** — единственная точка входа в каждую подсистему;
   `pub(crate)`-инкапсуляция, crate-границы в workspace.

6. **Всё, что может быть атакой, — валидируется на входе**: лимиты размеров до
   аллокации, подписи, replay protection, rate limits, quotas шардов.

7. **Экстернализация масштаба**: пропускная способность растёт тремя
   ортогональными механизмами — DAG-пайплайн (горизонтально по раундам),
   шардирование (горизонтально по state), rollups/channels (вне L1). Ни один
   механизм не зависит от другого; каждый включается через UFIP.

8. **Security-first**: threat model, TLA+, fuzzing, reproducible builds с
   Stage 0; bug bounty с day-1.

9. **Agent-native**: консенсус не знает про агентов; агент — любой EOA. Все
   agent-фичи (MCP, ACP, каналы, paymaster) — надстройки поверх публичных
   интерфейсов, без consensus-изменений.

10. **Honesty**: любой не реализованный компонент — typed-заглушка с явной
    ошибкой, никогда не фиктивные данные (правило унаследовано из
    BACKLOG-практики Strangecoin).

---

## 2. Контекстная диаграмма (границы системы)

```
                              ┌──────────────────────────────────────────────┐
                              │                  Внешний мир                 │
   валидаторы (P2P/Noise) ──▶│ TCP/Noise  JSON-RPC  MCP  ACP  CLI  Web-SPA   │◀─ оператор/пользователь/dApp/LLM
   zk-prover, rollup-RPC ──▶│              eth_*  ufc_*  agent_*  WebSocket │◀─ агент-runtimes (MCP/ACP/SDK)
   channel-контрагенты ────▶│                                              │
                              └───────────────────────┬──────────────────────┘
                                                       │
                              ┌────────────────────────▼─────────────────────┐
                              │              UFC Node (монолит-процесс)       │
                              │  ──────────────────────────────────────────  │
                              │  net (Noise/gossip) ──▶ dag-mempool           │
                              │  dag-mempool ──▶ bft-ordering ──▶ executor    │
                              │  shard-manager ──▶ executor (per shard)       │
                              │  rollup-sequencer/prover ──▶ bridge           │
                              │  channel-manager ──▶ api                      │
                              │  api (eth_*/ufc_*/agent_*) ──▶ mcp/acp        │
                              │  storage ──▶ RocksDB                          │
                              └────────────────────────┬──────────────────────┘
                                                       │
                              ┌────────────────────────▼─────────────────────┐
                              │  RocksDB + файлы                              │
                              │  beacon, shard[0..K], dag, batches, blobs,    │
                              │  channels, rollup, keystore, config, metrics  │
                              └───────────────────────────────────────────────┘
```

Стрелки внутри блока — поток данных/вызовов рантайма, не крейт-зависимости
(крейт-зависимости — §9.1).

Внешние интерфейсы:
- **P2P-протокол** (бинарный, Noise XX): DAG-сообщения (batch/bundle/certificate),
  sharding-сообщения (receipt, confirmation certificate), gossip, sync.
- **JSON-RPC** (HTTP + WS): `eth_*`-совместимость, `ufc_*` (DAG/shard/finality),
  `agent_*` (sessions, batch, channel, ACP-relay).
- **MCP-сервер** (stdio + HTTP+SSE): tools/resources для LLM.
- **ACP** (wire-сообщения поверх Noise + relay через RPC).
- **CLI** (оператор), **Web-SPA** (explorer, agent console, faucet, docs site).
- **zk-prover API** (отдельный процесс/сервис, генерация proof для rollup).

---

## 3. Функциональные подсистемы

### 3.1 `serialize` — канонические байты

Один источник кодировки для всего консенсуса (наследовано):
- детерминированная бинарная кодировка `Transaction`, `Batch`, `DagBlock`,
  `Certificate`, `Receipt`, `ChannelUpdate`, `RollupBatch`;
- `txid`, `batch_id`, `dag_block_id`, `cert_id` — blake3 на канонических байтах;
- `format_version` во всех структурах; golden-векторы в тестах;
- `serde` — только config/api/explorer, не consensus.

### 3.2 `core` — чистое ядро

`serialize`, `consensus-rules`, `state`, `vm-traits`, `economics`, `governance`,
`escrow` — 0 I/O. Состав как в Strangecoin (`strangecoin-core`), плюс:
- `dag-rules.rs`: правила валидности DAG-блока (кворум, ссылки на раунды,
  эквивокация);
- `shard-rules.rs`: правила cross-shard receipts, resharding;
- `channel-rules.rs`: правила споров каналов (challenge period, monotonic seq);
- `rollup-rules.rs`: верификация proof-фрейма, депозиты/выводы bridge.

### 3.3 `dag-mempool` — Narwhal-слой (availability)

Двухролёчная структура (каждый валидатор запускает primary + N воркеров):

| Компонент | Ответственность |
|-----------|-----------------|
| `worker.rs` | приём tx от клиентов, формирование батчей (`Batch`), dissemination батчей другим воркерам и своему primary |
| `primary.rs` | сбор хэшей батчей в `DagBlock` текущего раунда, рассылка блоков, сбор подписей валидаторов → `Certificate` (BLS-агрегат `2f+1`), вложение сертификатов предыдущего раунда |
| `round_manager.rs` | счётчик раундов, GC старых батчей (после коммита + 3 раунда), тайм-ауты пустых раундов |
| `cert_store.rs` | хранение сертификатов и ссылок на батчи (content-addressed), LRU + RocksDB backing |
| `equivocation_guard.rs` | защита от двойного propose одного primary в раунде; слэшинг-сигнал |

Свойства: любая транзакция, попавшая в батч хотя бы одному честному валидатору,
гарантированно попадёт в certified-блок (availability через `2f+1` сертификат).
Пустые блоки легальны (тайм-аут раунда) — liveness при снижении трафика.

Hashgraph-альтернатива (gossip-about-gossip + virtual voting) отклонена:
дублирует сертификатную логику bandwidth-ом, хуже GC, нет разделения
availability/ordering (ADR-0001).

### 3.4 `bft-ordering` — Bullshark-слой (упорядочивание)

- вход: DAG сертификатов (по раундам);
- **fast path**: лидер раунда `r+1` (VRF по стейку) находится «над» `2f+1`
  сертификатами раунда `r` → упорядочивает все certified-блоки раунда `r`,
  достижимые от лидера;
- **slow path** (асинхронные периоды): если fast path невозможен, лидер `r+1`
  коммитится при `2f+1` сертификатах раунда `r+1`;
- порядок детерминирован: `(round, leader_rule, dag_block_id)` — все честные
  валидаторы получают идентичный линейный лог;
- `finality.rs`: блок финален после commit-решения; `FinalizedEvent` в EventBus;
- fallback-режим Jolteon/HotStuff (линейная цепь без DAG) — только если
  DAG-консенсус деградирует (конфиг-режим для катастроф; ADR-0002);
- leaderless-свойство упорядочивания (межраундовое) снижает MEV-поверхность:
  валидатор не может переупорядочивать чужие сертификаты.

### 3.5 `committee` — управление валидаторами и эпохами

- stake-реестр в state (deposit/withdraw tx-типы);
- **epoch = фикс. число DAG-раундов** (например, 1 день); активный комитет —
  top-N по стейку (старт: N=40; рост через UFIP);
- VRF-выбор лидера раунда пропорционально стейку;
- ротация комитета на границе эпохи: новый комитет подтверждает beacon-чекпоинт;
- slashing: double-propose в раунде, invalid certificate, downtime
  (>N эпох offline), подпись конкурирующего fork;
- delegation: стейк-делегирование с комиссией; max stake per validator 5%
  (защита от централизации — наследование Strangecoin §7.5).

### 3.6 `shard-manager` — шардирование (Cerberus/Nightshade)

Фаза A (Nightshade-style):
- **beacon-комитет** — тот же DAG-консенсус; каждый beacon-блок содержит
  `state_roots[shard]` и счётчики потока cross-shard receipts;
- **K шардов**; каждая шардовая группа валидаторов (пересечение с beacon-комитетом
  разрешено) ведёт собственный DAG-мемпул и ordering над своим сабсетом tx;
- **cross-shard tx** (2-phase receipts): tx адресуется в shard S → S исполняет
  эффект в своём state и порождает `Receipt` для каждого внешнего шарда →
  target-шард включает receipt в свой блок и исполняет → confirmation пишется
  в beacon; ровно-однократность гарантируется счётчиком `receipt_id` per
  (src_shard, dst_shard);
- валидатор обязан валидировать несколько шардов (как NEAR): «hidden shard»
  защита — beacon-комитет выборочно re-валидирует чужие шарды.

Фаза B (Cerberus-style, без блокировок):
- равномерное исполнение: cross-shard reads/writes согласуются через
  shard-confirmation certificates — каждая шардовая группа выдаёт certificate на
  read-set/write-set блока, конфликтующие блоки не коммитятся; нет lock-фазы и
  нет двухфазного ожидания;
- включение фазы B — отдельный UFIP, поверх работающей фазы A.

Resharding: state разбивается по account-prefix; граница шарда — через
beacon-чекпоинт, state-migration-транзакции, UFIP + activation epoch.

Валидация лёгких клиентов: witness по каждому шарду, beacon содержит агрегат.

### 3.7 `rollup` — zk-rollup (масштаб сверх L1)

- **Исполнение**: та же WASM-семантика; zkVM (RISC-V-based prover, SP1/RISC Zero
  класс) доказывает корректное исполнение batch'а; L1-контракт (precompile +
  WASM bridge) верифицирует proof;
- **Секвенирование v1**: одиночный секвенсор (own risk); v2: shared sequencing
  через DAG-сертификаты (rollup-транзакции включаются в DAG как blob-транзакции);
- **DA**: данные rollup-батчей публикуются как blob-транзакции в Narwhal-слой
  (доступность через сертификаты — «blobs as first-class»);
- **Мост**: deposit/withdraw через bridge-контракт; вывод — proof, challenge-окна
  нет (validity proofs, не optimistic);
- типы: `RollupBatch`, `RollupProofFrame`, `BridgeDeposit`, `BridgeWithdraw`.

Оптимистичный rollup отклонён (ADR-0004): 7-дневные задержки конфликтуют с
agent-micropayments-сценарием.

### 3.8 `channels` — платежные и state-каналы

- **Open**: tx на L1 (`ChannelOpen{party_a, party_b, deposit_a, deposit_b}`);
- **Update**: off-chain, подпись secp256k1 обеих сторон, monotonic `seq`,
  баланс-векторы + опционально app-state (state-канал);
- **Close**: cooperative (1 tx с финальной подписью) или dispute (challenge
  period: `ChannelDispute` tx, закрытие по высшему seq после T эпох);
- **agent-режим**: unidirectional micropayment-канал агент→агент с малым
  deposit и высоким rate; ACP_SETTLE может ссылаться на channel `seq` вместо
  on-chain escrow (`ESCROW_MODE = onchain | channel`);
- **связка с paymaster**: канал может спонсировать gas агентам (paymaster
  подписывает intents, расчёт по каналу).

### 3.9 `storage` — персистентность

- RocksDB, column families: `beacon`, `shard_0..K`, `dag`, `batches`, `certs`,
  `blobs`, `channels`, `rollup`, `transactions`, `nonces`, `meta`, `peers`,
  `mempool_cache`;
- `schema.rs`: `KeyPrefix` enum, versioning, `migrations.rs`;
- snapshot sync per shard + beacon; witness-репликация (v2 format);
- pruning: state старше N эпох удаляется (EIP-4444 analog), archival-ноды
  держат всё.

### 3.10 `wallet` — криптография ключей

- secp256k1 (ECDSA) для EOA; BLS12-381 для консенсусных подписей;
- HD BIP-39/44, `coin_type 1234'` placeholder (наследование Strangecoin ADR-0028
  Amendment A; SLIP-44 — ops action);
- пути агентов: `m/44'/1234'/<agent_id>'`, sub-agents `.../0/<sub_id>`,
  session keys `.../1/<id>`;
- keystore AES-256-GCM + PBKDF2 ≥210k; `OperatorKeystore` vs `AgentKeystore`
  compile-time split (инвариант #24);
- bech32 HRP: `ufc1...` (mainnet), `tufc1...` (testnet), `rufc1...` (regtest).

### 3.11 `net` — P2P

- TCP + Noise XX (snow), length-prefixed framing с проверкой до аллокации;
- message families: `DAG_*` (batch/bundle/cert), `SHARD_*` (receipt/confirmation),
  `GOSSIP` (inv/addr), `SYNC` (headers/snapshot/witness), `ACP_*` (relay);
- peer scoring (наследование Strangecoin ADR-0022) + per-type rate limiting;
- discovery: seed nodes + addr gossip; min 8 outgoing connections;
- шард-маршрутизация: валидатор подписывается только на шарды, где он в
  комитете; beacon-поток — всем.

### 3.12 `api` — JSON-RPC + CLI

- `eth_*`-совместимость (MetaMask/WalletConnect);
- `ufc_*`: `ufc_getRound`, `ufc_getCertificate`, `ufc_getShardStateRoot`,
  `ufc_getReceiptStatus`, `ufc_getChannel`, `ufc_getRollupBatch`,
  `ufc_getFinality` (round → finalized?);
- `agent_*` (наследование Strangecoin AI-P04/P06/P09): `agent_getSession`,
  `agent_signAndSubmitBatch`, `agent_sponsorTx`, `agent_estimateTaskCost`,
  `agent_getActivity`, `agent_acpSend`, `agent_channelOpen/Pay/Close`;
- WebSocket subscriptions: `finality`, `round`, `shardReceipt`, `channelUpdate`;
- CLI: `ufc node start|status`, `ufc devnet ...`, `ufc wallet ...`.

### 3.13 `mcp` + `acp` — agent-фасады (наследование)

- MCP-сервер (crate `ufc-mcp`): tools `get_block/get_round/get_balance/
  get_nonce/submit_tx/call_contract/estimate_fee/subscribe_events/get_channel`,
  resources `chain://tip`, `chain://round/{r}`, `chain://tx/{txid}`,
  `chain://shard/{s}`, `chain://channel/{id}`; stdio + HTTP+SSE (Noise-auth);
  детерминизм output, подпись ответов node-identity (анти V-MCP-01);
- ACP (crate `ufc-net` + `ufc-api`): `ACP_NEGOTIATE/TASK/SETTLE/REVOKE`,
  escrow-режимы (onchain txid / channel seq), lifecycle state machine
  `NEGOTIATED → TASKED → SETTLED | REVOKED | TIMEOUT` (наследование
  Strangecoin AI-P08), replay protection per (agent, counterparty);
- key isolation: MCP/ACP handlers никогда не имеют доступа к `OperatorKeystore`.

### 3.14 `ui` — профессиональный UI (наследование ADR-0031/0036)

- `crates/ufc-ui/`: design system (tokens.toml → tokens.rs + tokens.css),
  компоненты, i18n en/ru/zh, WCAG AA gate (axe + контраст в CI);
- egui launcher (desktop) + web-SPA: explorer (round/cert/shard/tx/channel),
  agent console (ACP inspector, escrow/channel lifecycle, MCP playground),
  faucet, docs site (mdBook);
- screens: wallet, node dashboard (DAG rounds, certificates, committee),
  shard view (state roots, receipts flow), agent activity, tx/round detail,
  settings.

### 3.15 `economics` — экономическая модель

- pre-mint cap в генезисе + tail emission 0.6%/год;
- **staking**: депозиты валидаторов, доход = tail emission + fees − slashing;
- **fee market** (EIP-1559-аналог) per shard: base_fee корректируется по
  gas_used/target; beacon-транзакции (checkpoint, receipts root) — фикс fee;
- **DA-fee**: blob-транзакции тарифицируются по размеру (отдельный market —
  multidimensional fees v1: compute + data);
- **MEV**: leaderless ordering + VRF leader rotation + опциональный threshold
  encryption mempool (SCIP-gated); rollup-секвенсор обязан публиковать
  ordering-обязательство в DAG;
- **account abstraction / paymaster**: ERC-4337-аналог (Stage 5+), sponsor
  через channel или paymaster-контракт.

### 3.16 `governance` — UFIP и activation epoch

- UFIP — UltraFasterCoin Improvement Proposal (формат наследует SCIP);
- любые consensus-изменения (число шардов, фаза B sharding, rollup-bridge
  параметры, threshold encryption) — UFIP + activation epoch;
- on-chain signaling: BLS-аттестация UFIP-hash валидаторами в DAG-блоках;
- threshold ≥75% стейка за 2 эпохи → activation epoch фиксируется;
- hard fork предпочтительнее soft fork (наследование Strangecoin §8.3).

### 3.17 `security` — threat model и verification

- STRIDE threat model (§6) — с Stage 0;
- TLA+ спецификация: DAG-консенсус (safety: no two conflicting certificates
  finalized; liveness: progress при partial synchrony), sharding (receipt
  exactly-once), channels (no double-close);
- fuzzing: serialize, dag codec, receipt codec, channel update codec;
- differential testing: wasmi vs wasmtime; zkVM vs wasmi (same result);
- reproducible builds + cosign + SLSA; bug bounty (Immunefi) с day-1.

---

## 4. Потоки данных (главные сценарии)

### 4.1 Жизненный цикл транзакции (single committee, до шардирования)

```
клиент/агент ──▶ api.submit_tx ──▶ dag-mempool.worker
worker: батч (≤MAX_BATCH_TXS) ──▶ dissemination всем воркерам
primary: DagBlock{round r, batch_hashes, certs[r-1]} ──▶ валидаторам
валидаторы: подписывают DagBlock ──▶ Certificate (BLS-агрегат 2f+1)
bft-ordering: лидер r+1 коммитит certified-блоки r (fast/slow path)
executor: линейный лог → state.apply (per shard, если фаза A включена)
EventBus.publish(FinalityEvent { round, dag_blocks, receipts })
```

Время до финальности: 2 DAG-раунда (typ. < 1 сек при healthy сети).

### 4.2 Cross-shard транзакция (фаза A)

```
tx → shard A: exec локальной части → Receipt{dst=B, payload, receipt_id}
shard A block → beacon: receipts_root_A
shard B: выбирает receipts из beacon/DAG → включает в блок → exec
shard B confirmation → beacon: done_count
light client: beacon state_roots + receipt counters — читает статус
```

Инвариант: receipt исполняется ровно один раз; недоставленный receipt
перездаётся валидаторами шарда B до совпадения счётчиков.

### 4.3 Rollup-цикл

```
пользователь: BridgeDeposit tx (L1) → rollup-баланс mint
секвенсор: собирает rollup-транзакции → RollupBatch → blob в Narwhal
prover: zkVM exec RollupBatch → ProofFrame
L1: verify_proof(frame) → post-state-root, выводы доступны
пользователь: BridgeWithdraw → burn в rollup → funds на L1
```

### 4.4 Платёжный канал (agent micropayments)

```
A→B: ChannelOpen (L1 tx, deposit)
off-chain: ChannelUpdate{seq, balances} подписи A,B (μs-латентность)
ACP_SETTLE{escrow_mode=channel, seq=n} — расчёт задачи без on-chain tx
close: cooperative (1 tx) | dispute: ChannelDispute → challenge T эпох → settle
```

### 4.5 Синхронизация нового узла

```
HELLO (network_id, capabilities, epoch, shard_membership)
beacon: snapshot + witnesses → финальный чекпоинт
per-shard: snapshot (если член комитета) или headers-only
dag-store: докачка сертификатов после чекпоинта
```

### 4.6 Старт узла / graceful shutdown

Аналогично Strangecoin ARCHITECT §4.6/4.7: config → storage (validate genesis,
migrations) → wallet (key isolation) → net → dag → ordering → executor →
api/mcp/acp/ui; SIGTERM → последовательный flush всех CF → exit.

---

## 5. Ключевые инварианты (нельзя нарушать)

| # | Инвариант | Где enforce |
|---|-----------|-------------|
| 1 | Вся валидность — из финализированного DAG; `balances` — кэш | `core/state`, `executor` |
| 2 | Каждая tx подписана secp256k1, `sender == pubkey`; `chain_id` в каждой tx; nonce строго монотонный | `core/consensus-rules`, `dag-mempool` |
| 3 | Ни один батч не исполняется без Certificate кворума `2f+1` | `bft-ordering`, `executor` |
| 4 | Один primary — не более одного DagBlock в раунде (equivocation → slash) | `dag-mempool/equivocation_guard` |
| 5 | Порядок исполнения детерминирован: `(round, commit_rule, dag_block_id)`; все честные узлы — идентичный лог | `bft-ordering` |
| 6 | Beacon-блок содержит актуальные `state_roots[shard]` и receipt-счётчики | `shard-manager`, `core/shard-rules` |
| 7 | Cross-shard receipt исполняется ровно один раз (`receipt_id` per (src,dst)) | `core/shard-rules`, `executor` |
| 8 | Размеры всех wire-сообщений проверяются ДО аллокации; MAX_* лимиты | `net/protocol` |
| 9 | Rate limit per peer per message-type; нарушение → penalty/ban | `net/rate_limiter` |
| 10 | Генезис детерминирован; `EXPECTED_GENESIS_HASH` сверяется при старте | `config/genesis` |
| 11 | Все хэши/подписи — на канонических байтах (`serialize`), не JSON | `serialize` |
| 12 | Block/batch gas limit per shard; multidim: data-fee отдельно | `core/economics` |
| 13 | Receipts неизменны; каждый tx имеет `Receipt { gas_used, logs, status }` | `core/state`, `storage` |
| 14 | Reproducible builds: cosign + SLSA provenance на релизах | CI/CD |
| 15 | Секреты — только в keystore; config — только несекретное | `wallet`, `config` |
| 16 | Слэшинг-условия enforced консенсусом: double-propose, invalid cert, downtime | `core/committee-rules` |
| 17 | Rollup: исполнение батча доказано validity proof до изменения L1-моста | `core/rollup-rules` |
| 18 | Rollup DA: blob доступен через `2f+1` сертификат до верификации proof | `dag-mempool`, `rollup` |
| 19 | Channel: dispute закрывается по максимальному `seq` с валидными подписями обеих сторон; challenge period ≥ T эпох | `core/channel-rules` |
| 20 | Channel update: `seq` строго монотонный; replay update → reject | `channels` |
| 21 | VRF leader selection пропорционален стейку; max stake per validator 5% | `committee` |
| 22 | UFIP: любое consensus-изменение — через activation epoch; `consensus_version` в beacon-блоке | `governance` |
| 23 | MCP output детерминирован (pure function от chain state), ответы подписаны node-identity | `mcp` |
| 24 | `OperatorKeystore` ≠ `AgentKeystore`; MCP/ACP handlers не видят операторские ключи | `wallet` (type system) |
| 25 | ACP: escrow txid/seq реально существует; agent_nonce монотонный per (agent, counterparty) | `net/acp`, `api` |
| 26 | ACP lifecycle: `NEGOTIATED → TASKED → SETTLED | REVOKED | TIMEOUT`; double settle → typed reject | `core/escrow` |
| 27 | Шардовая валидация: beacon-комитет выборочно re-валидирует чужие шарды (hidden-shard защита) | `shard-manager` |
| 28 | UI: WCAG AA gate в CI; все экраны проходят axe-аудит | CI (`ufc-ui`) |
| 29 | Honesty: нереализованная функциональность — typed-заглушка, никогда не фиктивные данные | все подсистемы |
| 30 | Fuzzing: 0 crashes за 30 дней до mainnet-кандидата | CI |

---

## 6. Threat Model (STRIDE)

| # | Вектор атаки | Категория | Митигация |
|---|-------------|-----------|-----------|
| 1 | Eclipse/partition attack | Spoofing/DoS | seed-ноды + addr gossip, ≥8 outgoing, peer scoring, cross-check beacon tips ≥3 пиров |
| 2 | Primary equivocation (два DagBlock в раунде) | Tampering | equivocation_guard, BLS-доказательство → slash |
| 3 | Invalid certificate spread | Tampering/DoS | BLS-верификация до принятия; peer penalty за invalid cert |
| 4 | Leader censorship (лидер игнорирует cert'ы) | DoS | slow path commit + whistleblower-аттестации; ротация лидеров VRF |
| 5 | MEV: reordering/frontrunning | Elevation | leaderless-упорядочивание раундов; threshold encryption (SCIP-gated); batch auctions |
| 6 | MEV: censoring | DoS | DAG-availability гарантирует relay; inclusion-обязательства лидера |
| 7 | Long-range / epoch-граница | Spoofing | weak subjectivity beacon-чекпоинт; ротация комитета; история финализированных эпох не переигрывается |
| 8 | Nothing-at-stake (fork валидаторов) | Tampering | slash за подпись конкурирующего fork; финальность через commit-rule |
| 9 | Cross-shard deadlock/starvation | DoS | receipt-счётчики в beacon; принудительное включение pending receipts; лимит на глубину receipt-цепочек |
| 10 | Receipt replay/duplication | Spoofing | `receipt_id` per (src,dst), инвариант #7 |
| 11 | Hidden-shard (валидатор лжёт о чужом шарде) | Elevation | beacon re-validation sampling; slash |
| 12 | Rollup sequencer censoring | DoS | v2: shared sequencing через DAG; v1: exit-hatch (forced inclusion через L1) |
| 13 | Rollup invalid state transition | Tampering | validity proof enforced консенсусом (инвариант #17) |
| 14 | Prover unavailable | DoS | forced-inclusion queue + несколько независимых prover-ов; fallback на L1-исполнение батча |
| 15 | Channel stale-state dispute | Tampering | seq-монотонность, подписи обеих сторон, challenge period |
| 16 | Channel double-close | Spoofing | dispute: единственный settle по max-seq; инвариант #19 |
| 17 | DoS: OOM через wire length | DoS | framing с cap до аллокации (наследование) |
| 18 | DoS: spam tx/batches | DoS | min_relay_fee, per-sender quota, batch size limits, DA-fee на blobs |
| 19 | Sybil/DNS poisoning | Spoofing | hard-coded seed IPs, DNSSEC, ban list |
| 20 | Reentrancy/overflow в WASM | Tampering | reentrant guard, checked arithmetic, gas metering (наследование Strangecoin VM) |
| 21 | Storage exhaustion | DoS | max_storage_per_contract, state expiry (SCIP), shard quotas |
| 22 | Network MITM | Spoofing | Noise XX, ephemeral keys, forward secrecy |
| 23 | Key compromise | Elevation | keystore AES-GCM/PBKDF2, Ledger, AA social recovery (Stage 5+), agent key isolation |
| 24 | Validator collusion | Elevation | max stake 5%, VRF rotation, whistleblower rewards, slash |
| 25 | MCP tool poisoning | Information Disclosure | determinism + подпись ответов node-identity |
| 26 | ACP spam/fraud | DoS/Spoofing | rate limit, nonce-window, escrow txid/seq verification, ban |
| 27 | Sponsor paymaster DoS | DoS | per-agent quota, channel-backed sponsor |
| 28 | Compromised build | Tampering | reproducible builds, cosign, SLSA |

---

## 7. Экономическая модель

### 7.1 Эмиссия

- `max_supply_pre_tail` фиксируется в генезисе; далее tail emission
  `0.6%/год` — постоянный security budget для валидаторов (Monero-style,
  наследование Strangecoin ADR-0002).

### 7.2 Fee market

- фаза 0 (до шардов): фиксированный block gas limit + `min_relay_fee`;
- EIP-1559-аналог per shard после Stage 6: `base_fee` ↔ загрузка шарда;
  `fee_burned + fee_to_validator = total_fees` (инвариант);
- multidimensional v1: compute-gas + data-gas (blobs) — отдельные маркеты.

### 7.3 Staking

- min stake 1000 UFC, max 5% от total stake, delegation с комиссией,
  epoch-ротация, slashing (§3.5); доход = tail emission + комиссий шардов.

### 7.4 MEV mitigation

- leaderless ordering раундов (структурно) + VRF rotation;
- threshold encryption mempool — SCIP-gated research (наследование);
- rollup-секвенсор: ordering-обязательство (commitment) публикуется в DAG до
  исполнения; нарушение → slash.

### 7.5 Rollup/channels экономика

- DA-fee за blobs стимулирует вынос объёма в rollup;
- channel: открытие/закрытие — обычные L1-fee; off-chain updates — бесплатны;
  это делает ACP micropayments экономически целесообразными (тысячи расчётов
  в секунду между агентами без on-chain нагрузки).

---

## 8. Governance (UFIP)

Стадии UFIP: Idea → Draft → Review → On-chain signaling (BLS-аттестация
валидаторов) → Activation threshold (≥75% stake за 2 эпохи) → Activation
epoch → Finalized. Формат и hard-fork-политика — наследование Strangecoin §8.

Изменения, требующие UFIP: число шардов K, включение фазы B (Cerberus
certificates), параметры rollup-моста, threshold encryption, смена curve/VM,
размер комитета, slashing-таблица, state expiry.

---

## 9. Модульная карта (workspace)

```
UltraFasterCoin/
├── crates/
│   ├── ufc-core/          # serialize, consensus-rules, dag-rules, shard-rules,
│   │                      # channel-rules, rollup-rules, state, vm-traits,
│   │                      # economics, governance, escrow (0 I/O)
│   ├── ufc-vm-wasm/       # wasmi runtime, host functions, gas, precompiles
│   ├── ufc-dag/           # Narwhal-слой: worker/primary/rounds/certificates
│   ├── ufc-bft/           # Bullshark ordering, finality, fallback
│   ├── ufc-shard/         # shard-manager, receipts, resharding, re-validation
│   ├── ufc-rollup/        # sequencer, zkVM integration, bridge, prover client
│   ├── ufc-channels/      # channel manager, dispute engine, ACP integration
│   ├── ufc-net/           # Noise transport, protocol codecs, peer scoring,
│   │                      # discovery, sync, ACP wire handlers
│   ├── ufc-storage/       # RocksDB, schema, migrations, snapshots, pruning
│   ├── ufc-wallet/        # secp256k1, BLS, HD, keystore, key isolation
│   ├── ufc-node/          # сборка узла: runtime, EventBus, конфигурация
│   ├── ufc-api/           # JSON-RPC (eth_*/ufc_*/agent_*), CLI, WS
│   ├── ufc-mcp/           # MCP server (tools/resources, transports)
│   ├── ufc-indexer/       # GraphQL + activity index (agents, channels, rollup)
│   ├── ufc-sdk/           # Rust + TS + Python SDK (wallet, acp, mcp, channels)
│   └── ufc-ui/            # design system, egui launcher, screens
├── tools/
│   ├── devnet/            # anvil-аналог: multi-node local DAG network
│   ├── explorer/          # web SPA
│   ├── agent-console/     # web SPA (ACP/escrow/channels/MCP)
│   ├── faucet/            # faucet service + web UI
│   ├── prover/            # zk-prover service (Stage 8)
│   └── fuzz/              # cargo-fuzz targets
├── docs/
│   ├── ADR/               # Architecture Decision Records
│   ├── UFIP/              # Improvement Proposals
│   ├── spec/              # wire_format, dag_consensus.tla, shard_spec,
│   │                      # acp_messages, mcp_server, ui_professional
│   ├── security/          # THREAT_MODEL.md, AUDIT_REPORTS/, BOUNTY.md
│   └── agents/            # agent_integration, cookbook
├── Cargo.toml             # workspace
├── ARCHITECT.md           # этот документ
└── ROADMAP.md             # дорожная карта
```

### 9.1 Правила зависимостей между крейтами

```
ufc-core (0 I/O, 0 внешних зависимостей кроме crypto primitives)
    ▲
ufc-vm-wasm, ufc-dag, ufc-bft, ufc-shard, ufc-rollup, ufc-channels,
ufc-net, ufc-storage, ufc-wallet   (каждый зависит только от core)
    ▲
ufc-node (собирает всё вместе)
    ▲
ufc-api, ufc-mcp, ufc-indexer, ufc-ui
    ▲
ufc-sdk, tools/devnet, tools/explorer, tools/agent-console
```

- `ufc-dag` не знает про ordering; `ufc-bft` не знает про dissemination;
- `ufc-shard` содержит только правила поверх core-rules; оркестрацию
  per-shard DAG/ordering выполняет `ufc-node`, компонующий `ufc-dag` +
  `ufc-bft` + `ufc-shard` (крейт-зависимость shard → dag/bft запрещена);
- `ufc-rollup` и `ufc-channels` — надстройки над core-rules; их API-фасад
  предоставляет `ufc-node` (зависимость `ufc-api → ufc-node`, не наоборот);
- api/mcp/ui — потребители node, никогда не внутренностей.

---

## 10. Типы узлов

Один бинарник `ufc-node`, режим в конфиге (`node_mode`):
- **validator** — primary + workers, участие в DAG/ordering (+ шарды по
  назначению);
- **full** — валидация + исполнение, без подписей консенсуса;
- **light** — beacon headers + witnesses (верификация без полного state);
- **archival** — полная история + все шарды + receipts (для indexer).

Отдельные сервисы (не режимы `ufc-node`):
- **rollup-prover** — `tools/prover/`;
- **faucet/indexer** — отдельные процессы.

---

## 11. Anti-goals (что мы НЕ делаем)

| Anti-goal | Причина |
|-----------|---------|
| PoW или hybrid PoW | UFC стартует сразу BFT-DAG; PoW несовместим с instant finality |
| Hashgraph virtual voting как основной механизм | дублирует сертификатную логику, хуже bandwidth/GC (ADR-0001) |
| Синхронное шардирование с lock-фазой | Cerberus-style равномерное исполнение — целевое состояние; lock-фазы не вводятся |
| Optimistic rollup как основной | 7-дневные задержки ломают agent micropayments (ADR-0004) |
| `serde_json` в consensus-путях | каноническая бинарная сериализация |
| On-chain agent registry / отдельная кривая для агентов | агент = EOA; совместимость с MetaMask/Ledger (наследование) |
| Custom LLM-plugin протокол | MCP — единый стандарт |
| Hand-written crypto primitives | только audited crates (`secp256k1`, `blst`, `ed25519-dalek`, `snow`) |
| Block-STM на старте | сначала корректное последовательное исполнение per shard; параллелизм — отдельный UFIP |
| State rent как обязательная фича | statelessness + witnesses + pruning достаточно |
| Secret в config | только keystore |
| `println!` | `tracing` structured logging |
| Timeline-обязательства в ROADMAP | последовательность зависимостей, Definition of Done (наследование) |

---

## 12. Открытые вопросы (статус ADR/UFIP)

1. **Коммит-правило Bullshark-варианта** — закрыт: ADR-0002 (Bullshark
   fast/slow path + Jolteon/HotStuff fallback).
2. **Размер комитета и число шардов на старте** — закрыт: ADR-0003 (N=40,
   K=4; изменение — через UFIP).
3. **zkVM выбор** — закрыт: ADR-0004 (RISC-V-based zkVM, SP1/RISC Zero класс).
4. **DA-структура** — закрыт: ADR-0004 (blobs в Narwhal-батчах, blobs as
   first-class через сертификаты `2f+1`).
5. **Threshold encryption**: нужен ли на старте или leaderless ordering
   достаточно? — открыт, UFIP (реализация UFIP-gated).
6. **Модель state expiry** в шардированной цепи (per-shard TTL?) — открыт,
   UFIP.
7. **Каналы: TTL закрытия (challenge epochs)** — закрыт: ADR-0005 (T=2 эпохи;
   лимит открытых каналов per account — UFC-145).
8. **Shared sequencing для rollup v2** (через DAG) — открыт: направление
   зафиксировано ADR-0004, UFIP draft — UFC-135.

---

## 13. Чек-лист соответствия (для PR review)

```
[ ] Чистое ядро: core — 0 I/O, новые rules-модули покрывают DAG/shard/channel/rollup
[ ] Инварианты 1–30 enforce (см. §5)
[ ] Threat model: PR добавляет новый вектор? Митигация добавлена (§6)
[ ] Availability ≠ Ordering: нет исполнения до Certificate
[ ] Equivocation guard на месте; slash-сигналы типизированы
[ ] Beacon содержит state_roots + receipt counters
[ ] Receipt exactly-once (receipt_id per (src,dst))
[ ] Channel seq-монотонность + challenge period
[ ] Rollup: validity proof до изменения моста; blob DA через сертификат
[ ] EventBus для всех асинхронных событий (нет Mutex-polling)
[ ] Protocol codecs: versioned, golden-векторы, fuzz target
[ ] Storage: schema versioned + migrations
[ ] Wallet: Operator/Agent keystore split
[ ] API/MCP/ACP: typed stubs, детерминизм, подпись ответов
[ ] UI: WCAG AA gate, i18n parity
[ ] Anti-goals respected (§11)
[ ] Tests: unit + proptest + integration (multi-validator DAG, cross-shard,
    rollup bridge, channel dispute)
[ ] CI: clippy -D warnings, 3 платформы
[ ] Документация: ADR для решений, UFIP для consensus-изменений
```

---

## 14. AI Agent orientation (наследование Strangecoin §19)

**Позиционирование:** UFC — криптовалюта для ИИ-агентов с instant finality и
micropayments-инфраструктурой. Агент — любой EOA; консенсус не знает про
агентов. Всё наследуется из Strangecoin ADR-0028/0029/0030 и переносится в
UFC ADR-0010..0012:

1. **Agent identity = wallet identity** (secp256k1, HD `m/44'/1234'/<agent_id>'`,
   sub-agents, rotating session keys).
2. **Chain state для машины через MCP** — tools/resources UFC (`chain://round/{r}`,
   `chain://shard/{s}`, `chain://channel/{id}`); детерминизм + подпись ответов.
3. **ACP без центра** — negotiate/task/settle/revoke поверх Noise + relay через
   `agent_acpSend`; lifecycle `NEGOTIATED → TASKED → SETTLED | REVOKED | TIMEOUT`.
4. **Расчёты агентов двухуровневые**: on-chain escrow (для спорных/крупных) и
   payment channels (для micropayments, тысячи расчётов/сек без on-chain tx) —
   это новое относительно Strangecoin и главный UFC-дифференциатор для агентов.
5. **Batched tx + paymaster** — WASM-контракты + AA (Stage 5+), без consensus-
   изменений.
6. **Agent SDK** Rust + TS + Python: wallet, sign, submit, MCP/ACP/channels
   helpers, agent devnet (`tools/devnet/` с N агентами и funded channels).

Инварианты #23–#26 и угрозы V-MCP/ACP наследуются; новый вектор: channel
spam (агент открывает тысячи каналов → min deposit + per-account channel limit).

---

## 15. UI orientation (наследование Strangecoin ADR-0031/0036)

- единый design system (`tokens.toml` → egui tokens.rs + web tokens.css),
  i18n en/ru/zh из одного источника, WCAG AA CI-gate;
- desktop launcher (egui) — тонкий клиент над api;
- web-SPA: explorer (rounds/certificates/shards/channels/rollup), agent console
  (ACP inspector, escrow/channel lifecycle, MCP playground), faucet, docs site
  (mdBook, ADR/UFIP indexes);
- честность UI: недоступные данные — explicit «unavailable», не фиктивные.

---

## 16. Связь с другими документами

- `ROADMAP.md` — дорожная карта (стадии 0–9, DoD, ADR-развилки);
- `docs/ADR/` — решения: ADR-0001 (Narwhal vs Hashgraph), ADR-0002 (Bullshark
  vs Jolteon/HotStuff), ADR-0003 (Nightshade фаза A / Cerberus фаза B),
  ADR-0004 (zk-rollup + DA), ADR-0005 (channels), ADR-0006..0009 (крипто/VM/
  state/net — наследование Strangecoin), ADR-0010..0013 (agents/UI —
  наследование Strangecoin ADR-0028..0031/0036);
- `docs/spec/dag_consensus.tla` — TLA+ спецификация DAG-консенсуса;
- `docs/security/THREAT_MODEL.md` — детальный STRIDE (расширение §6);
- `analytics/BACKLOG.md` — сквозной бэклог (создаётся на Stage 0).
