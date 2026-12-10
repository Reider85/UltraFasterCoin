# docs/ADR — Architecture Decision Records (UltraFasterCoin)

Формат: **Nygard** (Status / Context / Decision / Consequences +
Alternatives). Один ADR на архитектурное решение; ADR закрывается до кода
(ROADMAP, «Критические развилки»); консенсус-изменения после genesis freeze —
через UFIP + activation epoch (ADR-0012/0020).

| ADR | Решение | Статус | Реализация |
|-----|---------|--------|------------|
| [0001](0001-dag-mempool-narwhal-vs-hashgraph.md) | DAG-mempool Narwhal-style; Hashgraph отклонён | Accepted | Stage 2 |
| [0002](0002-bft-ordering-bullshark-vs-jolteon-hotstuff.md) | Bullshark fast/slow path; Jolteon/HotStuff fallback | Accepted | Stage 3 |
| [0003](0003-sharding-nightshade-phase-a-cerberus-phase-b.md) | Nightshade фаза A → Cerberus фаза B; N=40/K=4 | Accepted | Stage 7 |
| [0004](0004-zk-rollup-zkvm-da-blobs.md) | zk-rollup на zkVM + DA blobs через сертификаты | Accepted | Stage 8 |
| [0005](0005-payment-state-channels-acp.md) | Payment/state channels + ACP ESCROW_MODE=channel | Accepted | Stage 8 |
| [0006](0006-crypto-secp256k1-bls12-381.md) | secp256k1 (EOA) + BLS12-381 (консенсус) + blake3/keccak | Accepted | Stage 0 |
| [0007](0007-vm-wasm-wasmi.md) | WASM/wasmi, единая семантика L1/shard/rollup | Accepted | Stage 1 |
| [0008](0008-state-smt-witness-v2.md) | SMT + witness v2 (Verkle — SCIP-gated) | Accepted | Stage 1 |
| [0009](0009-p2p-tcp-noise-xx.md) | P2P: TCP + Noise XX, собственный стек | Accepted | Stage 2 |
| [0010](0010-agent-orientation-agent-equals-eoa.md) | Agent = EOA; key isolation | Accepted | Stage 0/5 |
| [0011](0011-mcp-acp-agent-facades.md) | MCP-сервер + ACP-протокол без центра | Accepted | Stage 5 |
| [0012](0012-governance-ufip-activation-epoch.md) | UFIP + activation epoch | Accepted | Stage 0/6 |
| [0013](0013-professional-ui-design-system.md) | Design system + egui launcher + web-SPA | Accepted | Stage 5 |
| [0014](0014-gas-metering.md) | Gas: instruction counting + host weights | Accepted | Stage 1 |
| [0015](0015-precompiles.md) | Минимальный консенсусный набор precompiles | Accepted | Stage 1 |
| [0016](0016-storage-rocksdb-schema.md) | RocksDB CF + versioned schema | Accepted | Stage 4 |
| [0017](0017-snapshot-sync-witness-wire.md) | Snapshot sync + witness wire relay | Accepted | Stage 4 |
| [0018](0018-staking-slashing.md) | Стейк-реестр в state; консенсусный slashing | Accepted | Stage 6 |
| [0019](0019-fee-market-eip1559-multidim.md) | EIP-1559-аналог per shard + multidim v1 | Accepted | Stage 1/6 |
| [0020](0020-ufip-onchain-signaling.md) | BLS-аттестация UFIP в DAG-блоках | Accepted | Stage 6 |
| [0021](0021-cross-shard-receipt-protocol.md) | 2-phase receipts, exactly-once через счётчики | Accepted | Stage 7 |
| [0022](0022-resharding-protocol.md) | Split по account-prefix через beacon-чекпоинт | Accepted | Stage 7 |
| [0023](0023-external-audit-firm.md) | Внешний аудит: порядок поверхностей, критерии | Accepted | Stage 9 |
| [0024](0024-bug-bounty-scope.md) | Bug bounty: scope, severities, SLA <48h | Accepted | day-1/Stage 9 |

## Связи

- `analytics/ARCHITECT.md` — целевая архитектура; инварианты §5, threat
  model §6, критические развилки — в ROADMAP.
- `analytics/ROADMAP.md` — стадии 0–9; DoD каждой стадии требует закрытия
  соответствующих ADR до кода.
- `analytics/BACKLOG.md` — задачи UFC-XXX с кросс-ссылками на эти ADR.

## Правила

1. Новый ADR — следующий номер, файл `NNNN-short-name.md`, запись в таблицу
   выше (в том же коммите).
2. Смена решения — новый ADR с пометкой supersede; старый не редактируется
   задним числом.
3. Amendment (уточнение без смены решения) — раздел в том же файле,
   фиксируется в changelog.
