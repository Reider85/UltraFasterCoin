# ROADMAP.md — Путь UltraFasterCoin к целевой архитектуре

**Версия документа:** 1.0
**Дата:** 2026-12-10
**Цель:** определить последовательность стадий от пустого репозитория до целевой
архитектуры `ARCHITECT.md` (DAG-mempool Narwhal + BFT-упорядочивание Bullshark +
шардирование Nightshade/Cerberus + zk-rollup/каналы + agent-native слои).

## Введение

Проект наследует методологию Strangecoin (`analytics/ROADMAP.md`, ADR-0028..0031,
BACKLOG-практики) и её agent-native/UI-решения, но с нуля проектируется под
высокопроизводительный DAG-консенсус и шардирование. Отличия от Strangecoin
ROADMAP:

- нет PoW-фазы и strangler-миграции — greenfield, каждый компонент сразу в
  собственном крейте workspace (§9 ARCHITECT.md);
- вместо поэтапного «созревания сети» — сразу проектируется DAG-mempool и
  BFT-ordering (Stage 2–3);
- шардирование (Stage 7) и rollup/каналы (Stage 8) — полноценные стадии, а не
  research-заметки;
- dev-experience и agent/UI-слои (Stage 5; UI-фундамент вынесен в Stage 0 по
  решению мейнтейнера — `analytics/prompt-stage0.md` §2) идут **до**
  шардирования, чтобы testnet-экосистема (SDK, devnet, MCP/ACP, explorer)
  тестировала шардирование и rollup как готовые продукты, а не лабораторные
  прототипы.

## Принципы планирования

1. **Без timeline.** Последовательность зависимостей, не даты. Стадия закрыта
   по Definition of Done, не по календарю (наследование Strangecoin).
2. **Hard dependencies.** Каждая стадия имеет явные preconditions.
3. **Activation epoch для consensus-изменений.** После Stage 0 (genesis freeze
   testnet) любые изменения правил — через UFIP + activation epoch.
4. **Crate-per-subsystem с первого дня.** Нет монолита: каждый Stage lands
   компоненты сразу в целевые крейты workspace (§9 ARCHITECT.md).
5. **Security-first.** Threat model, TLA+, fuzzing, reproducible builds,
   bug bounty — с Stage 0.
6. **Definition of Done per stage** — явные критерии.
7. **Honesty.** Нереализованное — typed-заглушка, никаких фиктивных данных
   (наследование BACKLOG-практики Strangecoin).
8. **One ADR per architectural decision.**

## Карта зависимостей

```
Stage 0: Фундамент (license, CI, serialize, wallet, genesis, threat model, TLA+, UI-фундамент)
   │
   ├──▶ Stage 1: Ядро + WASM VM + SMT state (single-validator)
   │        │
   │        ├──▶ Stage 2: DAG-mempool (Narwhal: workers/primary/certificates, BLS)
   │        │        │
   │        │        └──▶ Stage 3: BFT-ordering (Bullshark) + finality + devnet
   │        │                 │
   │        │                 ├──▶ Stage 4: Storage/RocksDB + witnesses + snapshot + pruning
   │        │                 │        │
   │        │                 │        └──▶ Stage 6: Экономика (staking, fee market, MEV)
   │        │                 │
   │        │                 └──▶ Stage 5: Dev-experience + AI agents (MCP/ACP/agent_*/SDK/UI)
   │        │                          │
   │        │                          └──▶ Stage 7: Шардирование (Nightshade A → Cerberus B)
   │        │                                   │
   │        └──────────────────────────────────▶ Stage 8: Rollup (zkVM) + Channels
   │                                            │
   └──▶ [Сквозные треки: Security, Governance, Docs, Ops]
                                             └──▶ Stage 9: Formal verification + Audit
```

