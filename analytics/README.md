# UltraFasterCoin — Full Documentation

**A greenfield Layer-1 blockchain in Rust: Narwhal-style DAG mempool, Bullshark BFT ordering with 2-round finality, Nightshade/Cerberus sharding, zk-rollups and payment channels — agent-native (MCP/ACP) from day one.**

> **This is the full documentation entrypoint.** The repository root [`README.md`](../README.md) is the short landing page; this file is the complete map of what exists today, what is still planned, how the workspace is built, and where every canonical document lives.

![UltraFasterCoin — 30-second UI demo](../asset/demo.gif)

*30-second demo ([`asset/demo.gif`](../asset/demo.gif)): `ufc-launcher` — embedded regtest node, real wallet accounts, offline signed transfer, receipt and balance update, dark/light themes and en/ru/zh i18n — then the web-SPA explorer: route navigation, canonical transaction inspection (Rust↔TypeScript golden parity), light theme and Russian locale.*

[![CI](https://github.com/Reider85/UltraFasterCoin/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Reider85/UltraFasterCoin/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.97.1-orange.svg)](../rust-toolchain.toml)
[![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-green.svg)](../.github/workflows/ci.yml)
[![Status](https://img.shields.io/badge/status-pre--release%20%C2%B7%20Stage%201-FFB347)](BACKLOG.md)
[![Consensus](https://img.shields.io/badge/consensus-Narwhal%20%2B%20Bullshark-2ea44f)](../docs/ADR/0001-dag-mempool-narwhal-vs-hashgraph.md)
[![AI-Agent Ready](https://img.shields.io/badge/AI--agent-MCP%20%7C%20ACP%20%7C%20channels-blueviolet)](../docs/ADR/0010-agent-orientation-agent-equals-eoa.md)
[![UI](https://img.shields.io/badge/UI-egui%20%2B%20SolidJS-1f6feb)](../crates/ufc-ui/README.md)
[![Demo](https://img.shields.io/badge/demo-30--second%20GIF-2ea44f)](../asset/demo.gif)
[![GitHub stars](https://img.shields.io/github/stars/Reider85/UltraFasterCoin?style=social)](https://github.com/Reider85/UltraFasterCoin/stargazers)

> **Pre-release — no token, no sale, no public chain yet.** UltraFasterCoin is at the Stage 0/Stage 1 foundation: a working single-validator core, execution engine and first UI client exist, while consensus, networking at scale, storage, sharding, rollups and agent services are planned for later stages. Unimplemented behavior is a typed stub or an explicit `unavailable` — never fake data (ARCHITECT invariant #29; truth is tracked in [`BACKLOG.md`](BACKLOG.md)).

---

## Table of contents

1. [What is UltraFasterCoin?](#what-is-ultrafastercoin)
2. [Demo: 30 seconds of real UI](#demo-30-seconds-of-real-ui)
3. [Current status at a glance](#current-status-at-a-glance)
4. [What is real today](#what-is-real-today)
5. [Honest boundary: what is not shipped yet](#honest-boundary-what-is-not-shipped-yet)
6. [Design pillars](#design-pillars)
7. [Architecture at a glance](#architecture-at-a-glance)
8. [Subsystems](#subsystems)
9. [Stage 0 and Stage 1 coverage](#stage-0-and-stage-1-coverage)
10. [Quick start](#quick-start)
11. [Testing, CI and fuzzing](#testing-ci-and-fuzzing)
12. [Roadmap](#roadmap)
13. [Documentation map](#documentation-map)
14. [Governance, honesty and security](#governance-honesty-and-security)
15. [Contributing and support](#contributing-and-support)
16. [Star history and license](#star-history-and-license)

---

## What is UltraFasterCoin?

UltraFasterCoin (UFC) is a **greenfield Layer-1 blockchain written from scratch in Rust**. It inherits the agent-native DNA and professional-UI discipline of [Strangecoin](https://github.com/Reider85/strangecoin), but deliberately drops PoW and legacy migration: the project is designed from the first commit around a DAG mempool, BFT ordering, sharding, rollups/channels and agent-native access.

The long-term thesis is simple:

- **Availability is separated from ordering.** Transactions are disseminated and certified as batches (Narwhal-style DAG), then ordered deterministically by a BFT commit rule (Bullshark). Finality is two DAG rounds, with no reorgs and no PoW.
- **Execution has one semantic core.** WASM contracts run on `wasmi` with the same semantics on L1, inside shards and in the zk-rollup; state is an SMT with witness v2 and ZK-friendly hashing (blake3 today, with a Poseidon-friendly amendment path).
- **Scale is orthogonal.** DAG pipelining, sharding (Nightshade phase A → Cerberus phase B) and rollups/channels are independent mechanisms activated through UFIP governance, never through silent consensus changes.
- **Agents are first-class users.** An agent identity is a wallet identity: secp256k1 EOA, HD derivation `m/44'/1234'/...`, key isolation (`OperatorKeystore` vs `AgentKeystore`). Future MCP/ACP surfaces expose chain state and settlement without special consensus rules.
- **Honesty is a protocol property.** Every unfinished component is represented by a typed error or explicit `unavailable`; docs distinguish code facts from design intent and never invent metrics.

The target architecture, 30 invariants, STRIDE threat model and stage plan are canonical in [`ARCHITECT.md`](ARCHITECT.md) and [`ROADMAP.md`](ROADMAP.md).

## Demo: 30 seconds of real UI

![UltraFasterCoin — 30-second UI demo](../asset/demo.gif)

The demo GIF at [`../asset/demo.gif`](../asset/demo.gif) is rendered from the real clients (not mockups):

**`ufc-launcher` (0–16 s)** — egui desktop client:

1. **Node Dashboard** starts the embedded single-validator regtest node (`chain_id = 3`, `rufc1`), verifying `EXPECTED_REGTEST_GENESIS_HASH`; the selected wallet account is funded by the regtest dev allocation.
2. **Wallet** shows real derived accounts (`m/44'/1234'/0'/0/{i}`), bech32 addresses and the live regtest balance, with honest `unavailable` markers for network-dependent history where appropriate.
3. **New transaction** builds an offline `Transfer` to a second derived account, signs canonical bytes with the unlocked agent keystore and verifies the signature; the real txid and canonical hex are shown.
4. **Node Dashboard** submits the signed transaction in-process: `Receipt { status: success, gas_used, logs }`, tx history and updated balance (`1 000 000 → 999 750`) come from the real executor state.
5. **Settings** switches the UI to Russian and light theme; the final dashboard is shown in `ru` + `light`.

**Web-SPA explorer (16–30 s)** — Vite + SolidJS + TypeScript client:

1. Explores `/`, `/certs`, `/batches` with honest `unavailable` states (no backend exists yet).
2. Opens `/tx/inspect`, pastes the canonical hex of the golden transaction fixture and decodes it: txid, format version, chain ID, type, nonce, sender pubkey, recipient key, amount, signature.
3. Switches theme to light and locale to Russian; the Rust and TypeScript codecs share golden vectors, while browser-side secp256k1 verification is explicitly displayed as `unavailable` (Stage 5, UFC-181).

## Current status at a glance

| Area | Status | Evidence / boundary |
|---|---|---|
| Workspace and CI | Real | 8 Rust crates + web-SPA; CI on Linux/macOS/Windows, fmt → clippy → test → doc; web job builds, runs vitest, axe and screenshot gates |
| Canonical serialization & genesis | Real | `ufc-core/serialize.rs`, golden vectors, 10k-case proptests, deterministic `config/genesis.json`, `EXPECTED_GENESIS_HASH` |
| Wallet & keys | Real | secp256k1 ECDSA, BIP-39/44 HD, AES-256-GCM + PBKDF2 ≥210k keystore, `OperatorKeystore`/`AgentKeystore` compile-time split, zeroize |
| State tree & witness v2 | Real | `ufc-core/state.rs` SMT, `apply_block`/`unapply_block`, `witness.rs` multi-proofs and stateless verification |
| WASM execution | Real | `ufc-vm-wasm`: wasmi executor, 13 host functions, 6 precompiles, gas metering, VM limits, reentrancy guard, JSON ABI/WIT |
| Transactions, receipts, regtest | Real | tx types (`transfer`, `create`, `call`, `blob`, stake deposit/withdraw), receipts, `RegtestExecutor`, single-validator in-process e2e |
| Desktop launcher | Real | `ufc-ui` design tokens, i18n en/ru/zh, WCAG AA gate, wallet/tx-builder/embedded-regtest dashboard, keyboard focus ring, headless screenshots |
| Web-SPA explorer | Real | `tools/explorer`: routes, generated tokens/i18n, typed `DataSource` stubs, canonical tx inspector, axe-core 0 critical, screenshot regression |
| DAG mempool / Bullshark ordering | Planned | Stage 2/3; ADR-0001/0002 accepted, implementation is `TODO` |
| RocksDB storage / indexer | Planned | Stage 4; ADR-0016/0017 accepted, no node persistence yet |
| MCP/ACP server, SDK, faucet | Planned | Stage 5; ADR-0010/0011 accepted, UI skeleton/honest stubs exist |
| Fee market, staking, governance | Planned | Stage 6; economics/governance types and formulas exist, full state/economy is future work |
| Sharding / rollups / channels | Planned | Stage 7/8; ADR-0003/0004/0005 accepted |
| Audit, formal verification, bug bounty | Planned | Stage 9; threat model/TLA+ drafts and reproducible-build config exist, review and audit are open |

Stage-by-stage task status is authoritative in [`BACKLOG.md`](BACKLOG.md); the plan and DoD definitions are in [`ROADMAP.md`](ROADMAP.md).

## What is real today

### Foundation (Stage 0)

- **Workspace boundaries** (`ARCHITECT.md` §9.1): `ufc-core` has zero I/O; `ufc-vm-wasm` depends only on `ufc-core`; `ufc-node` uses core/net/storage/wallet/vm-wasm and does not depend on `ufc-api`; `ufc-ui` sits on top of core/node/wallet.
- **Canonical serialization**: `ufc_core::serialize` defines canonical binary encoding for transactions, genesis, receipts and messages. Golden vectors in `crates/ufc-core/tests/golden/` pin the bytes; proptests cover roundtrip and canonicality.
- **Deterministic genesis**: `config/genesis.json` plus `EXPECTED_GENESIS_HASH` (testnet fixture) and `config/genesis.regtest.json` plus `EXPECTED_REGTEST_GENESIS_HASH` (embedded regtest profile); every node verifies the matching hash at startup and fails closed on mismatch.
- **Wallet**: secp256k1 signatures over canonical bytes, BIP-39 mnemonics, BIP-44 paths `m/44'/1234'/0'/0/{i}`, bech32 addresses `ufc1` / `tufc1` / `rufc1`, AES-256-GCM keystore with PBKDF2 (≥210k iterations), and a compile-time key split preventing operator keys from being passed to agent APIs.
- **Replay protection**: `chain_id` (mainnet 1, testnet 2, regtest 3) and monotonic nonces; replay conditions are tested.
- **Typed errors, EventBus skeleton, `tracing` logging**, no `println!` in production code; lint gates treat `unwrap`/`expect`/prints as errors under `-D warnings`.
- **Security scaffolding**: STRIDE threat-model draft, TLA+ DAG-consensus skeleton, reproducible-build workflow (cosign/SLSA), cargo-fuzz targets. Human review of the threat model and TLA+ spec is still tracked as `IN PROGRESS` in `BACKLOG.md`.

### Core, VM and state (Stage 1)

- **SMT state** (`ufc-core/state.rs`): 256-bit sparse Merkle tree with blake3 hashing, account records `{ nonce, balance, code_hash, storage_root }`, `apply_block` / `unapply_block` / `root_after`; property tests cover roundtrips.
- **Witness v2** (`ufc-core/witness.rs`): multi-proof storage witnesses, code preimages checked against `code_hash`, `build_witness` / `verify_block_stateless`; typed errors for missing nodes/foreign code/bad roots; golden `witness_v2.json`.
- **WASM VM** (`ufc-vm-wasm`): `wasmi` executor behind `ufc_core::vm_traits`; 13 host functions (`secp256k1_verify`, `bls_verify`, `blake3`, `keccak`, storage read/write, call/delegatecall/staticcall, block context, gas_left, emit_log, precompile_call); 6 precompiles (`ecrecover`, `sha256`, `keccak256`, `blake3`, `bls_aggregate`, `modexp`); gas metering with `OutOfGas` revert; code/storage/depth limits and EIP-150-style reentrancy guard; JSON ABI and partial WIT output.
- **Transactions and receipts** (`ufc-core/tx_types.rs`, `ufc-node/executor.rs`): `transfer`, `create`, `call`, `blob` (explicitly gated to Stage 8), `stake_deposit`, `stake_withdraw`; `Receipt { gas_used, logs, status }` and `receipt_hash`; deterministic `RegtestExecutor` and a full single-validator e2e cycle (`genesis → transfer → create → call → receipt → state root → witness → stateless verify → unapply/apply`).
- **Economics/governance foundations**: block gas limit constant (`30_000_000`), minimum relay fee placeholder, epoch reward formula, `Ufip` and activation-epoch types; on-chain signaling and full economics are typed stubs/future stages.
- **Differential testing and fuzz harnesses**: `wasmi` vs `wasmtime` differential tests (wasmtime is test-only), plus `serialize_roundtrip`, `framing_decode`, `vm_host_functions`, `gas_metering`, `abi_codec` fuzz targets.
- **Known honest caveats** (recorded in [`stage1_dod_audit.md`](stage1_dod_audit.md) and `BACKLOG.md`): gas weights are provisional; gas is metered but not yet charged to balances; stateless verification does not re-execute VM/gas; `ROUND_PLACEHOLDER` and some ADR amendments remain open; continuous fuzzing is not yet running. See the audit for the exact list.

### UI client (UFC-174..182)

- **Design system** (`ufc-ui`): `design/tokens.toml` is the single source; `build.rs` generates Rust tokens and CSS custom properties with dark/light themes, kept in parity by golden tests; i18n key parity across `en`/`ru`/`zh`; WCAG AA contrast gate.
- **egui launcher** (`cargo run -p ufc-ui --bin ufc-launcher`): Home, Wallet, New transaction, Node Dashboard, Agent Activity (honest stub) and Settings; keyboard `Tab`/`Shift+Tab`/`Enter`/`Space`/`Esc` navigation; token-only colors and i18n strings; headless soft-render screenshots.
  - Wallet uses real `ufc-wallet` primitives: create/open encrypted keystore, HD accounts, network switch, zeroized secrets.
  - New transaction builds, signs, verifies, exports and imports canonical transactions; replay warnings and validation errors are typed and localized.
  - Node Dashboard embeds `ufc-node` regtest in-process: genesis verification, dev allocation, submit signed transaction, receipt lookup, balances/history from real state; rounds/certificates/committee are explicit `unavailable` until Stage 2/3.
- **Web-SPA explorer** (`tools/explorer`): Vite + SolidJS + TypeScript; routes `/`, `/round/:id`, `/certs`, `/batches`, `/tx/:id`, `/tx/inspect`; typography/colors only through generated tokens; locale/theme controls; typed `DataSource` returning `Err(NotImplemented { issue: 'UFC-177' })`; canonical tx codec mirrored from Rust golden vectors; axe-core audit (all routes, both themes) and screenshot regression in CI.

## Honest boundary: what is not shipped yet

UltraFasterCoin is **not** a running blockchain network today. Specifically:

- No public RPC endpoint, no testnet, no token or sale; there is no value to lose and no wallet binary claiming official release.
- No DAG mempool, no Narwhal workers/primary/certificates, no Bullshark ordering, no multi-validator BFT, no finality gadget in code.
- No persistent chain storage (RocksDB schema and snapshot/witness ADRs are accepted, implementation is Stage 4), no production P2P Noise transport, no production gossip/peer scoring.
- No complete fee market, staking/slashing, validator rewards or on-chain UFIP signaling (Stage 6), no sharding/cross-shard receipts (Stage 7), no zk-rollup/channels (Stage 8).
- No MCP/ACP server, agent SDK, devnet orchestration or faucet (Stage 5); UI shows honest `unavailable` where those data sources do not exist.
- No completed external audit, formal-verification proofs or bug bounty (Stage 9); `THREAT_MODEL.md`/`dag_consensus.tla` are drafts awaiting human review.

If you see a claim anywhere that contradicts [`BACKLOG.md`](BACKLOG.md) or the code, treat the code and commit-linked BACKLOG as authoritative and open an issue.

## Design pillars

1. **Availability ≠ ordering.** Dissemination/availability (batches certified by `2f+1` BLS certificates) is decoupled from ordering (deterministic Bullshark commit rule).
2. **Deterministic execution.** No wall-clock, RNG or I/O in consensus/VM paths; entropy comes only from committed DAG events/VRF, canonical bytes are the single interface between Rust and every other language.
3. **Pure core, impure shell.** `ufc-core` is 0-I/O; storage, networking, node runtime and API are thin shells around it. Crate boundaries are enforced by workspace structure and `cargo tree` checks.
4. **Security-first.** Typed errors everywhere, input size limits before allocation, checked arithmetic, replay protection, hardened keystores, golden vectors + proptests + fuzzing + differential tests.
5. **Agent-native by identity.** An agent is an EOA; MCP/ACP and payment channels are layers over public interfaces, not consensus exceptions. Operator and agent keys are distinct types (invariant #24).
6. **Professional UI.** One token source, two renderers (egui + CSS), trilingual i18n, WCAG AA contrast, keyboard focus, deterministic screenshots, explicit `unavailable` states.
7. **Governance before consensus changes.** Every post-genesis rule change is an UFIP with an activation epoch, not a silent release.
8. **Honesty.** No fake data in UI, docs or tests; unfinished work is marked as such and cited to a task/ADR/spec.

## Architecture at a glance

```text
                           ┌────────────────────────────────────────────┐
                           │              Applications / users          │
                           │  ufc-launcher (egui) · explorer SPA · CLI  │
                           └───────────────┬────────────────────────────┘
                                           │
                              ┌────────────▼────────────┐
                              │  ufc-ui                 │  tokens/i18n/codegen
                              │  ✓ design system        │  ✓ wallet, tx builder
                              │  ✓ embedded regtest UI  │  ✓ web-SPA in tools/
                              └────────────┬────────────┘
                                           │
            ┌──────────────────────────────┼──────────────────────────────┐
            │                              │                              │
     ┌──────▼──────┐                ┌──────▼──────┐                ┌──────▼──────┐
     │  ufc-api    │                │  ufc-node   │                │  ufc-net    │
     │ RPC/CLI     │◀─ depends on ─ │ runtime +   │ ── uses ─────▶ │ TCP + Noise │
     │ (skeleton)  │                │ regtest +   │                │ framing     │
     └─────────────┘                │ executor    │                │ (Stage 0)   │
                                    └──┬───┬───┬──┘                └─────────────┘
                                       │   │   │
                     ┌─────────────────┘   │   └─────────────────┐
                     │                     │                     │
              ┌──────▼──────┐       ┌──────▼──────┐       ┌──────▼──────┐
              │ ufc-storage │       │ ufc-wallet  │       │ ufc-vm-wasm │
              │ RocksDB     │       │ secp256k1   │       │ wasmi + gas │
              │ schema (S4) │       │ HD/keystore │       │ precompiles │
              └─────────────┘       └──────┬──────┘       └──────┬──────┘
                                           │                     │
                                           └──────────┬──────────┘
                                                      │
                                            ┌─────────▼─────────┐
                                            │     ufc-core      │  0 I/O
                                            │ serialize · state │  SMT · witness
                                            │ vm_traits · econ  │  governance · tx
                                            └───────────────────┘
```

Full target architecture and 30 invariants: [`ARCHITECT.md`](ARCHITECT.md). Dependency direction is strict; source-gates and clippy enforce forbidden directions, and `ufc-node` must never depend on `ufc-api`.

### Workspace map

| Crate / path | Role | Current state |
|---|---|---|
| `ufc-core` | Pure consensus types, canonical serialization, SMT state, witness, tx/receipt types, VM traits, economics/governance types; 0 I/O | Implemented, golden + proptest covered |
| `ufc-vm-wasm` | WASM VM (`wasmi`), host functions, precompiles, gas, limits, JSON ABI/WIT | Implemented Stage 1; weights provisional |
| `ufc-wallet` | secp256k1 ECDSA, BIP-39/44 HD, bech32, AES-GCM/PBKDF2 keystore, key isolation | Implemented |
| `ufc-net` | TCP + Noise framing, message codecs, limits | Stage 0 framing skeleton; production transport/gossip planned |
| `ufc-storage` | RocksDB column-family schema, persistence, snapshots | Skeleton/ADR-backed; implementation Stage 4 |
| `ufc-node` | Runtime, EventBus, `RegtestExecutor`, in-process single-validator regtest | Implemented for regtest; DAG/full node planned |
| `ufc-api` | JSON-RPC (`eth_*`/`ufc_*`/`agent_*`) and CLI surface | Skeleton; full API later stages |
| `ufc-ui` | Design tokens, i18n, egui launcher client | Implemented Stage 0/1 client + gates |
| `tools/explorer` | Vite + SolidJS + TS web-SPA explorer/tx inspector | Implemented Stage 0/1 client + gates |
| `docs/`, `analytics/` | ADRs, specs, threat model, stage plan, backlog, economics, audits | Canonical documentation |

## Subsystems

### Consensus and DAG mempool (planned: Stage 2/3)

Target: Narwhal-style workers/primary, BLS12-381 aggregated certificates over `2f+1` votes, Bullshark fast/slow-path ordering, deterministic 2-round finality, GC and equivocation guard; DAG message families in `ufc-net`; multi-validator devnet. ADRs: [0001](../docs/ADR/0001-dag-mempool-narwhal-vs-hashgraph.md), [0002](../docs/ADR/0002-bft-ordering-bullshark-vs-jolteon-hotstuff.md), [0006](../docs/ADR/0006-crypto-secp256k1-bls12-381.md). Current code contains only the single-validator regtest path; no consensus network is claimed.

### Execution and state (implemented Stage 1)

SMT state with blake3, witness v2 stateless verification, canonical transaction encoding, `RegtestExecutor` applying blocks and producing receipts, typed errors, checked arithmetic and VM limits. `ufc-vm-wasm` is the only crate above core that knows about WASM; host ABI, gas weights and precompile gas are provisional and tracked as explicit ADR-amendment TODOs. Details: [`crates/ufc-vm-wasm/README.md`](../crates/ufc-vm-wasm/README.md), ADRs [0007](../docs/ADR/0007-vm-wasm-wasmi.md), [0008](../docs/ADR/0008-state-smt-witness-v2.md), [0014](../docs/ADR/0014-gas-metering.md), [0015](../docs/ADR/0015-precompiles.md).

### Wallet and keys (implemented)

`ufc-wallet`: secp256k1 signatures over canonical bytes, BIP-39 mnemonic generation, BIP-44 paths on coin type 1234, bech32 encoding (`ufc1` mainnet, `tufc1` testnet, `rufc1` regtest), AES-256-GCM encrypted agent keystore with PBKDF2 ≥210k, zeroization, compile-time `OperatorKeystore`/`AgentKeystore` separation. UI wallet and tx-builder operate on these primitives; they never store secrets in config or logs. See [`crates/ufc-wallet/README.md`](../crates/ufc-wallet/README.md) and [ADR-0010](../docs/ADR/0010-agent-orientation-agent-equals-eoa.md).

### Networking and storage (skeletons / planned)

`ufc-net` currently provides length-prefixed framing and message codecs with pre-allocation size limits and golden/proptest tests; Noise XX + peer scoring, gossip and DAG broadcast are planned (ADR-0009, Stage 2). `ufc-storage` has the RocksDB column-family schema design (ADR-0016) and snapshot/witness wire plan (ADR-0017); persistent node storage is Stage 4. Honest status: do not expect multi-node sync or persisted chain state yet.

### Agent-native layer (planned: Stage 5)

Target surfaces: MCP server tools/resources, ACP wire messages (`ACP_NEGOTIATE` → `ACP_TASK` → `ACP_SETTLE`), agent identity = EOA, SDKs and payment channels. ADRs [0010](../docs/ADR/0010-agent-orientation-agent-equals-eoa.md), [0011](../docs/ADR/0011-mcp-acp-agent-facades.md), [0005](../docs/ADR/0005-payment-state-channels-acp.md). Current repo contains types/foundations and honest UI placeholders, not a running MCP/ACP server.

### Economics and governance (foundations / planned)

`ufc-core/economics.rs` and `governance.rs` define block gas limit, relay fee minimum, epoch emission formula, `Ufip`/activation-epoch structures and typed stubs; full fee market, staking/slashing and on-chain signaling are Stage 6. See [`ECONOMICS.md`](ECONOMICS.md) (English) and [`ECONOMICS_RUS.md`](ECONOMICS_RUS.md) (Russian), ADRs [0012](../docs/ADR/0012-governance-ufip-activation-epoch.md), [0018](../docs/ADR/0018-staking-slashing.md), [0019](../docs/ADR/0019-fee-market-eip1559-multidim.md), [0020](../docs/ADR/0020-ufip-onchain-signaling.md).

### UI (implemented Stage 0/1 client foundation)

`ufc-ui` is one design system feeding two renderers:

- `design/tokens.toml` → generated `src/tokens.rs` (egui) + `web/tokens.css` (CSS variables, dark/light via `[data-theme]`); golden token names and contrast checks.
- `i18n/{en,ru,zh}.toml` → generated `src/i18n.rs` + `web/i18n/*.json`; parity and non-empty translation gates.
- `ufc-launcher` (egui): Home, Wallet, New transaction, Node Dashboard, Agent Activity, Settings; real `ufc-wallet`, offline tx-builder, embedded regtest node; keyboard focus ring; headless `dream-soft-render` screenshots; `UFC_SCREENSHOT_DIR` / golden manifest gates.
- `tools/explorer`: SolidJS SPA with routes and typed `DataSource`; `/tx/inspect` decodes canonical hex in TypeScript using the same byte codec and golden fixtures as Rust; `npm run axe` checks all routes in two themes; `npm run screenshots` checks golden PNGs.

Details: [`crates/ufc-ui/README.md`](../crates/ufc-ui/README.md), [`tools/explorer/README.md`](../tools/explorer/README.md), [ADR-0013](../docs/ADR/0013-professional-ui-design-system.md).

## Stage 0 and Stage 1 coverage

Status is tracked by task IDs in [`BACKLOG.md`](BACKLOG.md) and by per-stage DoD in [`ROADMAP.md`](ROADMAP.md). Summary as of this snapshot:

- **Stage 0 — Foundation (UFC-001..020 + UI foundation UFC-174..177).** Workspace, canonical serialization, golden/proptests, wallet/keystore/HD, replay protection, deterministic genesis, limits/framing, typed errors/EventBus, fuzz targets, CI on three platforms, reproducible builds, ADRs and docs exist. `UFC-015` (STRIDE threat model) and `UFC-016` (TLA+ skeleton) are `IN PROGRESS` pending human review. UI foundation P0-11..P0-14 is complete: tokens codegen/parity, i18n parity, WCAG AA gate, egui launcher skeleton, web-SPA skeleton + axe gate. Audit: [`stage0_dod_audit.md`](stage0_dod_audit.md).
- **Stage 1 — Core + WASM VM + SMT state (UFC-021..037 + client UFC-178..182).** Implementation tasks are marked `DONE (P1-01..P1-15)` in `BACKLOG.md`: SMT state, witness v2/stateless verify, wasmi VM with host functions/precompiles/gas/limits/ABI, tx types/receipts, economics/governance foundations, differential tests/fuzz, regtest e2e, and the UI client (wallet, tx-builder, embedded regtest, web tx-inspector, UX/a11y/i18n polish). The independent DoD audit [`stage1_dod_audit.md`](stage1_dod_audit.md) had two blocking closeout items (ADR-0014 gas-metering amendment, BACKLOG counter/test-count drift), both resolved by BF-16 and BF-15; non-blocking notes (focus-ring wording, `address_query` input, win32-only screenshot hash gate) remain — read it alongside the BACKLOG rather than assuming Stage 1 is sealed.
- **Stage 2+** are planned in [`ROADMAP.md`](ROADMAP.md): DAG mempool → Bullshark ordering/devnet → storage/sync → agent/dev-experience → economics → sharding → rollups/channels → security/formal/audit. `BACKLOG.md` holds the full `UFC-XXX` task list with dependencies and ADR links.

## Quick start

Requirements: Rust toolchain pinned by [`rust-toolchain.toml`](../rust-toolchain.toml) (`1.97.1`; plain `cargo` commands, do not add `+stable`), Node.js 22+ for the web-SPA, and (for fuzzing) nightly + `cargo-fuzz`.

```bash
git clone https://github.com/Reider85/UltraFasterCoin.git
cd UltraFasterCoin

# CI checks, in CI order
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

Run the desktop launcher (from the repository root so `config/genesis.regtest.json` is found; otherwise set `UFC_REGTEST_GENESIS_PATH`):

```bash
cargo run -p ufc-ui --bin ufc-launcher
```

Run the web-SPA explorer:

```bash
cd tools/explorer
npm ci
npm run build      # tsc --noEmit + vite build
npm test           # vitest: routes, i18n, tokens, tx codec, state views
npm run dev        # Vite dev server
npm run axe        # axe-core audit (needs build; chromium via npx playwright install chromium)
npm run screenshots
```

Run focused test suites mentioned in [`../AGENTS.md`](../AGENTS.md):

```bash
cargo test -p ufc-core --test golden_vectors
cargo test -p ufc-core --test serialize_proptest      # 10k cases
cargo test -p ufc-wallet --test wallet_keystore       # PBKDF2 210k, ~13 s
cargo test -p ufc-net --test framing
cargo test -p ufc-node --test genesis
cargo test -p ufc-ui --test wcag_contrast
```

Useful environment variables: `UFC_GENESIS_PATH` (standalone node genesis path), `UFC_REGTEST_GENESIS_PATH` (embedded regtest genesis path), `UFC_LAUNCHER_CONFIG` (launcher TOML config), `UFC_WALLET_KEYSTORE` (agent keystore path), `UFC_SCREENSHOT_DIR` (launcher headless PNG dump), `RUST_LOG` / `UFC_LOG_FORMAT=json` (node tracing).

## Testing, CI and fuzzing

- **CI gate order:** `cargo fmt --check` → `cargo clippy --all-targets -- -D warnings` → `cargo test --all` → `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` on Linux, macOS and Windows; a separate `web` job builds `tools/explorer`, runs vitest, installs headless Chromium, runs axe-core over all routes in both themes and runs screenshot regression.
- **Golden fixtures:** `crates/ufc-core/tests/golden/*.json` (serialization, tx types, SMT, witness v2, receipts, ABI), `crates/ufc-wallet/tests/golden/wallet.json`, `crates/ufc-net/tests/golden/framing.json`, `crates/ufc-vm-wasm/tests/golden/*.json`, `crates/ufc-ui/tests/golden/*` and `tools/explorer/tests/golden/screenshots.json`. They pin bytes/addresses/rendering — do not regenerate without a deliberate format/render change.
- **Proptests:** serialization roundtrip/canonicality (10k cases), state roundtrip, wallet, VM limits/gas, witness proofs.
- **Fuzzing (`fuzz/` is a separate nightly workspace):** targets `serialize_roundtrip`, `framing_decode`, `vm_host_functions`, `gas_metering`, `abi_codec`. From `fuzz/`: `cargo +nightly fuzz build`; smoke e.g. `cargo +nightly fuzz run serialize_roundtrip -- -max_total_time=60`. CI currently has a build-only, `continue-on-error` fuzz job; continuous fuzzing (0 crashes over 30 days) remains a Stage 9 TODO (`UFC-154`).
- **Contract/UI gates:** compile-fail doctest for key isolation (invariant #24), WCAG AA contrast test, i18n parity, deterministic headless launcher screenshots, axe-core 0 critical violations, web tx-codec golden parity Rust↔TypeScript.
- Scripts and environment notes: [`../AGENTS.md`](../AGENTS.md).

## Roadmap

UltraFasterCoin is planned in dependency stages with per-stage Definition of Done; no calendar dates. Full plan: [`ROADMAP.md`](ROADMAP.md).

| Stage | Theme | Current snapshot |
|---|---|---|
| 0 | Foundation: workspace, serialization, wallet, genesis, limits, CI, threat model/TLA+ skeleton, UI foundation | Mostly complete; UFC-015/016 threat model/TLA+ drafts await human review |
| 1 | Core + WASM VM + SMT state + first UI client | Implementation tasks marked DONE; closeout findings in [`stage1_dod_audit.md`](stage1_dod_audit.md) |
| 2 | DAG mempool: Narwhal workers/primary/certificates (BLS) | Planned (`TODO` in BACKLOG; ADR-0001) |
| 3 | BFT ordering: Bullshark finality + multi-validator devnet | Planned (ADR-0002) |
| 4 | Storage: RocksDB, indexer base, witnesses/snapshot sync, pruning | Planned (ADR-0016/0017) |
| 5 | Dev-experience + AI agents: MCP/ACP, SDK, devnet, explorer/faucet | Planned (UI foundation/client already delivered early) |
| 6 | Economics + validator layer: staking, fee market, MEV/UFIP signaling | Types/formulas exist; protocol planned (ADR-0018/0019/0020) |
| 7 | Sharding: Nightshade A → Cerberus B, cross-shard receipts, resharding | Planned (ADR-0003/0021/0022) |
| 8 | Rollup (zkVM) + payment/state channels | Planned (ADR-0004/0005; blob tx types exist but DA unavailable) |
| 9 | Security: formal verification, external audit, bug bounty | Planned (ADR-0023/0024; reproducible builds groundwork exists) |

Cross-cutting tracks (security maintenance, governance UFIP process registry, docs site, benchmarks, ops) are tracked in `BACKLOG.md` alongside the stage tasks.

## Documentation map

### Analytics (`analytics/`)

- [`ARCHITECT.md`](ARCHITECT.md) — target architecture, 30 consensus invariants, STRIDE threat model, crate boundaries, anti-goals.
- [`ROADMAP.md`](ROADMAP.md) — Stage 0..9 plan, dependency graph, per-stage Definition of Done.
- [`BACKLOG.md`](BACKLOG.md) — all `UFC-XXX` tasks with track, dependencies, ADR/spec/invariant links and status (single source of task status).
- [`ECONOMICS.md`](ECONOMICS.md) / [`ECONOMICS_RUS.md`](ECONOMICS_RUS.md) — token economics model, supply/emission, fees, staking, MEV, open questions (English/Russian).
- [`prompt-stage0.md`](prompt-stage0.md) / [`prompt-stage1.md`](prompt-stage1.md) — executable stage prompts (P0/P1) and closeout rules.
- [`stage0_dod_audit.md`](stage0_dod_audit.md) / [`stage1_dod_audit.md`](stage1_dod_audit.md) — independent DoD audits with evidence and FAIL/open items.
- [`BUGFIXES-stage1.md`](BUGFIXES-stage1.md) — Stage 1 bugfix audit trail.

### ADRs (`docs/ADR/`)

The full Nygard-style ADR set (0001–0024, statuses and index) is in [`docs/ADR/README.md`](../docs/ADR/README.md). Highlights:

- Consensus/network: [0001 Narwhal DAG](../docs/ADR/0001-dag-mempool-narwhal-vs-hashgraph.md), [0002 Bullshark](../docs/ADR/0002-bft-ordering-bullshark-vs-jolteon-hotstuff.md), [0003 sharding](../docs/ADR/0003-sharding-nightshade-phase-a-cerberus-phase-b.md), [0009 Noise XX](../docs/ADR/0009-p2p-tcp-noise-xx.md), [0016 RocksDB schema](../docs/ADR/0016-storage-rocksdb-schema.md), [0017 snapshot sync](../docs/ADR/0017-snapshot-sync-witness-wire.md), [0021 cross-shard receipts](../docs/ADR/0021-cross-shard-receipt-protocol.md), [0022 resharding](../docs/ADR/0022-resharding-protocol.md).
- Execution/state/crypto: [0004 zk-rollup](../docs/ADR/0004-zk-rollup-zkvm-da-blobs.md), [0005 channels](../docs/ADR/0005-payment-state-channels-acp.md), [0006 crypto](../docs/ADR/0006-crypto-secp256k1-bls12-381.md), [0007 wasmi VM](../docs/ADR/0007-vm-wasm-wasmi.md), [0008 SMT/witness](../docs/ADR/0008-state-smt-witness-v2.md), [0014 gas](../docs/ADR/0014-gas-metering.md), [0015 precompiles](../docs/ADR/0015-precompiles.md).
- Agent/economics/governance: [0010 agent = EOA](../docs/ADR/0010-agent-orientation-agent-equals-eoa.md), [0011 MCP/ACP facades](../docs/ADR/0011-mcp-acp-agent-facades.md), [0012 UFIP](../docs/ADR/0012-governance-ufip-activation-epoch.md), [0018 staking](../docs/ADR/0018-staking-slashing.md), [0019 fee market](../docs/ADR/0019-fee-market-eip1559-multidim.md), [0020 on-chain UFIP signaling](../docs/ADR/0020-ufip-onchain-signaling.md).
- UI/process: [0013 design system](../docs/ADR/0013-professional-ui-design-system.md), [0023 external audit](../docs/ADR/0023-external-audit-firm.md), [0024 bug bounty](../docs/ADR/0024-bug-bounty-scope.md).

### Specs, security, ops and code docs

- [`docs/spec/dag_consensus.tla`](../docs/spec/dag_consensus.tla) — TLA+ safety/liveness skeleton for DAG consensus (draft; Stage 0/Stage 9).
- [`docs/security/THREAT_MODEL.md`](../docs/security/THREAT_MODEL.md) — STRIDE threat model draft.
- [`docs/ops/REPRODUCIBLE.md`](../docs/ops/REPRODUCIBLE.md) — reproducible build notes.
- Crate docs: [`ufc-core`](../crates/ufc-core/README.md), [`ufc-vm-wasm`](../crates/ufc-vm-wasm/README.md), [`ufc-wallet`](../crates/ufc-wallet/README.md), [`ufc-net`](../crates/ufc-net/README.md), [`ufc-storage`](../crates/ufc-storage/README.md), [`ufc-node`](../crates/ufc-node/README.md), [`ufc-api`](../crates/ufc-api/README.md), [`ufc-ui`](../crates/ufc-ui/README.md).
- Web client: [`tools/explorer/README.md`](../tools/explorer/README.md).
- Process/community: [`../AGENTS.md`](../AGENTS.md), [`../CONTRIBUTING.md`](../CONTRIBUTING.md), [`../SECURITY.md`](../SECURITY.md), [`../CHANGELOG.md`](../CHANGELOG.md), [`../LICENSE`](../LICENSE).

## Governance, honesty and security

- **UFIP process:** consensus changes after genesis freeze require an UFIP and an activation epoch (ADR-0012/0020). ADRs are immutable once accepted; revisions are amendments or superseding records in [`docs/ADR/`](../docs/ADR/).
- **Honesty invariant (#29):** typed errors for every unsupported path; UI renders `common.unavailable` instead of mock balances/blocks; docs state what is real vs planned; non-locally-verifiable claims (CI runs, fuzz statistics) are marked as such.
- **Security policy:** private vulnerability reporting via GitHub Security Advisories; see [`../SECURITY.md`](../SECURITY.md). A bug bounty is scoped in ADR-0024 and planned with the external audit (ADR-0023).
- **Current security boundary:** single-validator regtest only, no real-value network, no public endpoints, no token or sale. Treat any claim of an official UltraFasterCoin wallet/release as fraudulent until an official tagged release exists.

## Contributing and support

Contributions are welcome — issues, PRs, docs fixes, tests, fuzz findings and review of the threat model/TLA+ drafts.

1. Read [`../CONTRIBUTING.md`](../CONTRIBUTING.md), [`../AGENTS.md`](../AGENTS.md) and the relevant ADR/ARCHITECT sections.
2. Fork, branch from `main`, keep changes consistent with crate boundaries and determinism rules; update `BACKLOG.md` / docs in the same commit as the artifact they describe.
3. Run the CI checks locally (fmt, clippy `-D warnings`, tests, docs; web gates when touching `ufc-ui`/`tools/explorer`).
4. Report security issues privately per [`../SECURITY.md`](../SECURITY.md), not in public issues.

If UltraFasterCoin is useful or interesting to you, **please star the repository** — stars help other Rust/consensus/agent builders discover the project and keep momentum visible.

- ⭐ [Star UltraFasterCoin](https://github.com/Reider85/UltraFasterCoin/stargazers) · 🍴 [Fork it](https://github.com/Reider85/UltraFasterCoin/fork) · 🐛 [Issues](https://github.com/Reider85/UltraFasterCoin/issues)
- 🏠 [Short landing page](../README.md) · 📜 [Contributing](../CONTRIBUTING.md) · 🔐 [Security](../SECURITY.md)

## Star history and license

[![Star History Chart](https://api.star-history.com/svg?repos=Reider85/UltraFasterCoin&type=Date&variant=adaptive)](https://star-history.com/#Reider85/UltraFasterCoin&Date)

Licensed under the **Apache License, Version 2.0** — see [`../LICENSE`](../LICENSE) for the full text.

> **Pre-release snapshot.** No token, no sale, no running public chain. The Apache-2.0 license covers source code only; it does not grant any right to operate a network or issue assets. Ultimate truth for stage status is [`BACKLOG.md`](BACKLOG.md) plus the code at the referenced commit.

**Star it · Fork it · Read the ADRs · Watch a DAG grow.**
