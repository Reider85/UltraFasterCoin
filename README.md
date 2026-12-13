# UltraFasterCoin

**A greenfield Layer-1 blockchain in Rust: Narwhal-style DAG mempool, Bullshark BFT ordering with 2-round finality, Nightshade/Cerberus sharding, zk-rollups and payment channels — agent-native (MCP/ACP) from day one.**

*The successor experiment to [strangecoin](https://github.com/Reider85/strangecoin): same agent-native DNA, no PoW, no legacy — every layer designed for scale from the first commit.*

[![CI](https://github.com/Reider85/UltraFasterCoin/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Reider85/UltraFasterCoin/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Stage 0 — Foundation](https://img.shields.io/badge/status-stage--0--foundation-FFB347)](analytics/ROADMAP.md)
[![AI-Agent Native](https://img.shields.io/badge/AI--agent-MCP%20%7C%20ACP%20%7C%20channels-blueviolet)](docs/ADR/0010-agent-orientation-agent-equals-eoa.md)
[![Consensus](https://img.shields.io/badge/consensus-Narwhal%20%2B%20Bullshark-2ea44f)](docs/ADR/0001-dag-mempool-narwhal-vs-hashgraph.md)
[![GitHub stars](https://img.shields.io/github/stars/Reider85/UltraFasterCoin?style=social)](https://github.com/Reider85/UltraFasterCoin/stargazers)

---

## Why you should care

* **Availability ≠ ordering** — transactions disseminate as batches through a Narwhal-style DAG with BLS12-381 aggregated `2f+1` certificates; a Bullshark commit rule turns the certified DAG into one deterministic, byte-identical ledger. Finality in 2 DAG rounds (< 1 s on a healthy network), no reorgs, no PoW
* **Crypto and execution** — secp256k1 EOAs keep MetaMask/Ledger compatibility, BLS12-381 secures consensus certificates, blake3/keccak provide hashing; WASM contracts run on wasmi with the same semantics on L1, in shards and in the zk-rollup
* **Scale, three orthogonal ways** — sharding (beacon committee + K shards, exactly-once cross-shard receipts), zk-rollup on a zkVM with blob-DA via DAG certificates, payment/state channels for agent micropayments. **UFIP-governed**: each mechanism is independent and activated by an epoch, never by a silent consensus change
* **Agent-native L1** — agent identity is a wallet identity: chain state via MCP, task escrow and settlement via ACP (`ACP_NEGOTIATE → ACP_TASK → ACP_SETTLE`), micropayments via channels; secp256k1 EOAs keep MetaMask/Ledger compatibility
* **Decisions before code** — every fork is settled in ADRs (Narwhal over Hashgraph, Bullshark over HotStuff, Nightshade → Cerberus, zkVM, channels); STRIDE threat model, TLA+ consensus spec and fuzzing exist from Stage 0
* **Professional UI is a first-class goal** — one design system feeding an egui launcher and a web-SPA (explorer, agent console, faucet, docs). The UI foundation is being laid in Stage 0 ([prompt-stage0.md](analytics/prompt-stage0.md), P0-11..14); no screens are available yet
* **The foundation is already real** — 6-crate workspace (`ufc-core` → `net` / `storage` / `wallet` → `node` → `api`), canonical binary serialization guarded by golden vectors and 10k-case proptests, secp256k1 wallet with BIP-39/44 HD and AES-256-GCM keystore, deterministic genesis, replay protection, CI on 3 platforms

## Getting started

There is no runnable network or public endpoint yet. Begin with [ROADMAP § «Что делать в первую очередь»](analytics/ROADMAP.md#что-делать-в-первую-очередь), then follow the Stage 0 checklist in the [ROADMAP](analytics/ROADMAP.md).

## Repository map

- [`analytics/`](analytics/) — ARCHITECT.md, ROADMAP.md, BACKLOG.md, prompt-stage0.md (Stage 0 prompts)
- [`docs/`](docs/) — ADR 0001–0024 ([index](docs/ADR/README.md)), [`spec/`](docs/spec/), [`security/`](docs/security/), [`ops/`](docs/ops/)
- [`crates/`](crates/) — `ufc-core`, `ufc-net`, `ufc-storage`, `ufc-wallet`, `ufc-node`, `ufc-api` in Stage 0; further crates land with their stages
- [`config/`](config/) and [`fuzz/`](fuzz/) — genesis fixture and fuzz targets

## Learn more

**The full picture — subsystems, 30 consensus invariants, the STRIDE threat model and the 10-stage path to mainnet — lives in [`analytics/`](analytics/) and the [ADR index](docs/ADR/README.md).**

[ARCHITECT.md](analytics/ARCHITECT.md) · [ROADMAP.md](analytics/ROADMAP.md) · [BACKLOG.md](analytics/BACKLOG.md) · [prompt-stage0.md](analytics/prompt-stage0.md) · [AGENTS.md](AGENTS.md)

> **Stage 0 — foundation in progress.** No token, no sale, no running chain yet. Honest by construction: anything unimplemented is a typed stub that says so, never fake data. Apache-2.0.

**Star it · Fork it · Read the ADRs · Watch a DAG grow.**
