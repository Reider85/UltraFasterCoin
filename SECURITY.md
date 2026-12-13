# SECURITY.md — UltraFasterCoin Security Policy

**Version:** 1.0
**Date:** 2026-12-13
**Status:** Active

---

## 1. Security Contacts

We take security seriously. If you discover a security vulnerability, please report it responsibly.

**Contact methods:**

- **GitHub Security Advisories (preferred):** [private vulnerability reporting](https://github.com/Reider85/UltraFasterCoin/security/advisories/new)
- **GitHub Security Advisories page:** [github.com/Reider85/UltraFasterCoin/security/advisories](https://github.com/Reider85/UltraFasterCoin/security/advisories)

There is no dedicated security email yet; until one is published, GitHub private vulnerability reporting is the only supported channel. A bug bounty is scoped in [ADR-0024](docs/ADR/0024-bug-bounty-scope.md) and will launch together with the external audit ([ADR-0023](docs/ADR/0023-external-audit-firm.md)) per the Stage 9 plan — offers to break the code earlier are welcome as advisory reports.

---

## 2. Supported Versions

| Version | Status | Support Type |
|---------|--------|--------------|
| `main` @ Stage 0 (Foundation) | ✅ Current | Full support |
| No tagged releases exist yet | — | — |

The project is pre-release: there is no chain, no token, and nothing of value to lose yet. The first tagged release (`0.1.0 — foundation`) follows the Stage 0 Definition of Done in [`analytics/ROADMAP.md`](analytics/ROADMAP.md).

---

## 3. Reporting a Vulnerability

### How to report

1. **Private disclosure** — use GitHub private vulnerability reporting (link above). Do not open a public issue.
2. **Include details** — enough for us to reproduce without guessing.

### Required information

- **Description** — clear description of the vulnerability
- **Steps to reproduce** — commands or code paths; note the exact commit SHA if possible
- **Expected vs actual behavior** — what should happen vs what happens
- **Impact** — potential impact (consensus divergence, key disclosure, DoS, …)
- **Environment** — OS, Rust toolchain version (see `rust-toolchain.toml`), relevant `UFC_*` env vars
- **Proof of concept** — minimal reproducer when applicable

### Response times

- **Critical:** within 48 hours
- **High:** within 72 hours
- **Medium:** within 1 week
- **Low:** within 2 weeks

---

## 4. Security Scope

### In scope

- Canonical serialization and consensus byte handling (`ufc-core`, `ufc_core::serialize`)
- Cryptographic implementations — secp256k1 ECDSA, BLS12-381, blake3, keccak ([ADR-0006](docs/ADR/0006-crypto-secp256k1-bls12-381.md))
- Key management: keystore (AES-256-GCM, PBKDF2 ≥210k), HD derivation (BIP-39/44), the `OperatorKeystore` / `AgentKeystore` split (invariant #24)
- Wire framing and future Noise XX transport ([ADR-0009](docs/ADR/0009-p2p-tcp-noise-xx.md)) — length-prefixed framing with pre-allocation size checks
- Replay protection (`chain_id`, monotonic nonce) and genesis determinism (`EXPECTED_GENESIS_HASH`)
- Fuzz targets in `fuzz/` (serialize, framing)
- Anything that can become consensus-relevant before mainnet

### Out of scope

- Third-party dependencies, unless the flaw is exploitable through this codebase
- Operating system vulnerabilities
- Network infrastructure
- Documentation examples, unless they demonstrate a security issue in real code

---

## 5. Security Best Practices

### For users

- There is nothing to run with real value yet — no token, no sale, no chain (Stage 0). Treat any binary claiming to be an UltraFasterCoin wallet as fraudulent until an official release exists.
- Keep your keystore password strong; the keystore uses AES-256-GCM with PBKDF2 ≥210k iterations, but that does not help a weak password.
- Never commit keystores or seed phrases.

### For developers

- Follow [`CONTRIBUTING.md`](CONTRIBUTING.md) — especially the determinism rules and the review checklist.
- `unwrap`/`expect`/`println!`/`eprintln!` are lint-errors in this workspace; keep it that way.
- Run the fuzz smoke (`cargo +nightly fuzz run <target> -- -max_total_time=60`) before pushing codec changes.
- Any new attack surface should be cross-checked against the STRIDE threat model (ARCHITECT §6) once `THREAT_MODEL.md` lands (UFC-015).

---

## 6. Security Incidents

### Incident response

1. **Containment** — isolate affected systems
2. **Investigation** — determine root cause and impact
3. **Mitigation** — implement fixes and patches
4. **Communication** — notify affected parties via a GitHub Security Advisory
5. **Prevention** — add a regression test and, where relevant, a fuzz target

### Past incidents

None — the project started in December 2026 and is at Stage 0.

---

## 7. Security Verification (planned and actual)

### In place today

- Lint gates promoted to errors (`-D warnings`), including `unwrap_used`, `expect_used`, `print_stdout`, `print_stderr`
- Serialization golden vectors + 10k-case proptest (`serialize_proptest`)
- Keystore round-trip integration tests (`wallet_keystore`)
- Framing tests with pre-allocation size checks
- Fuzz targets for serialization and framing (build-only in CI so far)
- CI on three platforms with `cargo test --all` and doc warnings as errors

### Planned (tracked in [`analytics/BACKLOG.md`](analytics/BACKLOG.md))

- **UFC-015** — STRIDE threat model document (vectors from ARCHITECT §6)
- **UFC-016** — TLA+ specification skeleton for the DAG consensus (safety + liveness)
- **UFC-017** — reproducible builds (cosign + SLSA provenance)
- Continuous fuzzing with a 0-crashes/30-days gate before any mainnet candidate (invariant #30)
- External audit and bug bounty — Stage 9 ([ADR-0023](docs/ADR/0023-external-audit-firm.md), [ADR-0024](docs/ADR/0024-bug-bounty-scope.md))

---

## 8. Resources

- [`CONTRIBUTING.md`](CONTRIBUTING.md) — determinism rules, review checklist, fuzzing workflow
- [`analytics/ARCHITECT.md`](analytics/ARCHITECT.md) §5 — the 30 invariants; §6 — the STRIDE threat model
- [`docs/ADR/0006`](docs/ADR/0006-crypto-secp256k1-bls12-381.md), [`ADR-0009`](docs/ADR/0009-p2p-tcp-noise-xx.md), [`ADR-0023`](docs/ADR/0023-external-audit-firm.md), [`ADR-0024`](docs/ADR/0024-bug-bounty-scope.md) — security-relevant decisions

---

*Last updated: 2026-12-13*