**Жёсткие зависимости:**
- Stage 1 → Stage 0 (ядро без serialize/wallet невозможен).
- Stage 2 → Stage 1 (DAG рассылает tx, которые валидирует core).
- Stage 3 → Stage 2 (ordering без сертификатов бессмыслен).
- Stage 4 → Stage 3 (storage проектируется под финализированный DAG).
- Stage 5 → Stage 1 + Stage 3 (SDK/devnet/MCP поверх работающего консенсуса).
- Stage 6 → Stage 4 (staking state в RocksDB) + Stage 5 (fee-инструменты).
- Stage 7 → Stage 3 + Stage 5 (шардирование поверх DAG и с готовым devnet).
- Stage 8 → Stage 1 (VM) + Stage 3 (DA через сертификаты); каналы дополнительно
  → Stage 5 (ACP интеграция).
- Stage 9 → Stage 7 + Stage 8 (аудит финальной поверхности).

**Мягкие зависимости:** Stage 4 и Stage 5 — параллельны; Stage 8 может
начинаться параллельно с Stage 7 (VM и DA готовы после Stage 3).

---

## Этап 0 — Фундамент

### Цели

Запустить разработку с первого дня по правилам: каноническая сериализация,
подписанный wallet, детерминированный генезис, CI, threat model, TLA+ skeleton.

### Зависимости

- Пустой репозиторий (LICENSE Apache-2.0 уже в корне).

### Задачи

- [ ] Workspace: crates skeleton (`ufc-core`, `ufc-net`, `ufc-storage`,
      `ufc-wallet`, `ufc-node`, `ufc-api`) с правилами зависимостей
      (ARCHITECT §9.1), `clippy -D warnings`, CI на 3 платформах.
- [ ] `ufc-core/serialize.rs`: каноническая бинарная кодировка tx/genesis,
      `txid` (blake3), `format_version`, golden-векторы.
- [ ] `ufc-wallet`: secp256k1 ECDSA, подпись канонических байтов; keystore
      AES-256-GCM + PBKDF2 ≥210k; `OperatorKeystore`/`AgentKeystore` split;
      HD BIP-39/44 (`m/44'/1234'/...`), bech32 `ufc1/tufc1/rufc1`.
- [ ] Replay protection: `chain_id` (mainnet=1, testnet=2, regtest=3); nonce
      строго монотонный.
- [ ] Детерминированный генезис: `genesis.json`, `EXPECTED_GENESIS_HASH`,
      pre-mint cap + параметры tail emission.
- [ ] Лимиты: `MAX_TX_SIZE/MAX_MESSAGE_SIZE/MAX_BATCH_TXS`; length-prefixed
      framing с проверкой до аллокации; `tracing` structured logging.
- [ ] Typed errors (`error.rs`), EventBus skeleton.
- [ ] `docs/security/THREAT_MODEL.md` (STRIDE, векторы 1–28 из ARCHITECT §6);
      `docs/spec/dag_consensus.tla` skeleton (safety: no conflicting certs
      finalized; liveness).
- [ ] Reproducible builds: cosign + SLSA provenance в release CI.
- [ ] Тесты: proptest на serialize/wallet; integration `genesis`,
      `keystore`, `framing`.
- [ ] `analytics/BACKLOG.md` создан по образцу Strangecoin (статусы, ADR/spec
      cross-links, no orphan items).
- [ ] README.md: позиционирование UFC (DAG + BFT + sharding + rollup +
      agent-native), ссылки на ARCHITECT/ROADMAP.
- [ ] UI-фундамент (вынесен из Stage 5 по решению мейнтейнера, см.
      `analytics/prompt-stage0.md` §2): design system `tokens.toml` → egui
      tokens + web tokens.css; i18n en/ru/zh + WCAG AA CI-gate; egui launcher
      skeleton; web-SPA explorer skeleton (`UFC-174..177`).

### Definition of Done

- [ ] `cargo test` + `clippy -D warnings` green на 3 платформах.
- [ ] Golden-векторы сериализации защищают кодировку.
- [ ] Wallet round-trip (sign/verify/replay-reject) протестирован.
- [ ] Genesis hash детерминирован и сверяется.
- [ ] Threat model + TLA+ skeleton написаны и ревьюнуты.
- [ ] Reproducible builds в CI.
- [ ] ADR-0006 (secp256k1+BLS — наследование Strangecoin ADR-0001/0003),
      ADR-0012 (UFIP governance), ADR-0009 (Noise/собственный стек).
