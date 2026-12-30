# UltraFasterCoin

**A greenfield Layer-1 blockchain in Rust: Narwhal-style DAG mempool, Bullshark BFT ordering with 2-round finality, Nightshade/Cerberus sharding, zk-rollups and payment channels — agent-native (MCP/ACP) from day one.**

*The successor experiment to [strangecoin](https://github.com/Reider85/strangecoin): same agent-native DNA, no PoW, no legacy — every layer designed for scale from the first commit.*

![UltraFasterCoin — 30-second UI demo](asset/demo.gif)

*30-second demo of the working Stage 1 client: `ufc-launcher` (embedded regtest node, wallet, offline tx-builder, dark/light themes, en/ru/zh) and the web-SPA explorer with the Rust↔TypeScript canonical transaction inspector. Full documentation: [`analytics/README.md`](analytics/README.md).*

[![CI](https://github.com/Reider85/UltraFasterCoin/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Reider85/UltraFasterCoin/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.97.1-orange.svg)](rust-toolchain.toml)
[![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-green.svg)](.github/workflows/ci.yml)
[![Status](https://img.shields.io/badge/status-pre--release%20%C2%B7%20Stage%201-FFB347)](analytics/BACKLOG.md)
[![Consensus](https://img.shields.io/badge/consensus-Narwhal%20%2B%20Bullshark-2ea44f)](docs/ADR/0001-dag-mempool-narwhal-vs-hashgraph.md)
[![AI-Agent Ready](https://img.shields.io/badge/AI--agent-MCP%20%7C%20ACP%20%7C%20channels-blueviolet)](docs/ADR/0010-agent-orientation-agent-equals-eoa.md)
[![UI](https://img.shields.io/badge/UI-egui%20%2B%20SolidJS-1f6feb)](crates/ufc-ui/README.md)
[![Demo](https://img.shields.io/badge/demo-30--second%20GIF-2ea44f)](asset/demo.gif)
[![GitHub stars](https://img.shields.io/github/stars/Reider85/UltraFasterCoin?style=social)](https://github.com/Reider85/UltraFasterCoin/stargazers)

---

## Why you should care

- **Availability ≠ ordering** — transactions disseminate as batches through a Narwhal-style DAG with BLS12-381 aggregated `2f+1` certificates; a Bullshark commit rule turns the certified DAG into one deterministic, byte-identical ledger. Finality in 2 DAG rounds (< 1 s on a healthy network), no reorgs, no PoW
- **Crypto and execution** — secp256k1 EOAs keep MetaMask/Ledger compatibility, BLS12-381 secures consensus certificates, blake3/keccak provide hashing; WASM contracts run on wasmi with the same semantics on L1, in shards and in the zk-rollup
- **Scale, three orthogonal ways** — sharding (beacon committee + K shards, exactly-once cross-shard receipts), zk-rollup on a zkVM with blob-DA via DAG certificates, payment/state channels for agent micropayments. **UFIP-governed**: each mechanism is independent and activated by an epoch, never by a silent consensus change
- **Agent-native L1** — agent identity is a wallet identity: chain state via MCP, task escrow and settlement via ACP (`ACP_NEGOTIATE → ACP_TASK → ACP_SETTLE`), micropayments via channels
- **Decisions before code** — every fork is settled in 24 ADRs (Narwhal over Hashgraph, Bullshark over HotStuff, Nightshade → Cerberus, zkVM, channels, UI, gas, precompiles, storage); STRIDE threat model, TLA+ consensus skeleton and fuzz targets exist from Stage 0
- **The foundation is already real** — 8-crate workspace (`ufc-core`, `ufc-net`, `ufc-storage`, `ufc-wallet`, `ufc-node`, `ufc-api`, `ufc-vm-wasm`, `ufc-ui`): canonical binary serialization guarded by golden vectors and 10k-case proptests; secp256k1 wallet with BIP-39/44 HD and AES-256-GCM keystore; deterministic genesis; SMT state + witness v2; WASM VM with gas metering, limits, precompiles and JSON ABI; single-validator regtest e2e; CI on 3 platforms
- **The client is already demoable** — `ufc-launcher` has a real wallet, offline transaction builder, embedded regtest node dashboard, keyboard focus ring, dark/light themes, en/ru/zh i18n and an honest `unavailable` boundary; `tools/explorer` is a Vite + SolidJS web-SPA with a canonical hex transaction inspector and WCAG/axe gates
- **Honest by construction** — anything not implemented is a typed stub or an explicit `unavailable`, never fake data (invariant #29)

## Current status

**Implemented today:** Stage 0 foundation (except open human review of the threat model and TLA+ skeleton), Stage 1 core/VM/state, and the first UI client (`ufc-launcher` + web-SPA explorer). Single-validator in-process regtest works end to end: genesis verification → wallet/HD account → signed transfer → node execution → receipt/balance/history.

**Not shipped yet:** a public or multi-validator network, DAG mempool and Bullshark ordering (Stage 2/3), RocksDB persistence/indexer (Stage 4), full fee market/staking (Stage 6), sharding (Stage 7), zk-rollup/channels (Stage 8), and the MCP/ACP server/SDK (Stage 5). Stage-level truth lives in [`analytics/BACKLOG.md`](analytics/BACKLOG.md) and [`analytics/ROADMAP.md`](analytics/ROADMAP.md); Stage 1 closeout findings are in [`analytics/stage1_dod_audit.md`](analytics/stage1_dod_audit.md).

## Quick start

```bash
git clone https://github.com/Reider85/UltraFasterCoin.git
cd UltraFasterCoin

# checks in CI order
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

# desktop launcher (run from repo root so config/genesis.regtest.json is found)
cargo run -p ufc-ui --bin ufc-launcher

# web-SPA explorer (Vite + SolidJS)
cd tools/explorer
npm ci
npm run build
npm test
npm run dev
```

The node verifies its genesis hash at startup (`EXPECTED_GENESIS_HASH` for `config/genesis.json`, `EXPECTED_REGTEST_GENESIS_HASH` for the embedded launcher's `config/genesis.regtest.json`); run from the repository root or set `UFC_GENESIS_PATH` / `UFC_REGTEST_GENESIS_PATH`. No public endpoint exists yet: the launcher embeds a single-validator `rufc1` regtest node (`chain_id = 3`) and the explorer has no backend.

## Repository map

- [`asset/demo.gif`](asset/demo.gif) — 30-second UI demo of the launcher and web-SPA
- [`analytics/README.md`](analytics/README.md) — **full documentation entrypoint**: current state, architecture, subsystems, testing, roadmap and canonical docs
- [`analytics/`](analytics/) — `ARCHITECT.md`, `ROADMAP.md`, `BACKLOG.md`, `ECONOMICS.md`, stage prompts, DoD audits, bugfix log
- [`crates/`](crates/) — `ufc-core`, `ufc-vm-wasm`, `ufc-wallet`, `ufc-net`, `ufc-storage`, `ufc-node`, `ufc-api`, `ufc-ui`
- [`tools/explorer/`](tools/explorer/) — Vite + SolidJS + TypeScript web-SPA explorer and transaction inspector
- [`docs/`](docs/) — ADR 0001–0024 ([index](docs/ADR/README.md)), [`spec/`](docs/spec/), [`security/`](docs/security/), [`ops/`](docs/ops/)
- [`config/`](config/) and [`fuzz/`](fuzz/) — genesis fixture and fuzz targets
- [`README.md`](README.md) — this short landing page

## Learn more

**The full documentation — architecture, stage-by-stage implementation coverage, subsystem deep dives, testing, CI/fuzzing, roadmap and the complete documentation map — lives in [`analytics/README.md`](analytics/README.md).**

[Full documentation](analytics/README.md) · [ARCHITECT.md](analytics/ARCHITECT.md) · [ROADMAP.md](analytics/ROADMAP.md) · [BACKLOG.md](analytics/BACKLOG.md) · [ECONOMICS.md](analytics/ECONOMICS.md) · [ADR index](docs/ADR/README.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Star history

[![Star History Chart](https://api.star-history.com/svg?repos=Reider85/UltraFasterCoin&type=Date&variant=adaptive)](https://star-history.com/#Reider85/UltraFasterCoin&Date)

## Support

UltraFasterCoin is built in the open. If you want a fast, agent-native L1 designed from scratch in Rust, **star the repo** — it helps more builders and reviewers find the project, and it keeps the work visible.

- ⭐ [Star UltraFasterCoin](https://github.com/Reider85/UltraFasterCoin/stargazers) · 🍴 [Fork it](https://github.com/Reider85/UltraFasterCoin/fork) · 🐛 [Issues](https://github.com/Reider85/UltraFasterCoin/issues)
- 📖 [Read the full documentation](analytics/README.md) · 📜 [Contributing](CONTRIBUTING.md) · 🔐 [Security policy](SECURITY.md)

> **Pre-release — no token, no sale, no public chain yet.** Anything unimplemented is a typed stub or an explicit `unavailable`, never fabricated data. Apache-2.0.

**Star it · Fork it · Read the ADRs · Watch a DAG grow.**
