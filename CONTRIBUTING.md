# Contributing to UltraFasterCoin

Thanks for helping make UltraFasterCoin better. This document is the single source of truth for how contributions are made here: environment setup, workflow, commit conventions, review bar, and the rules that keep the future chain deterministic and safe.

---

## Table of contents

1. [Ways to contribute](#ways-to-contribute)
2. [Read this first](#read-this-first)
3. [Development setup](#development-setup)
4. [Workflow](#workflow)
5. [Commit conventions](#commit-conventions)
6. [Checks before you push](#checks-before-you-push)
7. [Code style](#code-style)
8. [Testing](#testing)
9. [Fuzzing](#fuzzing)
10. [Determinism rules](#determinism-rules)
11. [Consensus and protocol changes](#consensus-and-protocol-changes)
12. [Pull request checklist](#pull-request-checklist)
13. [Branching and releases](#branching-and-releases)
14. [Security](#security)
15. [License](#license)

---

## Ways to contribute

- **Bug reports and feature requests** — open a GitHub issue. Include Rust version, OS, and reproduction steps for bugs.
- **Pull requests** — see the workflow and checklist below. Reference the `UFC-XXX` task id from [`analytics/BACKLOG.md`](analytics/BACKLOG.md) if one exists.
- **Security vulnerabilities** — do **not** open a public issue. Follow [`SECURITY.md`](SECURITY.md) and use GitHub private vulnerability reporting.
- **Serialization breaks, fuzz crashes, keystore findings** — the golden-vector suites and fuzz targets exist precisely to catch these; a crash from either is always welcome.

---

## Read this first

| Document | Why |
|----------|-----|
| [`AGENTS.md`](AGENTS.md) | Developer guide: toolchain, build commands, crate boundaries, test entry points, fuzzing gotchas |
| [`analytics/ARCHITECT.md`](analytics/ARCHITECT.md) | Target architecture; §5 lists the 30 invariants a PR must not regress; §6 is the STRIDE threat model |
| [`analytics/ROADMAP.md`](analytics/ROADMAP.md) | Stage plan (Stage 0 → Stage 9) and per-stage Definition of Done |
| [`analytics/BACKLOG.md`](analytics/BACKLOG.md) | The 173 tracked tasks (`UFC-001`…`UFC-173`) and their statuses |
| [`docs/ADR/`](docs/ADR/) | All accepted architectural decisions (0001–0024) |

**Rule of thumb:** if your change touches architecture, consensus, cryptography, serialization, storage layout, or wire format, there must be an ADR — either an existing one you follow, or a new one you propose *before* the code. For consensus-rule changes, additionally a UFIP with an activation epoch (see [Consensus and protocol changes](#consensus-and-protocol-changes)).

---

## Development setup

**Prerequisites:** the toolchain is pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (`1.97.1`) — run plain `cargo` commands and rustup picks the right version automatically; never add `+stable` (rustup overrides it anyway).

```bash
git clone https://github.com/Reider85/UltraFasterCoin.git
cd UltraFasterCoin
cargo check
cargo test --all
```

Notes:

- The node verifies `EXPECTED_GENESIS_HASH` at startup and reads `config/genesis.json` — run binaries from the repository root, or set `UFC_GENESIS_PATH`. The embedded launcher uses `config/genesis.regtest.json` (`chain_id = 3`, `rufc1`) with `EXPECTED_REGTEST_GENESIS_HASH` and `UFC_REGTEST_GENESIS_PATH`.
- `deny.toml` exists for `cargo-deny`, but it is **not yet wired into CI**; do not assume it ran.

---

## Workflow

1. **Fork** and create a feature branch off `main`.
2. **Decide the artifact class:**
   - Architecture / consensus / crypto / serialization / storage change → **ADR first** (`docs/ADR/`; ADRs are immutable once accepted — only superseded by a new ADR). ADR-0001 through ADR-0024 are already accepted: follow them, do not recreate them.
   - Consensus-rule change → **UFIP** (UltraFasterCoin Improvement Proposal) + activation epoch, per [ADR-0012](docs/ADR/0012-governance-ufip-activation-epoch.md).
   - Bug fix → reference the issue or `UFC-XXX` id if one exists.
3. **Write code** following the style and determinism rules below.
4. **Run checks** (see the next section) — all green before pushing.
5. **Open a PR** against `main` with: motivation, design summary, ADR/UFIP references, and test evidence (commands you ran + results).
6. **Update the backlog in the same commit** — see [Commit conventions](#commit-conventions).

### Documentation updates

`AGENTS.md`, `README.md`, and `analytics/BACKLOG.md` are updated **only in the same commit as the artifact they describe**. A stage is never declared complete in prose — completion is declared by the stage's Definition of Done in `ROADMAP.md` and, from the first tagged release, by an annotated git tag. Non-locally-verifiable facts (CI runs, fuzz statistics) must be marked as such, never silently omitted — the Honesty invariant (#29) applies to prose too.

---

## Commit conventions

**Format:** `type(scope): description (UFC-XXX, UFC-YYY)`

```
feat(core): canonical binary encoding for tx/genesis, txid via blake3 (UFC-006, UFC-007)
test(wallet): keystore AES-256-GCM + PBKDF2 round-trip (UFC-009)
docs: stage0 prompt backlog
```

- `type` is one of `feat`, `fix`, `test`, `docs`, `chore`, `refactor`.
- `UFC-XXX` is the task id from `analytics/BACKLOG.md`; docs/chore commits may omit it.
- **One prompt = one commit.** The corresponding `BACKLOG.md` status change (`DONE (P0-XX)`) lands in **the same commit**, never a follow-up.
- **One logical change = one commit.** Do not mix an ADR, unrelated refactors, and a feature in one commit.

---

## Checks before you push

Run exactly these — CI runs the same pipeline on three platforms:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

Notes:

- The workspace promotes `clippy::unwrap_used`, `clippy::expect_used`, `clippy::print_stdout`, `clippy::print_stderr` to errors via `-D warnings`. In integration tests use `#![allow(clippy::unwrap_used, clippy::expect_used)]`; in a lib crate use `#![cfg_attr(test, allow(...))]`.
- `wallet_keystore` takes ~13 seconds per run (PBKDF2 with 210k iterations) — that is expected, not a hang.
- Run tests from the repository root so `config/genesis.json` resolves (or set `UFC_GENESIS_PATH`).
- If `cargo fmt --all` produces diffs only because the rustfmt channel changed, commit formatting as a separate style commit.

---

## Code style

- **Rust edition and formatting:** format with `cargo fmt`; no style debates in review.
- **No comments unless explaining *why*** (trade-offs, deviation from a spec, invariant rationale). Code should be self-documenting.
- **Logging:** `tracing` only. The single initialization point is `ufc_node::init_tracing` (`RUST_LOG`, `UFC_LOG_FORMAT=json`). `println!`/`eprintln!` are forbidden in library and binary code.
- **Errors:** typed `thiserror` errors in `error.rs`. Anything unimplemented is a typed stub — `Error::NotImplemented { feature, issue }` — never fake data (Honesty, invariant #29).
- **Pure core, impure shell:** `crates/ufc-core` has **zero I/O**. Network, storage and wallet crates are periphery around it.
- **Crate boundaries are directional** (ARCHITECT §9.1): `ufc-core` → `ufc-net` / `ufc-storage` / `ufc-wallet` → `ufc-node` (lib + bin) → `ufc-api`. `ufc-node` must never depend on `ufc-api` (that is a cycle).
- **Consensus bytes only via `ufc_core::serialize`.** `serde_json` is allowed only in config, api and explorer code, and in tests.

---

## Testing

- **Unit tests** live in `#[cfg(test)]` modules next to the code.
- **Golden fixtures** in `crates/{ufc-core,ufc-wallet,ufc-net}/tests/golden/*.json` break when the encoding, HD derivation, or wire frame changes — that is their purpose. Do **not** regenerate them without a reason (and an ADR if the reason is a format change).
- **Targeted entry points:**
  - `cargo test -p ufc-core --test golden_vectors`
  - `cargo test -p ufc-core --test serialize_proptest` (10k cases)
  - `cargo test -p ufc-wallet --test wallet_keystore` (~13 s, PBKDF2 210k)
  - `cargo test -p ufc-net --test framing`
  - `cargo test -p ufc-node --test genesis`
- **Key isolation is compile-checked** (invariant #24): a compile-fail doctest in `ufc-wallet/src/keystore.rs` forbids passing an `OperatorKeystore` where an `AgentKeystore` is expected. Never weaken this split.
- **Property tests** with `proptest` for consensus-critical logic (serialization is already covered; extend the pattern to anything new on the consensus path).
- A new behavior needs a test. A fixed bug needs a regression test.

---

## Fuzzing

- `fuzz/` is a **separate workspace** (its own `[workspace]` and `Cargo.lock`), not a member of the root workspace. From inside `fuzz/`:
  ```bash
  cargo +nightly fuzz build
  cargo +nightly fuzz run <target> -- -max_total_time=60   # local smoke
  ```
- The CI fuzz job is currently **build-only** with `continue-on-error` — a green CI fuzz job does not mean the targets ran; state locally what you actually executed.
- **Windows hosts:** libFuzzer fails with `STATUS_DLL_NOT_FOUND` unless the sanitizer DLLs from VS Build Tools are on PATH (`...\VC\Tools\MSVC\...\bin\Hostx64\x64`). DLLs from the LLVM distribution give `STATUS_ENTRYPOINT_NOT_FOUND` — use the MSVC path.

---

## Determinism rules

The future chain must be byte-identical across all nodes. Every new function on a consensus-, storage-, or network-path must satisfy:

1. **No `SystemTime::now()` / `Instant::now()`** in encoding, validation, or consensus logic. Time enters only through explicit injected edges; wall clock at load/config edges must be documented as non-consensus.
2. **No `thread_rng()` / `OsRng`** in hot paths. `OsRng` is allowed only for one-time key generation.
3. **Key encoding is pure:** canonical binary encoding from `ufc_core::serialize` only — sorted iteration stays deterministic; lexicographic order must not depend on `HashMap` order or arrival time.
4. **Genesis is fixed:** `EXPECTED_GENESIS_HASH` (testnet fixture) and `EXPECTED_REGTEST_GENESIS_HASH` (embedded regtest fixture) are hardcoded in `ufc-core/src/lib.rs` and verified at startup. Anything that changes either is a hard fork — needs an ADR and a deliberate decision.
5. **Reproducibility:** round-trip and codec tests must pass identically across runs and platforms.

Violations of these rules are review-blocking.

---

## Consensus and protocol changes

- **Consensus rules change only via UFIP + activation epoch** ([ADR-0012](docs/ADR/0012-governance-ufip-activation-epoch.md)). Sharded chains number epochs globally — activation is by epoch, never by height. No silent rule changes, ever.
- **Canonical serialization** (`ufc_core::serialize`, blake3 digests) is the wire truth. Changing canonical bytes is a hard fork.
- **The DAG consensus stack is ADR-locked:** Narwhal-style DAG mempool ([ADR-0001](docs/ADR/0001-dag-mempool-narwhal-vs-hashgraph.md)) and Bullshark ordering ([ADR-0002](docs/ADR/0002-bft-ordering-bullshark-vs-jolteon-hotstuff.md)). Revisiting these decisions requires a superseding ADR, not a PR discussion.
- **Wire compatibility:** unknown/future message types are logged and ignored, never crashed on; malformed *known* messages are errors.

---

## Pull request checklist

Reviewers run this (derived from `ARCHITECT.md` §5 invariants and §1 principles):

```
[ ] Pure core: ufc-core has 0 I/O; nothing in it gained fs/net/db access
[ ] Crate boundaries respected (ARCHITECT §9.1); no new ufc-node → ufc-api edge
[ ] Consensus bytes only via ufc_core::serialize; serde_json only in config/api/tests
[ ] Invariants 1–30 not regressed (ARCHITECT §5) — name the ones your change touches
[ ] Threat model: new attack surface? Note it (docs/security/ once UFC-015 lands)
[ ] Honesty: unimplemented parts are typed Error::NotImplemented stubs, no fake data
[ ] Determinism rules satisfied (no wall clock / RNG in hot paths)
[ ] Golden vectors unchanged — or regenerated deliberately with an ADR reference
[ ] Keystore split intact: OperatorKeystore vs AgentKeystore never interchanged (#24)
[ ] Logging via tracing only; no println!/eprintln!
[ ] ADR for architectural decisions; UFIP for consensus-rule changes
[ ] Tests: unit + proptest (where consensus-critical) + regression for the fix
[ ] cargo fmt / clippy -D warnings / test --all / cargo doc green locally
[ ] BACKLOG.md status updated in the same commit (DONE (P0-XX) / UFC-XXX)
```

---

## Branching and releases

- **`main`** — the only long-lived branch. PRs require passing CI on all three platforms.
- **Per-push prereleases.** `.github/workflows/release.yml` runs on every push to any branch (and on manual `v*` tags), creating a unique prerelease tag `v<base>-push.<run>.<attempt>-g<sha>` and a GitHub Release with the build artifact, `SHA256SUMS.txt`, keyless cosign signature and SLSA provenance. The base version follows the latest released section of `CHANGELOG.md` (`0.1.0 — foundation`, `0.2.0 — core + VM + state`, …); changelog-driven versioning is tracked separately under UFC-172. These are automated push builds, not stable stage releases — a stage is declared complete only by its Definition of Done verification in `ROADMAP.md`, never in prose.
- **Reproducible builds** (UFC-017): `release.yml` performs two clean `--locked --release` builds and compares SHA256, signs keyless via GitHub OIDC and verifies cosign + SLSA provenance. See [`docs/ops/REPRODUCIBLE.md`](docs/ops/REPRODUCIBLE.md) for verification commands and the exact determinism boundaries.

---

## Security

- **No secrets in code or config.** Keys live only in the encrypted keystore (AES-256-GCM, PBKDF2 ≥210k iterations). Config files carry non-secret settings only.
- **Report vulnerabilities privately** per [`SECURITY.md`](SECURITY.md) — use GitHub private vulnerability reporting; do not open a public issue.

---

## License

By contributing, you agree your contributions are licensed under the **Apache License, Version 2.0** (see [`LICENSE`](LICENSE)).

---

## Questions

Open a GitHub issue for design discussion. For anything security-sensitive, use the private channel in [`SECURITY.md`](SECURITY.md).