- [ ] UI-фундамент Stage 0: tokens codegen + паритет, i18n parity, WCAG AA
      contrast gate, egui launcher skeleton, web-SPA explorer skeleton +
      axe-gate (`UFC-174..177`); `UFC-095..098` остаются в Stage 5.
- [ ] Changelog: `0.1.0 — foundation`.

### Риски

- TLA+ skeleton выявит противоречия в commit-rule — желаемый outcome, правка
  до Stage 3.
- Затяжка на фундаменте — осознанный trade-off: Stage 0 дешевле любого
  консенсус-инцидента.

---

## Этап 1 — Ядро + WASM VM + SMT state

### Цели

Чистое ядро с полным исполнением транзакций и контрактами на одном валидаторе
(последовательный режим, без сети): правила, state, VM, receipts.

### Зависимости

- Stage 0 закрыт.

### Задачи

- [ ] `ufc-core/state.rs`: SMT, `apply_block/unapply_block` (чистые),
      `state.root_after(block) == block.state_root`.
- [ ] Witness v2: `prove_storage/verify_storage_proof`, code preimages
      (`blake3(code)==code_hash`), stateless verify (наследование
      Strangecoin S4-res-P03).
- [ ] `ufc-vm-wasm`: wasmi, host functions (secp256k1_verify, bls_verify,
      blake3, keccak, storage_read/write, call/delegatecall/staticcall,
      block_context, gas_left, emit_log), precompiles (ecrecover, sha256,
      keccak, blake3, bls_aggregate, modexp), gas metering (instruction
      counting + host weights), limits (code 24KB, storage 1MB, depth 1024),
      reentrancy guard, JSON ABI.
- [ ] Tx-типы: `transfer` / `create` / `call` / `blob` (blob — заготовка DA
      для Stage 8) / `stake_deposit` / `stake_withdraw`.
- [ ] Receipts: `Receipt { gas_used, logs, status }`, неизменность.
- [ ] `ufc-core/economics.rs`: fixed block gas limit, `min_relay_fee` (фаза 0);
      tail emission formula `block_reward_at_epoch`.
- [ ] `ufc-core/governance.rs`: `consensus_version`, activation epoch
      механизм, UFIP struct.
- [ ] Differential testing: wasmi vs wasmtime (same result).
- [ ] cargo-fuzz targets: serialize, vm host functions, gas metering.

### Definition of Done

- [ ] Single-node regtest: полный цикл tx → block → state → receipt.
- [ ] Контракты deploy/call работают; gas корректно расходуется.
- [ ] Witness v2 verify_block_stateless проходит (light-client тест).
- [ ] Fuzzing: 0 crashes за 7 дней на новых targets.
- [ ] ADR-0007 (WASM/wasmi — наследование), ADR-0008 (SMT + witness v2,
      ZK-friendly), ADR-0014 (gas metering), ADR-0015 (precompiles).
- [ ] Changelog: `0.2.0 — core + VM + state`.

### Риски

- zk-совместимость SMT-хэшей: если blake3-гаджеты в zkVM дороги — запасной
  вариант Poseidon-friendly дерево для rollup-трекинга (ADR-0008 amendment).

---

## Этап 2 — DAG-mempool (Narwhal-слой)

### Цели

Реализовать dissemination и availability: workers/primary, батчи, сертификаты
кворума, rounds. Начиная с этой стадии сеть — BFT (комитет 4–10 валидаторов
regtest/testnet).

### Зависимости

- Stage 1 закрыт.

### Задачи

- [ ] `ufc-dag/worker.rs`: приём tx от api, батчи ≤MAX_BATCH_TXS, dissemination.
- [ ] `ufc-dag/primary.rs`: DagBlock{round, batch_hashes, certs[r-1]}, сбор
      подписей → Certificate (BLS-агрегат 2f+1).
- [ ] `round_manager.rs`: счётчик раундов, тайм-ауты пустых раундов, GC
      батчей (commit + 3 раунда).
- [ ] `cert_store.rs`: content-addressed хранение, LRU + RocksDB backing.
- [ ] `equivocation_guard.rs`: обнаружение double-propose, типизированный
      slash-сигнал (исполнение слэшинга — Stage 6).
- [ ] `ufc-net`: DAG-сообщения (`DAG_BATCH/DAG_BLOCK/DAG_VOTE/DAG_CERT`),
      codecs с golden-векторами, rate limiting per message-type, Noise XX.
- [ ] Комитет конфигурируется genesis/UFIP; BLS12-381 ключи валидаторов
      (registration tx).
- [ ] Тесты: 4/7/10 валидаторов, byzantine primary (equivocation, бездействие),
      partition-восстановление.

### Definition of Done

- [ ] Любая tx у честного валидатора попадает в certified-блок (property test
      с f Byzantine из 3f+1).
- [ ] Certificates верифицируются всеми узлами; equivocation обнаруживается.
- [ ] GC не теряет данные, нужные ordering (окно ≥3 раунда после коммита).
- [ ] Throughput smoke: ≥10k tx/s на 7 валидаторах локального devnet (запись в
      `docs/ops/benchmarks.md`).
- [ ] ADR-0001: Narwhal-style DAG vs Hashgraph (virtual voting отклонён).
- [ ] Changelog: `0.3.0 — DAG mempool`.

### Риски

- Bandwidth-рост при больших батчах — mitigation: adaptive batch size,
  erasure-coded dissemination (research, не blocker).
- BLS агрегация стоимость — caching, batch verify.

---

## Этап 3 — BFT-ordering (Bullshark) + финальность + devnet

### Цели

Детерминированное упорядочивание certified-блоков, финальность за 2 раунда,
multi-validator devnet, световые клиенты.

### Зависимости

- Stage 2 закрыт.

### Задачи

- [ ] `ufc-bft/ordering.rs`: fast path (лидер над 2f+1 cert'ами r) / slow path
      (асинхронный период); детерминированный линейный лог
      `(round, commit_rule, dag_block_id)`.
- [ ] VRF leader selection пропорционально стейку.
- [ ] `finality.rs`: `FinalizedEvent`, light-client proof format (beacon
      headers + cert).
- [ ] Fallback Jolteon/HotStuff (линейный режим) — за feature flag, только для
      деградации (ADR-0002 amendment).
- [ ] `ufc-node`: сборка validator-ноды; `tools/devnet/`: one-command
      multi-validator local DAG network (`ufc devnet start --validators N`).
- [ ] Sync engine: докачка DAG после checkpoint; разрыв цикла net↔ordering.
- [ ] TLA+ model-checking (TLC): commit-rule safety/liveness на малых моделях.
- [ ] Тесты: reorg невозможен после финальности; partition → slow path recovery;
      leader equivocation → slash-сигнал.

### Definition of Done

- [ ] Финальность: ≤2 раунда на healthy devnet (P95 < 1 сек, записано в
      benchmarks).
- [ ] Все честные узлы — byte-identical линейный лог (property test).
- [ ] Devnet 7 валидаторов + 3 агент-аккаунта: tx → finalized → balance.
- [ ] TLC model-checking passes.
- [ ] ADR-0002: Bullshark (fast/slow path) vs Jolteon/HotStuff-only.
- [ ] Changelog: `0.4.0 — BFT ordering + finality + devnet`.

### Риски

- Commit-rule баг — mitigation: TLA+ до кода, differential fuzz между
  реализацией и reference-моделью (mini-interpreter).
- Leader rotation атаки — monitoring stale/timeout rate.

---

## Этап 4 — Storage, sync, indexer-база

### Цели

RocksDB schema для DAG/beacon/шардов, snapshot sync, witness wire relay,
pruning — подготовка к шардированию и dev-experience.

### Зависимости

- Stage 3 закрыт.

### Задачи

- [ ] `ufc-storage`: CF `beacon/dag/batches/certs/blobs/transactions/nonces/
      meta/peers`; `schema.rs` KeyPrefix; `migrations.rs`.
- [ ] Snapshot sync per beacon (+ per shard placeholder); witness wire relay
      (`GET_WITNESS/WITNESS`, capability negotiation — наследование
      Strangecoin S4-res-P01/P02).
- [ ] Pruning: state старше N эпох; archival-режим.
- [ ] Indices: address→balance, txid→round, batch_id→cert.
- [ ] Метрики Prometheus (peers, rounds/s, cert latency, mempool, GC backlog).
- [ ] Crash-recovery тесты (kill -9 между commit и persist).

### Definition of Done

- [ ] Новый узел синхронизируется через snapshot без полной истории.
- [ ] Light client верифицирует финальность по beacon + witness по сети.
- [ ] Pruning уменьшает диск; archival остаётся полным.
- [ ] ADR-0016 (storage schema), ADR-0017 (snapshot/witness wire).
- [ ] Changelog: `0.5.0 — storage + sync`.

---

## Этап 5 — Dev-experience + AI agents (наследование Strangecoin Stage 4)

### Цели

Вся экосистема, которая делала Strangecoin agent-native L1, переносится на UFC:
JSON-RPC eth_*/ufc_*/agent_*, MCP, ACP, SDK Rust/TS/Python, agent devnet,
профессиональный UI + web-SPA. Это «максимально похожие» решения UI и агентов.

### Зависимости

- Stage 1 (VM) + Stage 3 (консенсус + devnet) закрыты; Stage 4 параллельно.

### Задачи

**JSON-RPC (crate `ufc-api`):**
- [ ] `eth_*`-совместимость (MetaMask smoke test).
- [ ] `ufc_*`: getRound, getCertificate, getShardStateRoot (stub до Stage 7),
      getReceiptStatus, getChannel (stub до Stage 8), getRollupBatch (stub),
      getFinality.
- [ ] `agent_*` — полный набор наследования Strangecoin AI-P04/P06/P09:
      agent_getSession (двухшаговый challenge), agent_signAndSubmitBatch,
      agent_sponsorTx (typed stub), agent_estimateTaskCost, agent_getActivity,
      agent_acpSend; permission matrix; height-based TTL.

**MCP (crate `ufc-mcp`, наследование ADR-0029):**
- [ ] Tools/resources из ARCHITECT §3.13 (`chain://round/{r}`,
      `chain://shard/{s}` stub, `chain://channel/{id}` stub); stdio + HTTP+SSE;
      детерминизм + подпись node-identity; pagination + session auth
      (наследование AI-P07).

**ACP (в `ufc-net` + `ufc-api`, наследование ADR-0030):**
- [ ] `ACP_NEGOTIATE/TASK/SETTLE/REVOKE`, escrow режим onchain (channel-режим —
      Stage 8), lifecycle state machine persisted (`NEGOTIATED → TASKED →
      SETTLED | REVOKED | TIMEOUT`), replay protection, rate limit.

**SDK (crate `ufc-sdk`):**
- [ ] Rust + TS (ts-rs codegen) + Python: wallet, sign, submit, MCP-client,
      ACP-client; cookbook `docs/agents/cookbook.md`.

**Devnet/faucet:**
- [ ] `ufc devnet start --validators N --agents M --fund UFC` — one-command
      local DAG network с funded агентами (наследование AI-P05).
- [ ] Faucet: отдельный процесс, HD hot wallet, квоты, captcha seam, web UI.

**UI (crate `ufc-ui`, наследование ADR-0031/0036; фундамент — Stage 0, `UFC-174..177`):**
- [ ] UI expansion: компоненты и экраны Stage 5, расширение i18n и WCAG AA
      gate на все экраны (фундамент tokens/i18n/contrast — `UFC-174/175`).
- [ ] egui launcher: реальные данные для wallet, node dashboard
      (rounds/certificates/committee), agent activity, tx/round detail,
      settings (skeleton — `UFC-176`).
- [ ] Web-SPA (SolidJS+Vite+TS): подключение к `ufc-api`, explorer
      (rounds/certs/batches/shards), agent console (ACP inspector, escrow
      lifecycle, MCP playground), faucet, docs site (mdBook) (skeleton —
      `UFC-177`).
- [ ] Indexer (crate `ufc-indexer`): GraphQL + activity index (agents, ACP,
      batches).

### Definition of Done

- [ ] MetaMask отправляет tx (eth_* smoke).
- [ ] MCP: mcp-cli читает `chain://round/{r}`, вызывает get_balance — output
      детерминирован.
- [ ] ACP: two-agent сессия negotiate → task → settle (escrow txid реален,
      replay отклонён, lifecycle Timeout sweep работает).
- [ ] `agent_*` live (без fixture-данных; stubs — typed).
- [ ] SDK cookbook проходит (Rust + TS + Python).
- [ ] Devnet multi-validator + multi-agent e2e (3 агента, ACP task chain).
- [ ] UI: все экраны WCAG AA; web-SPA i18n parity; honest unavailable-маркеры.
- [ ] ADR-0010 (agent orientation — наследование ADR-0028), ADR-0011 (MCP/ACP —
      наследование 0029/0030), ADR-0013 (UI — наследование 0031/0036).
- [ ] Changelog: `0.6.0 — dev-experience + agents`.

### Риски

- MCP/ACP spec churn — пиновать версии (наследование ADR-0029 amendment 14
  практики).
- egui a11y ограничения — roadmap fallback: Tauri+Web (решение через ADR-0013
  amendment, как в Strangecoin).

---

## Этап 6 — Экономика и validator-слой

### Цели

Staking, slashing в консенсусе, fee market фазы 1, MEV-минимизация, UFIP
on-chain signaling.

### Зависимости

- Stage 4 + Stage 5 закрыты.

### Задачи

- [ ] Staking: депозиты/выводы, delegation, epoch ротация комитета, VRF.
- [ ] Slashing enforcement: double-propose, invalid cert, downtime, fork-signing;
      whistleblower rewards; max stake per validator 5%.
- [ ] EIP-1559-аналог per committee: base_fee ↔ загрузка; fee_burned +
      fee_to_validator = total_fees.
- [ ] Tail emission активация по формуле (по достижении pre-mint cap —
      параметр генезиса).
- [ ] UFIP on-chain signaling: BLS-аттестация UFIP-hash, threshold 75% за 2
      эпохи, activation epoch.
- [ ] MEV: leaderless-порядок (уже структурно) + опциональный threshold
      encryption mempool — design ADR, реализация UFIP-gated.

### Definition of Done

- [ ] Epoch-ротация: комитет меняется, beacon-чекпоинт подтверждён новым
      комитетом, узлы продолжают консенсус без ручного вмешательства.
- [ ] Slash: каждый сценарий покрыт интеграционным тестом.
- [ ] Fee invariant enforced; base_fee корректируется (test).
- [ ] UFIP signaling e2e на devnet.
- [ ] ADR-0018 (staking/slashing), ADR-0019 (fee market), ADR-0020 (UFIP
      signaling).
- [ ] Changelog: `0.7.0 — economics + validators`.

---

## Этап 7 — Шардирование (Nightshade фаза A → Cerberus фаза B)

### Цели

Горизонтальный масштаб state: beacon-комитет + K шардов, cross-shard receipts,
resharding. Фаза B (Cerberus confirmation certificates) — отдельным UFIP.

### Зависимости

- Stage 3 + Stage 5 закрыты; Stage 6 закрыт (шардирование меняет economics
  пер-шард).

### Задачи

**Фаза A (Nightshade-style):**
- [ ] `ufc-shard`: shard committees (пересечение с beacon разрешено),
      per-shard DAG-mempool сабсеты.
- [ ] Beacon: state_roots[shard] + receipt counters в каждом beacon-блоке.
- [ ] Cross-shard: 2-phase receipts (инвариант #7: receipt_id per (src,dst)),
      принудительное включение pending receipts, лимит глубины цепочек.
- [ ] Hidden-shard защита: beacon re-validation sampling (инвариант #27).
- [ ] Light client: per-shard witnesses, агрегат в beacon.
- [ ] Resharding: split по account-prefix через beacon-чекпоинт + UFIP.
- [ ] Devnet: K=4 шарда, cross-shard e2e (transfer A→B→C через 2 шарда).
- [ ] Метрики: receipt latency, per-shard throughput.

**Фаза B (Cerberus-style) — UFIP-gated:**
- [ ] Shard-confirmation certificates (read-set/write-set), конфликтующие
      блоки не коммитятся; снятие 2-phase ожидания.

### Definition of Done

- [ ] Cross-shard tx финализируется; receipt исполняется ровно один раз
      (property test с дублированием/потерей receipts).
- [ ] Throughput масштабируется ~линейно по K (benchmarks, 2 значения K).
- [ ] Resharding e2e на devnet (K=4 → 8).
- [ ] ADR-0003: Nightshade фаза A / Cerberus фаза B; ADR-0021 (receipt
      протокол); ADR-0022 (resharding).
- [ ] Changelog: `0.8.0 — sharding phase A`.

### Риски

- Cross-shard latency — mitigation: batching receipts, optimistic co-location
  горячих пар контрактов (UFIP).
- Сложность фазы B — не blocker: фаза A самодостаточна.

---

## Этап 8 — Rollup (zkVM) + Channels

### Цели

Масштаб сверх L1 и micropayments: zk-rollup с shared-DA и payment/state
channels для ACP-агентов.

### Зависимости

- Stage 1 (VM) + Stage 3 (DA через сертификаты) закрыты; для channels — Stage 5
  (ACP) закрыт. Параллельно с Stage 7.

### Задачи

**Rollup (crate `ufc-rollup`, ADR-0004):**
- [ ] `blob` tx: DA через Narwhal-сертификаты (data-fee market).
- [ ] zkVM интеграция (prover — `tools/prover/`, отдельный сервис): proof
      исполнения RollupBatch; L1 bridge (precompile + WASM-контракт) верифицирует.
- [ ] Sequencer v1 (single, с ordering-обязательством в DAG + slash за
      нарушение) → v2 shared sequencing (UFIP).
- [ ] Bridge: BridgeDeposit/BridgeWithdraw; deposit мгновенно, вывод по proof.
- [ ] Forced-inclusion exit hatch (защита от censoring секвенсора).
- [ ] Differential testing zkVM vs wasmi (same result на корпусе контрактов).

**Channels (crate `ufc-channels`, ADR-0005):**
- [ ] ChannelOpen/Update/Close/Dispute; seq-монотонность, challenge period
      (T эпох), инварианты #19/#20.
- [ ] State-channel режим (app-state в update).
- [ ] ACP интеграция: `ESCROW_MODE = channel`; `agent_channelOpen/Pay/Close`
      RPC; settlement ACP_SETTLE по channel seq.
- [ ] Paymaster-канал: спонсирование gas агентам через канал.
- [ ] Per-account channel limit + min deposit (анти channel-spam).
- [ ] UI: channel-экраны в explorer/agent-console (lifecycle, dispute status).

### Definition of Done

- [ ] Rollup: deposit → batch → proof → verify → withdraw e2e на devnet;
      invalid proof отвергается.
- [ ] Forced inclusion работает при отключённом секвенсоре.
- [ ] Channel: 10k updates off-chain → cooperative close 1 tx; dispute по
      stale-state отклоняется.
- [ ] ACP channel-settlement e2e: 2 агента, 1000 micropayments без on-chain tx.
- [ ] ADR-0004 (zk-rollup + DA blobs), ADR-0005 (channels + ACP).
- [ ] Changelog: `0.9.0 — rollup + channels`.

### Риски

- zkVM cost/latency — mitigation: инкрементальные proof, batching, prover-
  marketplace (research).
- Channel dispute UX — mitigation: cooperative-close по умолчанию в SDK.

---

## Этап 9 — Security, formal verification, audit

### Цели

Финальная верификация всей поверхности перед mainnet.

### Зависимости

- Stage 7 + Stage 8 закрыты.

### Задачи

- [ ] TLA+ полные модели: DAG consensus (fast/slow), sharding receipts,
      channels disputes, rollup bridge.
- [ ] K-framework/spec-семантика WASM subset (наследование ROADMAP Этап 6
      Strangecoin).
- [ ] Внешний аудит (consensus → sharding → rollup/channels → agents), отчёт
      опубликован, findings закрыты.
- [ ] Fuzzing: 0 crashes за 30 дней; continuous fuzzing в CI.
- [ ] Bug bounty расширение (Immunefi), SLA <48h.
- [ ] Shadow-net: replay testnet-эпох на staging; upgrade rehearsal перед
      каждым UFIP activation.
- [ ] Mainnet readiness: genesis ceremony, seed-ноды, operator runbooks,
      validator onboarding docs.

### Definition of Done

- [ ] TLC passes на всех моделях.
- [ ] Audit report published; findings closed.
- [ ] Reproducible builds SLSA L3 verified.
- [ ] Changelog: `1.0.0 — mainnet candidate`.

---

## Сквозные треки

### Security track
- Stage 0+: STRIDE maintenance, TLA+, fuzzing, reproducible builds, bounty.
- Stage 3: TLC model-checking консенсуса.
- Stage 9: внешний аудит, formal verification.

### Governance track
- Stage 0: UFIP формат + activation epoch механизм.
- Stage 6: on-chain signaling.
- Stage 7/8: UFIP на включение фазы B / shared sequencing.

### Documentation track
- Stage 0: README/CONTRIBUTING/ARCHITECT/ROADMAP/BACKLOG.
- Stage 5: API docs (OpenAPI), SDK docs, agent cookbook, ui spec.
- Stage 7/8: shard/rollup/channel protocol specs.
- Stage 9: operator guides.

### Operations track
- Stage 0: CI/CD 3 платформы, tracing.
- Stage 4: Prometheus метрики, docker-compose.
- Stage 5: docs-site (gh-pages), explorer/console/faucet деплой.
- Stage 9: systemd/ansible runbooks, benchmark regression gate.

---

## Definition of Done — общие критерии каждой стадии

1. Все задачи стадии выполнены (checkboxes).
2. Все применимые инварианты ARCHITECT §5 enforce.
3. `cargo test` + `clippy -D warnings` green; proptest + integration suites.
4. Fuzzing: 0 crashes за 7 дней (новые targets).
5. ADRs закрыты до кода; BACKLOG обновлён (commit-linked).
6. Документация и Changelog обновлены.
7. Reproducible builds gate проходит.
8. Honesty: нет фиктивных данных, stubs типизированы.

## Критические развилки (требуют ADR до кода)

- Stage 0: ADR-0006 (крипто), ADR-0009 (net), ADR-0012 (UFIP).
- Stage 1: ADR-0007 (VM), ADR-0008 (SMT/witness).
- Stage 2: **ADR-0001 (Narwhal vs Hashgraph)** — ключевая развилка проекта.
- Stage 3: **ADR-0002 (Bullshark vs Jolteon/HotStuff)**.
- Stage 5: ADR-0010/0011/0013 (agents/MCP/ACP/UI — наследование).
- Stage 6: ADR-0018/0019/0020 (staking/fees/signaling).
- Stage 7: **ADR-0003 (Nightshade vs Cerberus; K и размер комитета)**.
- Stage 8: **ADR-0004 (zkVM + DA)**, **ADR-0005 (channels + ACP escrow mode)**.
- Stage 9: ADR-0023 (audit firm), ADR-0024 (bounty scope).

## Что делать в первую очередь

1. Прочитать `ARCHITECT.md` §1–§6 и §14 (agent orientation).
2. Закрыть Stage 0 (workspace, serialize, wallet, genesis, threat model,
   TLA+ skeleton, BACKLOG, UI-фундамент).
3. Соблюдать принятые ADR-0001/0002 во всём коде DAG (Stage 2/3 preconditions).
4. Не переходить к Stage 2 до DoD Stage 0 и Stage 1.

**Принцип:** без канонической сериализации, подписанного wallet и
детерминированного генезиса DAG-консенсус строить бессмысленно — порядок стадий
фиксирован зависимостями, а не амбициями.

## Связь с другими документами

- `ARCHITECT.md` — целевая архитектура (все ссылки на разделы — из него).
- `analytics/BACKLOG.md` — создаётся на Stage 0, ведётся по правилам
  Strangecoin BACKLOG (статусы, ADR/spec cross-links, no orphan items).
- `docs/ADR/` — см. «Критические развилки».
- Исторический контекст: `github.com/Reider85/strangecoin` —
  `analytics/ARCHITECT.md` (v3), `analytics/ROADMAP.md` (v2),
  `analytics/BACKLOG.md`, `docs/ADR/0028..0031`, `0036` — источник
  agent/UI-решений, наследуемых UFC.
