# ECONOMICS.md — UltraFasterCoin Economic Model: Target Design and Current State

**Document version:** 1.0  
**Date:** 2026-12-22  
**Russian version:** [ECONOMICS_RUS.md](ECONOMICS_RUS.md)  
**Repository baseline:** `31e2a59` (2026-12-22)  
**Status:** analytical status document. It is not a protocol specification, token offering, investment, financial, legal, or tax advice.

**Primary sources:** [`ARCHITECT.md`](ARCHITECT.md) §3.5, §3.15, §5, §7–§8, §11–§12; [`ROADMAP.md`](ROADMAP.md) Stages 1, 3, 6, 7 and 8; [`BACKLOG.md`](BACKLOG.md); ADR-0014, ADR-0018, ADR-0019, ADR-0020, and the Stage 7/8 ADRs; `config/genesis.json`; the current `crates/` implementation.

> **How to read this document.** A statement tagged **[CODE]** is verified in the current
> repository. **[DESIGN]** is a stated target in ARCHITECT, ROADMAP, or an accepted ADR, but
> is not implemented. **[OPEN]** means the sources do not define a value, formula, or rule,
> so no number should be assumed. ADRs marked "Accepted (design)" are architectural decisions,
> not features shipped in the code.
>
> This document is subordinate to the sources listed above. If it conflicts with them, they
> win. Where this document proposes implementation checks or scenario calculations, that is
> explicitly labelled and is not a consensus rule.

> **Relationship to Strangecoin.** `C:/projects/strangecoin/analytics/ECONOMICS.md` was used
> as a structural reference for a code-reality-first presentation. Its facts, parameters,
> tokens, PoW, halving schedule, SCIP process, and founder-income calculations belong to
> Strangecoin and do not apply to UltraFasterCoin. UltraFasterCoin has no PoW, no mining,
> no halving schedule, and no SCIP process.

---

## 0. Executive summary

- UltraFasterCoin (UFC) is pre-launch. The repository has no runnable network, public
  endpoint, live token, token sale, or running economy. The README states this directly
  **[CODE]** (`README.md`, "Getting started"). **[DESIGN]** ARCHITECT describes the intended
  Layer-1 protocol, but the economic layer is mostly still a design.
- The economics-adjacent code that exists is:
  - a deterministic testnet genesis with fixed allocations, a pre-mint cap, and a tail-rate
    parameter **[CODE]** (`config/genesis.json`, `crates/ufc-node/src/genesis.rs`);
  - typed Stage 1 transaction payloads for transfer, create, call, blob, stake deposit, and
    stake withdrawal, with canonical encoding and shape validation **[CODE]**
    (`crates/ufc-core/src/tx_types.rs`, `consensus_rules.rs`, `serialize.rs`);
  - an in-process single-validator `RegtestExecutor` that credits genesis balances, applies
    signed transactions sequentially, records receipts by `txid`, executes contract calls via
    wasmi, and stores blob payloads and stake-lock slots in memory; it is not a network
    **[CODE]** (`crates/ufc-node/src/executor.rs`);
  - VM gas metering and provisional host-function gas weights **[CODE]**
    (`crates/ufc-vm-wasm/src/gas.rs`, `gas_weights.rs`);
  - account balances (`u128`) in the SMT state **[CODE]** (`crates/ufc-core/src/state.rs`).
- Gas metering is **not** a fee. A `Call` payload carries `gas_limit` and a receipt records
  `gas_used`, but no transaction carries a fee or gas price, no balance is debited for
  execution, and there is no consensus `block_gas_limit` (the executor passes placeholder
  `0`) or `min_relay_fee`.
- A Stage 1 **stake prototype** exists, not full staking. It enforces a 1,000-base-unit
  minimum per deposit, debits the sender, and adds the amount to an aggregate per-validator
  locked slot in SMT storage. Withdrawal is immediate and has **no ownership or authorization
  check**: any signer can withdraw up to the validator's locked total. There is no
  delegation, commission, epoch rotation, reward, 5% cap, slashing, or unbonding.
- Tail-emission activation, fee burning, fee-to-validator distribution, shard fee markets,
  blob data fees, rollup sequencing economics, and channel deposits are all **[DESIGN]** or
  **[OPEN]**. Their ticket IDs in BACKLOG are still `TODO`.
- The target model is: a fixed pre-mint cap in genesis; optional tail emission of 0.6% per
  year as a security budget; fixed gas limit plus `min_relay_fee` in Phase 0; an
  EIP-1559-like per-shard fee market later; staking with a 1,000 UFC minimum and a 5% maximum
  stake per validator; slashing for provable consensus faults; and multidimensional fees
  separating compute from blob data. These are targets, not current rules.
- Several load-bearing parameters are genuinely undefined: the base unit and decimals, the
  base and periodicity of the 0.6% tail rate, when tail emission activates, block gas limit,
  minimum relay fee, fee-market curve, burn share, validator fee split, epoch length,
  reward distribution, slashing percentages, unbonding duration, and blob pricing. See §12.
- At baseline, the BACKLOG summary reports 53/177 tasks `DONE`, including Stage 1 13/17 and
  Stage 6 3/12. Stage 1 `UFC-033` and `UFC-034` closed under P1-08; economics (`UFC-035`),
  governance (`UFC-036`), and differential/fuzz/end-to-end work (`UFC-037`) remain `TODO`.
  The three closed Stage 6 tasks are ADRs (UFC-100..102), not implemented staking,
  slashing, or fee-market code.

---

## 1. What the code actually implements

| Area | Current reality | Evidence |
|---|---|---|
| Network and launch | No runnable network, public endpoint, token, token sale, or running chain; README states this directly | `README.md` ("There is no runnable network or public endpoint yet"; "No token, no sale, no running chain yet") **[CODE]** |
| Genesis parsing and integrity | JSON is converted to the canonical `Genesis` type, allocations are sorted by address, and the result is hashed with blake3; node startup compares it with `EXPECTED_GENESIS_HASH` | `crates/ufc-node/src/genesis.rs` (`build_genesis`, `verify_genesis`, `verify_startup_genesis`), `crates/ufc-core/src/lib.rs`, `crates/ufc-node/tests/genesis.rs` **[CODE]** |
| Genesis parameters | Testnet fixture has `chain_id=2`, two allocations, `pre_mint_cap=1_000_000_000`, `tail_emission_bps=60` | `config/genesis.json`; test `genesis_fixture_has_expected_testnet_parameters` **[CODE]** |
| Genesis semantics | The builder does not check that allocation sum ≤ cap, reject duplicate addresses, or validate positive amounts. `RegtestExecutor::from_genesis` credits every allocation to `blake3(address)` and merges duplicate addresses by checked addition; it does not check the cap either | `crates/ufc-node/src/genesis.rs`; `crates/ufc-node/src/executor.rs` (`from_genesis`); `crates/ufc-core/src/serialize.rs` **[CODE]** |
| Supply accounting | `RegtestExecutor::from_genesis` credits balances, but accounts store only a `u128` balance in "base units"; there is no aggregate supply variable, mint ledger, burn counter, or issuance state | `crates/ufc-core/src/serialize.rs` (`AccountWire`), `crates/ufc-core/src/state.rs`, `crates/ufc-node/src/executor.rs` **[CODE]** |
| State transition | The SMT applies/unapplies generic account/storage operations. `RegtestExecutor` now applies signed transactions sequentially: transfer, create/call via VM, blob storage, and stake deposit/withdraw; it does not deduct fees | `crates/ufc-core/src/state.rs` (`State`, `StateOp`, `Block`); `crates/ufc-node/src/executor.rs` (`RegtestExecutor`) **[CODE]** |
| Transaction schema | The outer `Transaction` envelope remains generic, but `TxPayload` now has typed bodies for transfer, create, call, blob, stake deposit, and stake withdraw, with canonical payload codecs and `check_tx_shape`. `Call` carries `gas_limit`; no payload or envelope has a fee or gas price | `crates/ufc-core/src/serialize.rs` (`Transaction`, `TX_TYPE_*`), `crates/ufc-core/src/tx_types.rs`, `crates/ufc-core/src/consensus_rules.rs` **[CODE]** |
| VM gas metering | `wasmi 2.0.6` fuel is mapped 1:1 to gas; host-function weights exist with `GAS_WEIGHTS_VERSION = 1`; out-of-gas reverts the frame. Weights and conversion are normative in ADR-0014 Amendment 1 (benchmark calibration still open, UFC-169) | `crates/ufc-vm-wasm/src/gas.rs`, `gas_weights.rs`, `executor.rs`; `docs/ADR/0014-gas-metering.md` **[CODE/DESIGN]** |
| Block gas limit | `Call` accepts `gas_limit` per execution, `check_block_gas` enforces `gas_limit ≤ BLOCK_GAS_LIMIT = 30_000_000`, and the executor puts `block_gas_limit` in block context | `crates/ufc-core/src/economics.rs` (`BLOCK_GAS_LIMIT`, `check_block_gas`), `crates/ufc-core/src/vm_traits.rs`, `crates/ufc-node/src/executor.rs` **[CODE]** |
| Receipts | `Receipt { status, gas_used, logs }` is produced for each applied regtest transaction and stored immutably by `txid` in memory. Transfer/create/blob/stake receipts report `gas_used = 0`; only `Call` uses the VM gas counter. Receipts have no fee field and are not persisted | `crates/ufc-core/src/serialize.rs`; `crates/ufc-node/src/executor.rs`; UFC-034 `DONE (P1-08)` **[CODE]** |
| Fee market | No `min_relay_fee`, base-fee logic, fee deduction, burn, or validator fee credit exists (the block gas limit is enforced, but not priced). Even successful calls with nonzero `gas_used` do not move funds; full fee market is Stage 6 (UFC-106) | `crates/ufc-node/src/executor.rs`; `analytics/BACKLOG.md` UFC-035 (`DONE`), UFC-106 **[CODE absence]** |
| Staking and slashing | A Stage 1 prototype exists: minimum 1,000 base units per deposit, debit sender, add to an aggregate per-validator SMT lock slot, immediate withdraw. It has no stake ownership mapping or withdraw authorization, no delegation, commission, epochs, rewards, slashing, 5% cap, or unbonding; full staking is Stage 6 and `UFC-103..105` are `TODO` | `crates/ufc-core/src/tx_types.rs` (`TxPayload::Stake*`, `STAKE_SLOT_KEY`, `MIN_STAKE_BASE_UNITS`); `crates/ufc-node/src/executor.rs` **[CODE/DESIGN]** |
| Tail emission | `tail_emission_bps` is serialized and pinned by the genesis hash; nothing calculates, activates, or mints it | `crates/ufc-core/src/serialize.rs`; UFC-107 `TODO` **[CODE/DESIGN]** |
| Governance | No `governance.rs`, no `consensus_version` type, no UFIP signaling, no activation-epoch mechanism in code | `crates/ufc-core/src/lib.rs` module list; UFC-036/108 `TODO` **[CODE absence]** |
| Shards, rollup, channels | No `ufc-shard`, `ufc-rollup`, or `ufc-channels` crates exist yet. A `Blob` payload and in-memory regtest blob storage exist, but no DA certificates, data-fee market, bridge, or channel logic exists. ADR-0003/0004/0005 are accepted as designs | `crates/ufc-core/src/tx_types.rs`; `crates/ufc-node/src/executor.rs`; `docs/ADR/` **[DESIGN]** |
| MEV controls | Leaderless ordering, VRF leader selection, and threshold encryption are design items; no DAG, ordering, or encrypted mempool code exists | `ARCHITECT.md` §7.4; `docs/ADR/` **[DESIGN/OPEN]** |

### 1.1 What "implemented gas" does and does not mean

Gas in the current code is an execution-resource counter. It bounds computation and is
deducted before host operations; exceeding it produces a typed `OutOfGas` error and frame
revert. The current host weights are:

| Host function | Weight (gas) |
|---|---:|
| `secp256k1_verify` | 1,000 |
| `bls_verify` | 1,500 |
| `blake3`, `keccak` | 30 each |
| `storage_read` | 100 |
| `storage_write` | 200 |
| `call`, `delegatecall`, `staticcall` | 700 each |
| `block_context` | 10 |
| `gas_left` | 2 |
| `emit_log` | 50 |
| `precompile_call` | 10 base plus the precompile-specific weight |

These values are provisional consensus-affecting parameters, not an economic price. The VM
also enforces a 24 KiB code limit, a 1 MiB per-frame storage-write limit, 1,024 call depth,
and an EIP-150-style 63/64 gas forwarding rule. None of these charges a balance, prices gas
in tokens, or enters a validator's income.

---

## 2. Actors and value flows in the target model

The following roles appear in ARCHITECT and the ADRs. Most are not implemented.

| Actor | Intended role | Intended inflows | Intended outflows / risks | Status |
|---|---|---|---|---|
| User | Submits transactions and contract calls | Receives transfers, contract results, or refunds | Pays L1 fees; pays gas on failed execution if a future rule says so (not specified) | In-process regtest transfers/calls work; network, fee charging, and fee rules are not implemented |
| AI agent | EOA wallet identity; submits tasks and payments, often through ACP and channels | Task income; channel settlements | L1 fees when settling on-chain; locked channel deposits; counterparty risk | ACP, channels, and agent payment flows not implemented |
| Validator | Produces DAG blocks and orders/commits certified blocks; selected committee member | Share of tail emission and validator fee pool | Infrastructure cost; slashing risk; locked minimum stake | Full validator role is Stage 6 design only; Stage 1 has a stake-lock prototype without rewards or committee |
| Delegator | Delegates stake to a validator | Rewards net of validator commission | Commission; slashing risk; unbonding delay | Design only; `ARCHITECT.md` §3.5 |
| Rollup sequencer | Orders rollup batches and publishes an ordering commitment before execution (v1, single sequencer) | Any rollup user fees, if defined | DA/blob costs, proof costs, slash for violating the ordering commitment | Design only (Stage 8) |
| Prover | Produces validity proofs for rollup batches | Reward model not defined ("prover marketplace" is research) | Proof-generation cost; availability requirements | Research/design only |
| Channel parties | Exchange signed off-chain updates; settle on L1 | Off-chain payments or state updates | Open/close L1 fees, locked deposits, dispute and watching costs | Design only (Stage 8) |
| Token holder / governor | Holds UFC; validators signal UFIPs with stake weight | No protocol dividends or fee share is specified for passive holders | Price exposure; inflation or fee-burn effects | No live token; governance not implemented |
| Protocol author/operator | May operate infrastructure or validators; may build agent services | Service revenue, validator income if personally operating, or external funding | No protocol-defined founder allocation or dev fund exists | Current repo has no such channel |

**Key point:** the only protocol-native income channel in the design is validator rewards
(tail emission plus fees), and that is Stage 6 work. Delegation passes part of that reward
through a commission mechanism whose formula is undefined. Infrastructure and agent-service
revenue are off-protocol business activities, not economic rules of UFC.

---

## 3. Monetary policy

### 3.1 Supply unit and decimals

The code stores balances as unsigned 128-bit integers and describes them as "base units"
**[CODE]** (`AccountWire.balance`). Documentation refers to a token called UFC and to a
minimum stake of "1000 UFC" **[DESIGN]** (`ARCHITECT.md` §7.3, ADR-0018). The Stage 1
prototype defines `MIN_STAKE_BASE_UNITS: u128 = 1000` and sets the deposit threshold to that
number, while its own comment marks the base-unit-to-UFC conversion as a
`TODO(ADR-0018 amendment)` **[CODE]** (`crates/ufc-core/src/tx_types.rs`). Nothing in the
sources defines:

- how many base units constitute one UFC;
- whether "1000 UFC" means 1,000 base units or 1,000 whole tokens (the current prototype
  applies the minimum to the raw `amount` field, i.e. 1,000 base units);
- the display precision or any divisibility convention.

**[OPEN]** The unit conversion must be fixed before any fee amount or UI display can be
correct, and the current 1,000-base-unit threshold should be confirmed as intended rather
than assumed. Adding decimals or changing the denomination affects every economic parameter
and possibly the genesis encoding/hash.

### 3.2 Testnet genesis and pre-mint

`config/genesis.json` is a testnet fixture (`chain_id = 2`; addresses use the test HRP
`tufc1`):

| Field | Value |
|---|---:|
| `chain_id` | 2 |
| `tufc1alice` allocation | 600,000,000 |
| `tufc1bob` allocation | 400,000,000 |
| Sum of allocations | 1,000,000,000 |
| `pre_mint_cap` | 1,000,000,000 |
| `tail_emission_bps` | 60 (0.60% per year, per the field comment) |

Consequences **[CODE]**:

1. The two allocations are exactly 60% and 40% of the cap.
2. The cap is already fully allocated at genesis. If "reaching the pre-mint cap" is the
   trigger for tail emission, that condition is already true at height 0. The docs do not
   describe a phased pre-mint, so there is nothing left to issue before the cap is reached.
3. The fixture is not a mainnet distribution. The chain-id convention in `serialize.rs`
   documents 1/2/3 as mainnet/testnet/regtest, so this is testnet data with placeholder
   addresses. It should not be presented as a live supply or a founder allocation.
4. Changing any genesis field changes the canonical bytes and therefore the pinned
   `EXPECTED_GENESIS_HASH`; golden and genesis tests would need updating.

**Validation gap [CODE].** Neither `build_genesis` nor `RegtestExecutor::from_genesis`
checks `sum(allocations) <= pre_mint_cap`, duplicate addresses, or zero amounts.
`RegtestExecutor::from_genesis` credits every allocation to
`account_key(address) = blake3(address_bytes)` and adds balances with checked arithmetic;
two entries that map to the same account therefore merge. It validates the chain ID through
`ChainId::from_u16`. The hash proves integrity of the chosen file, not the economic validity
of its contents. A production runtime must decide whether duplicates are merged or rejected
and must enforce the cap.

### 3.3 Tail emission: target and undefined mechanics

**[DESIGN]** ARCHITECT §7.1 says `max_supply_pre_tail` is fixed in genesis and is followed
by tail emission of `0.6%/year` as a permanent security budget for validators,
"Monero-style". ROADMAP Stage 6 (UFC-107) requires activation "by formula" when the pre-mint
cap is reached. ADR-0019 repeats the 0.6% figure. The only concrete artifact is
`tail_emission_bps = 60` in the testnet genesis **[CODE]**.

The following are **not defined** anywhere in the sources **[OPEN]**:

- **Base:** 0.6% of the fixed pre-mint cap, of current total supply, of circulating supply,
  or of another quantity.
- **Period:** per year expressed in what? There is no epoch length, block time, or
  `epochs_per_year` parameter in genesis or code. `tail_emission_bps` is documented as an
  annual rate, but an on-chain formula must specify how a year is counted.
- **Rounding:** per epoch, per block, or per year; what happens to remainders; whether the
  rate is applied to an integer supply with truncation.
- **Activation:** which exact condition starts issuance, given that the fixture already
  allocates the whole cap at genesis.
- **Formula shape:** a percentage-of-supply rate is not the same as Monero's fixed absolute
  tail reward. The phrase "Monero-style" suggests a stable absolute security budget, while
  "0.6%/year" suggests a percentage. The two imply different long-run behavior.

Illustrative interpretations (not rules; see §10 for arithmetic):

| Candidate interpretation | What must still be specified | Result for the current fixture |
|---|---|---|
| Fixed amount = 0.6% of `pre_mint_cap` per year | Year/epoch conversion, rounding, activation | 6,000,000 base units/year if applied annually |
| Percentage of current supply per year | Supply snapshot point, compounding, interaction with burns | 6,000,000 in the first year at 1,000,000,000 supply; changes whenever supply changes |
| Fixed absolute reward per block/epoch ("Monero-style") | Absolute amount, block/epoch rate | Cannot be derived from 60 bps alone |

### 3.4 Burn and supply accounting

**[DESIGN]** ADR-0019 states that part of fees is burned; the invariant is
`fee_burned + fee_to_validator = total_fees`. Fee burning is an explicitly contemplated
deflationary component, with the burn parameter left to a future UFIP.

**[CODE]** No fee, burn, or supply ledger exists. If burning is introduced and tail emission
is based on current supply, burns reduce both current supply and future tail issuance. If
tail emission is based on `pre_mint_cap`, burns do not reduce the nominal annual issuance
but do reduce total supply. That feedback loop cannot be analyzed until the tail base is
chosen (§13, Q3).

### 3.5 Tail, pre-mint, and security budget

The security budget in the target design is:

```
validator rewards = tail emission + fee_to_validator − slashing
```

**[DESIGN]** (`ARCHITECT.md` §7.3, ADR-0018). Every term except the existence of the concept
is unimplemented or parameterless:

- The annual tail amount is unknown (base and period undefined).
- `fee_to_validator` depends on the fee market, utilization, and burn share.
- The split between validators and delegators is undefined.
- Slashing amounts, destinations, and whistleblower shares are undefined.

Therefore no numeric security budget, yield, or attack cost can be calculated from the
current repository. Any figure would be a scenario, not a protocol fact.

---

## 4. Gas, fees, and the fee market

### 4.1 Gas is resource accounting, not a fee

**[CODE]** The VM counts gas to prevent unbounded computation and to make execution cost
deterministic. `RegtestExecutor` uses the gas counter for `Call` transactions: the `Call`
payload has a `gas_limit`, and the resulting receipt records `gas_used` (a VM failure also
produces a failed receipt). The code still does not:

- charge a monetary fee: `Call` has `gas_limit` but no `gas_price` or maximum fee, and no
  transaction type has a fee field;
- debit any account for execution, even when `gas_used > 0`;
- credit a validator or burn funds;
- meter simple transfer/create/stake/blob operations: their prototype receipts record
  `gas_used = 0`.

A block-wide limit `BLOCK_GAS_LIMIT = 30_000_000` is enforced via `check_block_gas`
(`ufc-core/src/economics.rs`) and passed into block context, but no fee is charged for it.

Gas weights are versioned (`GAS_WEIGHTS_VERSION = 1`) and normative in ADR-0014
Amendment 1 (benchmark-based calibration remains open, UFC-169). ADR-0014 treats
weights as consensus-affecting and any change as requiring an activation mechanism. A
golden gas file and property tests pin current `gas_used` behavior, but not an economic
price.

### 4.2 Target fee phases

| Phase | Intended mechanism | Current code | Missing for implementation |
|---|---|---|---|
| Phase 0 (Stage 1) | Fixed block gas limit plus a fixed `min_relay_fee` to make spam costly before shards | No economics constants or fee collection; `UFC-035` is `TODO`. The in-process executor has per-call `gas_limit` and a block-limit placeholder `0` | Numeric block gas limit; numeric `min_relay_fee`; asset/unit for the fee; when and from whom it is collected; what happens to it |
| Phase 1 (Stage 6) | EIP-1559-like market per shard: `base_fee` adjusts with a shard's `gas_used/target`; beacons pay a fixed fee; `fee_burned + fee_to_validator = total_fees` | No fee market; `UFC-106` is `TODO`. A call's `gas_used` is recorded but no balance is charged | Meaning of `total_fees` (execution only? includes tips/data?); base-fee update formula and bounds; target block gas; burn share; validator distribution; failed-transaction fee policy; beacon fixed-fee amount |
| Multidimensional v1 (Stage 6/8) | Compute gas and blob data gas are independent markets; blobs are priced by size with a separate data-fee market and a suggested minimum price floor | A typed `Blob` payload exists and `RegtestExecutor` stores payloads in memory. There is no blob execution, DA certificate, or data-fee market; `UFC-131` is `TODO` | Data unit, blob size limits, price curve, floor, payer/payee, and how data fees split between burn and validators |

**Fee invariant limitation.** `fee_burned + fee_to_validator = total_fees` only partitions a
fee pool. It does not define the pool, guarantee that burned funds are actually removed from
circulating balances, or say how `fee_to_validator` reaches a validator. The "burn is a UFIP
parameter" statement in ADR-0019 means the burn fraction is **[OPEN]**. A value such as a 50%
burn would split 1,000 fee units into 500 burned and 500 to validators, but 50% is only an
algebraic example, not a decision.

### 4.3 Fee-market behavior and the agent economy

**[DESIGN]** ADR-0019 rejects pure first-price auctions because unpredictable fees hurt
agent micropayments; predictable `base_fee` is called critical for `estimateTaskCost`.
It rejects a fixed fee forever because it cannot divert demand when one shard is congested.
It also rejects full multidimensional pricing at once because state and memory markets
would be uncalibrated before load data exists.

Those are qualitative design arguments. They do not specify: the response speed of
`base_fee`, the target utilization, whether fees can fall to zero, how users estimate worst-case
fees, or how a shard's price affects routing between shards. Those remain **[OPEN]** and are
prerequisites for an agent cost-estimation API.

### 4.4 Gas weights and fee weights are separate decisions

The gas metering unit and the monetary fee per gas must be kept separate. Even if a future
transaction pays `gas_price × gas_used`, the existing host weights determine how many units
of gas an operation consumes. The current weights are provisional and are not yet backed by
benchmarks; ADR-0014 names benchmarking and a regression gate as mitigation. A fee market
cannot be finalized on top of weights that may change without an activation mechanism.

---

## 5. Staking, delegation, and slashing

### 5.1 Target rules

| Rule | Target | Source | Current status |
|---|---|---|---|
| Stake registry | Stored in consensus state; deposits and withdrawals are transaction types | ARCHITECT §3.5; ADR-0018 | Typed payloads and an aggregate locked slot per validator exist in the Stage 1 regtest prototype; there is no ownership map or production registry **[CODE/DESIGN]** |
| Stake ownership and withdrawal authorization | Only a staker (or an authorized delegate) can withdraw its stake; exact model must be specified | ADR-0018 withdrawals; authorization model is not specified | **Missing**: `StakeWithdraw` credits the transaction signer and debits only a per-validator aggregate lock; any signer can withdraw up to the locked total **[CODE]** |
| Minimum stake | 1,000 UFC | ARCHITECT §7.3; ADR-0018 | Prototype rejects a deposit amount below `MIN_STAKE_BASE_UNITS = 1000` per transaction; not cumulative, and the UFC/base-unit conversion remains open **[CODE/OPEN]** |
| Maximum stake | 5% of total stake per validator | ARCHITECT §7.3; invariant 21; ADR-0018 | Not enforced; UFC-105 `TODO` |
| Committee | Top N by stake; initial target N = 40; changes by UFIP | ARCHITECT §3.5; ADR-0003 | No committee code |
| Epoch rotation | Committee rotates at epoch boundaries; new committee confirms beacon checkpoint | ROADMAP Stage 6; ADR-0018 | No epoch concept in code |
| Leader selection | VRF proportional to stake | ARCHITECT §3.5; invariant 21 | Design only |
| Delegation | Delegation with a commission | ARCHITECT §3.5; ADR-0018 | No delegation data model or commission rule |
| Slashing | Double-propose, invalid certificate, downtime beyond N epochs offline, signing a competing fork | ARCHITECT §3.5; invariant 16; ADR-0018 | No enforcement; typed slash evidence not implemented |
| Whistleblower reward | Reward for evidence of a slashable fault | ARCHITECT §7.3; ADR-0018; threat 24 | Amount, payer, and destination undefined **[OPEN]** |
| Unbonding | Withdrawal locked for a challenge window of several epochs to protect against long-range attacks | ADR-0018 consequences | Not implemented; prototype withdrawal is immediate; duration and mechanics undefined **[OPEN]** |

### 5.2 The Stage 1 stake prototype

**[CODE]** The current regtest executor implements a minimal stake lock, not the Stage 6
staking system:

- `TxPayload::StakeDeposit { validator, amount }` is validated by `check_tx_shape`: the
  amount must be at least `MIN_STAKE_BASE_UNITS` (1,000 base units). The executor debits the
  sender balance, adds the amount to the validator's aggregate slot at `STAKE_SLOT_KEY` in
  SMT storage, and creates a zero-balance account for the validator if needed.
- `TxPayload::StakeWithdraw { validator, amount }` checks only that `amount` does not exceed
  the validator's aggregate locked slot. It then credits the transaction signer and
  decrements that slot immediately. **There is no record of which account deposited, no
  check that the signer owns the stake, no unbonding delay, no minimum remaining stake, and
  no maximum-stake cap.**
- Deposits and withdrawals move units between account balances and the lock slot with
  checked arithmetic, so these operations do not mint or burn units. They do not preserve
  ownership, because withdrawal authorization is absent.
- Rewards, delegation, commission, epochs, VRF, slashing, and whistleblowers do not exist in
  the executor. BACKLOG marks full staking as Stage 6 (`UFC-103..105`).

This prototype must not be used with real value. Fixing stake ownership and withdrawal
authorization is a prerequisite for any non-test deployment, independent of the Stage 6
reward design.

### 5.3 Economic mechanics that are not specified

The design names the components but not the formulas. The following are **[OPEN]**:

1. **Epoch definition.** An epoch is described as a number of DAG rounds, but no duration,
   number of rounds, or relation to a year exists in the sources. This blocks tail
   periodicity, rotation timing, downtime thresholds, challenge periods, and governance's
   "2 epochs".
2. **Reward allocation.** It is not stated whether tail emission is split equally among
   committee members, proportionally to stake, only to block producers, or through a
   per-epoch reward pool. "Income = tail emission + fees − slashing" does not say how a
   validator's share is computed.
3. **Delegation commission.** No commission range, update rule, or payout mechanism exists.
4. **Maximum-stake semantics.** "Max stake per validator 5%" could mean self-stake,
   self-stake plus delegations, or effective voting weight. With top-N=40 and 5% each, the
   cap does not restrict committee size by itself; the handling of delegations that would
   push a validator over 5% (reject, pro-rate, or redistribute) is undefined.
5. **Minimum-stake semantics.** The prototype checks the raw deposit amount against 1,000
   base units per transaction. The rule does not say whether "1,000 UFC" means 1,000 base
   units, whether the threshold applies per deposit or to cumulative stake, or whether it is
   the validator's own bond, total stake including delegations, or both.
6. **Slashing amounts and destinations.** No percentage, cap, or escalation exists. It is not
   stated whether slashed funds are burned, added to a reward pool, paid to the
   whistleblower, or held by the protocol.
7. **Downtime rule.** "More than N epochs offline" has no N. ADR-0018 notes downtime slashing
   can punish weak infrastructure and proposes warnings, but no threshold or grace rule is
   fixed.
8. **Withdrawal path.** The unbonding duration is "several epochs"; the withdrawal queue,
   cancellation, and whether rewards continue during unbonding are unspecified.
9. **Attack-cost analysis.** Economic security depends on slashable stake and penalty size.
   Both total stake and penalty size are unspecified, so a numeric attack cost or safety
   ratio cannot be computed.
10. **Stake ownership and authorization.** No per-staker accounting or withdrawal
    authorization model is specified. The Stage 1 prototype stores only a per-validator
    aggregate and credits any withdrawing signer (§5.2). A production design needs staker
    records, authenticated withdrawal, and a clear distinction between a validator's own
    bond and delegated stake.

### 5.4 Why slashing is in the economic model at all

ADR-0018 rejects "PoS without slashing" because signing a competing fork must carry a real
cost (threat 8, nothing-at-stake). It also rejects slashing for non-provable behavior such
as latency or quality, because that creates censorship vectors. The accepted conditions are
therefore tied to cryptographic evidence: equivocation/double-propose, invalid certificates,
provable downtime beyond the threshold, and conflicting fork signatures. This is an
important constraint on any future implementation: a slashing condition must be
verifiable from evidence, not merely alleged by another validator.

---

## 6. MEV and ordering economics

**[DESIGN]** The intended mitigations are structural rather than a percentage tax:

- leaderless ordering of DAG rounds, so there is no privileged sequencing position to sell;
- VRF leader rotation proportional to stake;
- threshold-encrypted mempool is UFIP-gated research (the inherited architecture wording
  also says "SCIP-gated"; ARCHITECT §12.5 remains open, and no threshold-encryption code
  exists);
- for rollups, a sequencing/ordering commitment published in the DAG before execution;
  violating it triggers slashing;
- batch auctions are listed in the threat model as a possible mitigation, but they are not
  specified in the economic model.

**[OPEN]** There is no MEV tax, redistribution mechanism, searcher market, threshold
encryption cost model, or numeric slash for a sequencer who breaks an ordering commitment.
Censorship protection for rollups is assigned to forced inclusion (Stage 8) and DAG
availability, not to a fee rule. No MEV revenue currently exists because no ordering or
execution network exists.

---

## 7. Sharding, rollups, and channels

### 7.1 Per-shard economics (Stage 7)

- **[DESIGN]** Stage 7 introduces a beacon committee plus K shards and per-shard fee markets.
  ADR-0003 fixes initial targets N = 40 and K = 4; changing them requires a UFIP. Stage 6 must
  be closed first because sharding changes the economics to be per-shard.
- Base fees are per shard, intended to let load in one shard push demand to another or to a
  rollup. No cross-shard price-coupling formula or routing market exists.
- Beacon transactions (checkpoint, receipts root) are supposed to pay a fixed fee. The
  amount, unit, and recipient are undefined **[OPEN]**.
- Cross-shard receipts are two-phase, exactly once per `(src,dst)`, with forced inclusion
  of pending receipts. No cross-shard fee, refund, latency penalty, or relayer reward is
  specified. Fee responsibility when a cross-shard transaction stalls is **[OPEN]**.
- The `K` shards add a risk of fee-market resonance and load imbalance; ADR-0019 lists
  resonance as a risk and mentions independent curves/monitoring as mitigation, not a
  parameterized solution.

### 7.2 Rollup economics (Stage 8)

- **[DESIGN]** Data availability uses `blob` transactions in the Narwhal layer; blob data is
  priced in a separate data-fee market, separate from compute gas (ADR-0004, ADR-0019).
  Currently a `Blob` payload is type-checked, size-limited to `MAX_PAYLOAD_LEN` (64 KiB), and
  stored only in the regtest executor's in-memory `blobs` vector with `gas_used = 0` and no
  receipt fields for DA; it is not in the SMT state root and has no fee **[CODE]**.
- A single sequencer (v1) publishes an ordering commitment in the DAG before execution;
  violating it is slashable. Shared sequencing v2 via DAG certificates is a UFIP draft
  (UFC-135).
- Bridge deposits are immediate; withdrawals require a validity proof and have no
  challenge window. Proving is performed by a prover service; incremental proofs, batching,
  and a prover marketplace are listed as research/mitigations only.
- Forced inclusion protects against sequencer censorship; prover unavailability is
  addressed by a forced-inclusion queue, multiple independent provers, and fallback to L1
  execution. Neither mechanism has economic parameters yet.

**Undefined economic questions [OPEN]:** what the sequencer charges users; whether the
sequencer, the L1 bridge, or the rollup account pays DA and proof costs; the sequencer bond
and slash amount; prover compensation; the cost of forced inclusion; whether bridge fees are
separate L1 fees; blob size and data-fee floor; how users are refunded if a batch is
censored or fails. No protocol revenue formula for a sequencer exists; any "sequencer
profit" calculation would be external business modeling.

### 7.3 Channel economics (Stage 8)

- **[DESIGN]** Opening and closing a channel are L1 transactions and pay ordinary L1 fees.
  Off-chain updates are free by design, which is what makes ACP micropayments viable.
- ADR-0005 fixes a challenge period of `T = 2 epochs` and a per-account limit of 32 open
  channels. The minimum deposit is left to a future UFIP **[OPEN]**.
- A channel may hold a payment balance, optional app-state, and a paymaster relationship
  that sponsors an agent's gas. Opening capital is locked for the channel lifetime.
- Disputes settle once using the highest valid `seq` after the challenge period. There is no
  multi-hop HTLC routing in v1; direct channels are the intended model.

**Operating arithmetic (not a protocol rule):** if a channel incurs L1 cost
`C_L1 = open_fee + close_fee + expected_dispute_cost` and carries `N` off-chain updates,
the amortized L1 cost per update is `C_L1 / N`, plus the opportunity cost of the locked
deposit and the cost of watching for stale-state disputes. None of these inputs has a
protocol value today. Because `T = 2 epochs` depends on the undefined epoch length, even
the dispute duration cannot yet be expressed in time.

### 7.4 Agent micropayment implications

The economic case in ARCHITECT §7.5 and ADR-0005 is that thousands of ACP settlements per
second cannot each pay an L1 fee, so channels provide zero-fee off-chain updates and L1 is
used only for opening, closing, and disputes. That conclusion depends on L1 fees being
predictable and low enough relative to typical task value, on deposits being small enough
for agents to fund, and on dispute windows being observable. All three are currently
**[OPEN]**; no agent micropayment economics can be simulated from this repository.

---

## 8. Governance of economic parameters

**[DESIGN]** ARCHITECT §8 and ADR-0020 define UFIP governance:

1. Idea → Draft → Review → on-chain signaling → activation threshold → activation epoch →
   Finalized.
2. Signaling is passive BLS attestation of a UFIP hash in DAG blocks (no separate
   governance transaction fee/spam market).
3. Weight is stake in the active committee. The threshold is ≥75% of stake for **two
   consecutive epochs**.
4. `consensus_version` in beacon blocks tells all nodes which rules apply at the activation
   epoch. Activation occurs only at an epoch boundary (invariant 22).

**[DESIGN]** Changes requiring a UFIP include at least: shard count K, Phase B Cerberus
certificates, rollup bridge parameters, threshold encryption, curve/VM changes, committee
size, slashing table, state expiry, min stake, fee-market parameters, and the fee-burn
share. ADR-0020 rejects token voting by non-validators in v1 and rejects off-chain
signaling.

**Current state [CODE absence]:** there is no governance module, no `consensus_version`, no
UFIP type, and no BLS signaling in DAG blocks. The mechanism is wholly unimplemented.

**Economic governance risks [OPEN]:**

- A 75% supermajority can make legitimate changes hard to pass.
- Only validators signal in v1; delegators and token holders have no direct vote. This is a
  deliberate choice recorded in ADR-0020, but it concentrates parameter control in the
  active committee.
- The 5% maximum-stake cap, intended to limit collusion weight, is not implemented and its
  delegation semantics are undefined.
- There is no complete registry mapping each economic parameter to its initial value,
  change procedure, activation delay, and whether it is consensus-critical. Without one,
  parameters can be hardcoded or changed inconsistently.
- If the governance threshold itself is changed, ADR-0020 leaves it to a self-applying
  UFIP; the process for that is not implemented.

---

## 9. Operator and founder economics: what the repository supports

This section exists because the Strangecoin economics memo is written from a founder
perspective. For UltraFasterCoin, the honest answer is narrower.

### 9.1 What does not exist

- **[CODE]** No founder allocation, no dev fund, no treasury, no ecosystem fund, no block
  reward, and no mining reward exist in the repository.
- The only allocations in `config/genesis.json` are two testnet placeholder addresses
  (`tufc1alice`, `tufc1bob`). They are not a disclosed founder share, a mainnet
  distribution, or a promise of future ownership.
- **[CODE]** No token, sale, public offering, or running chain exists (README).
- **[DESIGN]** No protocol rule assigns fee revenue, issuance, or governance rights to a
  project author. Validator rewards are the only planned protocol income channel, and they
  belong to whoever operates a validator and is selected by the protocol, not to a founder by
  special right.
- **[OPEN]** No document defines a treasury or grant program. If one is desired, it requires
  an explicit UFIP and, if it touches genesis allocation, a new genesis/hash and public
  disclosure. It must not be inferred from the current fixture.

### 9.2 Possible future roles (conditional, not current income)

| Role | How one could earn | What it depends on | Status / costs |
|---|---|---|---|
| Validator operator | Validator share of tail emission plus fees, minus slashing | Stage 6 staking, committee rotation, definitions of reward and fee split, sufficient stake, reliable infrastructure | Not implemented; requires ≥1,000 UFC and is subject to a 5% stake cap; capital at risk |
| Delegator | Delegated reward net of validator commission | Stage 6 delegation, commission rules, slashing rules, unbonding | Not implemented; principal at risk and locked |
| Infrastructure provider | RPC, indexer, explorer, faucet, agent console, devnet hosting, support | Users and paying customers; business contracts outside the protocol | No billing/subscription code exists; this is ordinary service revenue, not a protocol payout |
| Agent application/service owner | Selling agent tasks, data, execution, or integrations paid via ACP/channels/rollup | Stage 5–8 features, demand, and legal/commercial agreements | Not implemented; no demand or revenue guarantee |
| Rollup sequencer/prover operator | Possible user fees or prover rewards | Stage 8 fee model, bond/slash rules, proof costs | Not implemented; parameters undefined; single-sequencer v1 has operational risk |
| Grant or external funding recipient | External grants or investment | External parties and agreements, not the protocol | Not encoded anywhere; do not treat as an entitlement |
| Protocol contributor | Improving code or documentation | Reputation, grants, or employment; no automatic token reward exists | No protocol disbursement mechanism exists |

### 9.3 Disclosure and reputational boundaries

These are principles for any future real-network launch, not legal advice:

- Do not describe the testnet genesis allocations as a live supply, premine, or sale.
- Any future genesis change — including a founder, team, or foundation allocation — should
  be explicit, public, and documented with a new genesis hash and addressing and custody
  arrangements. The current test fixture must not be used to imply one.
- Keep "protocol design" and "business plan" separate. Only Stage 6+ code and activated
  governance can create protocol income; services are external businesses.
- Anyone making public claims about yield, fee revenue, token value, or security budget
  should wait until the required formulas and parameters exist and are activated. This
  document deliberately contains no price, valuation, or return forecasts.

---

## 10. Illustrative arithmetic (assumptions are not protocol rules)

Every item in this section is illustrative and is derived from the testnet fixture plus
explicit assumptions. None is an approved parameter.

### 10.1 Genesis arithmetic from the fixture

- `600,000,000 / 1,000,000,000 = 0.60` → `tufc1alice` has 60% of the pre-mint cap.
- `400,000,000 / 1,000,000,000 = 0.40` → `tufc1bob` has 40%.
- Both allocations sum to the full cap; unallocated pre-mint headroom is zero.
- The fixture has two addresses and no vesting, lockup, or custody rule in the protocol.

### 10.2 Tail emission under alternative assumptions

Let `B` be the chosen base, `r = 60 / 10,000 = 0.006` per year, and `E` be the number of
emission periods per year. If equally split and rounding is ignored, the amount per period
is `B × r / E`. Both `B` and `E` are **[OPEN]**.

| Assumption | What the fixture yields | Comment |
|---|---|---|
| `B = pre_mint_cap = 1,000,000,000`, one annual period (`E = 1`), no burns | 6,000,000 base units per year | Stable nominal annual security budget; not linked to current supply |
| `B = current supply` at the first period, `E = 1`, no burns | 6,000,000 in the first year | Next year's amount depends on supply after issuance and burns; not a fixed nominal budget |
| `B = current supply`, no burns, all tail retained | Year `n+1` reward = `1,000,000,000 × 0.006 × 1.006^n` if compounded yearly | Shows sensitivity to supply; no such compounding rule is specified |
| Monero-style fixed absolute reward | Not computable from 60 bps | Requires an absolute amount and a block/epoch schedule that do not exist |
| Any base with `E` epochs/year | Cannot compute | `E`, epoch length, rounding, and activation are absent |

If fees are burned and tail emission uses current supply, the feedback is:

```
S_{t+1} = S_t + tail(S_t) − burned_fees_t
tail(S_t) = S_t × r / E          (one possible policy, not adopted)
```

No implementation or specification of this feedback exists.

### 10.3 Fee split and channel amortization

- **Fee split:** if `total_fees = F` and the burn fraction is `β`, then a literal reading of
  the invariant gives `fee_burned = βF` and `fee_to_validator = (1−β)F`. The value of `β`
  and the definition of `F` are **[OPEN]**. For example only, `F = 1,000` and `β = 0.5`
  would mean 500 burned and 500 available to validators, before any validator-split rule.
- **Channel cost per update (illustrative):**
  `(open_fee + close_fee + expected_dispute_cost) / N_updates`, plus locked-deposit and
  monitoring costs. Off-chain updates are intended to carry zero protocol fee. The L1 fees
  and minimum deposit do not exist yet, so no numeric cost can be computed.
- **Block gas capacity (illustrative):** if a future block gas limit is `L` and a
  transaction uses `g` gas, capacity is `floor(L / g)` transactions per block ignoring
  overhead. `L` is currently a placeholder (`0`) and `g` depends on provisional weights.

---

## 11. Proposed implementation checks (not current rules)

The following are recommendations derived from the architecture and ADRs. They are
**proposed acceptance criteria** for future code, not accepted protocol rules, and they
should be turned into ADR/UFIP text where they add a new constraint.

| # | Proposed check | Why it follows from the sources |
|---:|---|---|
| 1 | Genesis builder and `RegtestExecutor::from_genesis` reject `sum(allocations) > pre_mint_cap`, overflow, and duplicate addresses unless duplicates are explicitly specified as summed; amounts and chain id are validated | Deterministic supply and canonical genesis; current builder and executor lack the cap/duplicate checks |
| 2 | A single accounting identity tracks every mint, burn, fee split, reward, and slash, with checked arithmetic and no unbacked mint | The design has pre-mint, tail, fee burn, and slashing; none may silently create or lose units |
| 3 | `fee_burned + fee_to_validator = total_fees` is exhaustively tested at the integer-unit level; burned funds are removed and never credited | ADR-0019 invariant and no-fake-data principle |
| 4 | Reward distribution sums exactly to the epoch emission plus fee pool; rounding remainder has a defined owner; no reward can be claimed twice | Needed for deterministic consensus and a bounded security budget |
| 5 | Tail emission activates only on a specified condition and boundary, never retroactively; an epoch with inactive formula mints zero | Tail activation is stage/formula-gated in ROADMAP/UFC-107, not automatic code |
| 6 | Every execution reports `gas_used ≤ gas_limit` and `gas_used ≤ block gas limit`; gas weight version is part of consensus rules | Invariant 12, ADR-0014 Amendment 1; `BLOCK_GAS_LIMIT = 30_000_000` enforced via `check_block_gas`; fee charging is Stage 6 |
| 7 | Staking locks, withdrawals, and unbonding are explicit state transitions; only the stake owner can withdraw; no withdrawal before the defined delay; balances never underflow | ADR-0018 unbonding/long-range rationale; current prototype has no ownership check and no unbonding |
| 8 | Slashing occurs only for enumerated evidence types and cannot exceed the offender's stake; destination and whistleblower payout are specified | ADR-0018 and threat model; percentages are still open |
| 9 | The 5% maximum stake cap is enforced with a defined inclusion/exclusion rule for delegations and is tested at epoch rotation | Invariant 21; UFC-105 |
| 10 | UFIP signaling counts stake for exactly two consecutive epochs and applies `consensus_version` only at the activation epoch boundary | ADR-0020, invariant 22; cannot be implemented before epochs exist |
| 11 | Blob data fees are computed in a market independent from compute gas and cannot be paid by minting or by consuming staking principal | ADR-0019 multidimensional v1 and separation of resources |
| 12 | Any economic constant absent from ADR/genesis remains a typed `NotImplemented`/`TODO`, not an invented number | Honesty invariant 29; current code already follows this pattern for gas/limits |

---

## 12. Open questions and decisions required

The table is the working gap list for implementers. "Decision forum" is the document that
must resolve it before code should be considered consensus-ready.

| ID | Question | Blocks | Forum / likely artifact |
|---|---|---|---|
| Q1 | What is the base unit, and how many base units equal 1 UFC? Are decimals fixed? The code currently applies `MIN_STAKE_BASE_UNITS = 1000` to the raw deposit amount: is that the intended "1,000 UFC"? | Staking minimum, fees, UI, genesis encoding | UFIP/ADR amendment; if encoding changes, new genesis |
| Q2 | Does `pre_mint_cap` bound only the initial allocation, or total supply before tail? Should duplicate genesis addresses be merged (as `from_genesis` does now) or rejected, and who enforces the cap? | Genesis validation, supply invariant | ADR-0012/0019 amendment + genesis tests |
| Q3 | What is the exact tail formula: base (cap vs current supply), period/epochs per year, rounding, activation trigger, and whether it is fixed or percentage-based? | Security budget, Stage 1 `block_reward_at_epoch`, Stage 6 UFC-107 | ADR-0019 amendment or new ADR; genesis may need new parameters |
| Q4 | What is the Phase 0 block gas limit and `min_relay_fee` (value and unit)? | Stage 1 UFC-035; spam resistance | ADR-0014/0019 amendment |
| Q5 | What is the EIP-1559-like curve, target utilization, bounds, burn fraction, validator fee distribution, and fee outcome for failed transactions? What is the beacon fixed fee? | Stage 6 UFC-106; agent cost estimation | ADR-0019 amendment / UFIP |
| Q6 | How long is an epoch in DAG rounds/time, and how many epochs are in a year? | Tail payout period, rotation, downtime, governance, channels | Stage 3 consensus design + ADR-0012/0018/0020 |
| Q7 | How are rewards allocated between validators and delegators, what commission rules and bounds apply, and how is the stake cap applied with delegations? | Staking launch, centralization guarantees | ADR-0018 amendment / UFIP |
| Q8 | What are the slashing amounts, whistleblower share, slashing conditions, and unbonding delay? What happens to slashed funds? | Validator economics, attack cost | ADR-0018 amendment / UFIP |
| Q9 | What are blob size units, data-fee curve/floor, sequencer bond and slash, prover compensation, and who pays DA/proof costs? | Stage 8 UFC-131/132/134/137 | ADR-0004/0019 amendments / UFIP |
| Q10 | What is the channel minimum deposit, are open/close fees ordinary L1 fees, and who funds dispute watching? | Stage 8 UFC-145; anti-spam and micropayment viability | ADR-0005 amendment / UFIP |
| Q11 | Which parameters are consensus-critical, which are genesis-fixed, and which require UFIP? How are the 75% threshold and two-epoch rule changed? | Governance safety and implementability | ADR-0012/0020 amendment + parameter registry |
| Q12 | Is any founder/team/treasury allocation or dev fund intended? If yes, what amount, custody, vesting, disclosure, and genesis procedure? | Public credibility; genesis changes | Explicit UFIP and public genesis procedure; none exists now |
| Q13 | What happens to fees on failed execution, and how are compute gas and data gas charged for a transaction that hits the block limit? | User cost predictability and DoS accounting | ADR-0014/0019 amendment |
| Q14 | How are cross-shard fees, stalled-receipt refunds, and beacon fixed fees handled after sharding? | Stage 7; fee responsibility | ADR-0021/0019, Stage 7 design |
| Q15 | How are stake ownership and withdrawal authorization represented? The Stage 1 prototype stores only an aggregate per-validator lock and credits any signer on withdrawal. What per-staker records, validator self-bond vs delegation, and withdrawal checks are required? | Any non-test deployment; Stage 6 staking (UFC-103) | ADR-0018 amendment; security review before Stage 6 |

---

## 13. Risks and mitigations

| Risk | Why it matters | Current mitigation / needed action |
|---|---|---|
| Treating ADR acceptance as implementation | "Accepted (design)" staking/fee documents could be mistaken for live features | This document's status tags; BACKLOG `TODO` tracking |
| Ad-hoc numbers in code | Missing parameters may lead an implementer to invent a block limit, fee, or tail base | Keep missing values as typed `TODO`/`NotImplemented`; resolve Q1–Q15 first |
| Indeterminate tail policy | Undefined base/period means no credible long-term security budget; a percentage may shrink after burns, while a fixed cap-based amount ignores live supply | Choose and document a tail formula before Stage 6; test boundary and rounding |
| Genesis fully consumes the cap | Literal "until cap reached" activation is already satisfied at height 0, so the intended issuance schedule is unclear | Decide whether tail starts at genesis, after a phased schedule, or after another condition |
| Unchecked genesis allocation semantics | Hash pinning proves file integrity but not that supply is valid; duplicate or excess allocations could slip into runtime | Add builder validation and tests; define duplicate semantics |
| Fee burn versus validator security | Burning fees lowers validator income if tail is not a defined stable floor | Define burn share and whether tail is cap-based or supply-based; monitor security budget |
| Fee volatility for agents | ADR-0019 explicitly wants predictable fees for task costing, but no curve or fee cap exists | Specify base-fee dynamics, bounds, estimation API, and shard routing assumptions |
| Spam before fee market exists | Phase 0 has no `min_relay_fee`; later phases have no values | Implement UFC-035 and enforce per-sender limits/rate limits from the threat model |
| Centralization of stake and ordering | 5% cap, VRF, and rotation are unenforced; testnet genesis has only two placeholder holders | Implement stake cap/delegation rules; monitor concentration; note testnet is not an ownership distribution |
| Unauthorized stake withdrawal in the prototype | `StakeWithdraw` credits any signer up to the validator's aggregate locked amount; an attacker can steal locked funds | Do not use the prototype with real value; add per-staker ownership, authenticated withdrawal, and tests before any non-test deployment (Q15) |
| Slashing false positives | Downtime slashing can punish unreliable infrastructure; non-provable conditions create censorship vectors | Use only provable evidence, define N-epoch threshold, warnings, and bounded penalties |
| Long-range and unbonding attacks | Fast withdrawal after stake-based influence could enable replay on another history | Implement unbonding and weak-subjectivity checkpoints; define delay |
| Sequencer/prover centralization | v1 has one sequencer; prover availability is a liveness dependency | Ordering commitment, forced inclusion, multiple provers; define bond/slash and fees |
| Channel lockup and disputes | Off-chain updates are free, but deposits are locked and stale states need watching over two epochs | Define min deposit, channel limit (already 32), dispute bonding, and monitoring UX |
| Governance capture or deadlock | 75% threshold can block changes; validators alone vote and 5% cap is unenforced | Implement stake weighting and cap; design transparency and upgrade delay; review self-amendment process |
| Misleading public claims | A pre-launch project can be mistaken for a live token or yield opportunity, especially with testnet allocations | Publish only labelled status documents; no prices/yields; no implied founder allocation |

---

## 14. Metrics and observability

### 14.1 Current state

| Metric | Current value |
|---|---|
| Live supply, circulating supply, burned supply, tail issued | Not applicable: no running chain or supply ledger |
| Fee revenue, base fee, burn, validator fee share | Not applicable: fee market not implemented |
| In-process execution | Single-validator regtest covers transfer, create, call, receipts, in-memory blobs, and stake prototype; no network or persistence |
| Staking (prototype) | Minimum 1,000 base units per deposit; aggregate lock per validator; no ownership map, withdrawal authorization, delegation, rewards, cap, or unbonding |
| Validator count, committee, stake ratio, max stake share | Not applicable: no validator/committee implementation (prototype lock is not a validator set) |
| Delegation, commission, unbonding, slashing events | Not applicable: staking/slashing not implemented |
| Channel count, value locked, updates, disputes | Not applicable: channels crate absent |
| Rollup batches, blobs, DA cost, proof cost, forced inclusions | Only in-memory blob payloads in regtest; no DA, proof, or rollup crate |
| Genesis cap compliance | No builder or executor check; fixture allocates exactly the cap |
| Gas weights | Version 1, provisional, pinned by golden tests |
| Gas charging | Calls compute `gas_used`; no fee is deducted. Simple transfer/create/blob/stake receipts report zero |
| Pinned genesis hash | Present and verified by node startup; only the testnet fixture exists |
| BACKLOG snapshot | 53/177 `DONE`; Stage 1 13/17; Stage 6 3/12 (all three are ADRs) |

### 14.2 Metrics to define before mainnet and Stage 6/8 activation

- Monetary: total supply, pre-mint outstanding, tail issued per epoch/year, fees burned,
  effective annual issuance rate, and reconciliation between supply and account balances.
- Fees: per-shard base fee, target utilization, total fees, `fee_burned`, `fee_to_validator`,
  `min_relay_fee`, data fee and blob utilization, failed-transaction fees.
- Staking: staked amount and ratio, validator count, delegation concentration, effective
  commission, reward per unit of stake, uptime, downtime occurrences, slashing events,
  unbonding queue, and stake-cap violations.
- Agents/channels: cost to open/close, average off-chain updates per channel, deposits
  locked, dispute count and duration, settlement latency, and total ACP volume settled.
- Rollup: DA cost per batch, proof cost, prover liveness, sequencer censoring/forced
  inclusion events, and bond/slash events.
- Governance: UFIP signaling participation by stake, time from signaling to activation,
  activation-epoch compliance, and parameter changes.

No metric should be published as live until the corresponding code exists. In the meantime,
status documents and tests are the only truthful reporting mechanism.

---

## 15. Source map

### Normative and planning documents

- [`ARCHITECT.md`](ARCHITECT.md): §3.5 committee; §3.15 economics; §5 invariants 12, 16,
  21, 26; §7.1–§7.5 economic model; §8 governance; §11 anti-goals; §12 open questions.
- [`ROADMAP.md`](ROADMAP.md): Stage 1 (tx types, receipts, economics/governance contours,
  `ufc-core/economics.rs`); Stage 3 (VRF, finality); Stage 6 (staking, slashing, fee market,
  tail emission, UFIP signaling, MEV); Stage 7 (sharding); Stage 8 (rollup, blob data fees,
  channels, paymaster).
- [`BACKLOG.md`](BACKLOG.md): UFC-012, UFC-033–UFC-036, UFC-100–UFC-111, UFC-131–UFC-147.
- [`prompt-stage1.md`](prompt-stage1.md): P1-09 (expected shape of `economics.rs` and
  `governance.rs`, including the requirement to source parameters from genesis and to use
  `TODO(ADR-0019)` where a value is absent).

### ADRs

- [`ADR-0003`](../docs/ADR/0003-sharding-nightshade-phase-a-cerberus-phase-b.md): sharding,
  N = 40, K = 4.
- [`ADR-0004`](../docs/ADR/0004-zk-rollup-zkvm-da-blobs.md): rollup, zkVM, blob DA,
  sequencer commitment, forced inclusion.
- [`ADR-0005`](../docs/ADR/0005-payment-state-channels-acp.md): channels, T = 2 epochs,
  limit 32, minimum deposit UFIP, paymaster channel.
- [`ADR-0012`](../docs/ADR/0012-governance-ufip-activation-epoch.md) and
  [`ADR-0020`](../docs/ADR/0020-ufip-onchain-signaling.md): UFIP signaling, 75%/2 epochs,
  activation epoch.
- [`ADR-0014`](../docs/ADR/0014-gas-metering.md): gas metering, provisional weights.
- [`ADR-0018`](../docs/ADR/0018-staking-slashing.md): staking registry, minimum 1,000 UFC,
  5% cap, slashing conditions, delegation, unbonding.
- [`ADR-0019`](../docs/ADR/0019-fee-market-eip1559-multidim.md): fee phases, invariant,
  burn parameter, multidimensional fees, blob floor.

### Code currently relevant to economics

- `config/genesis.json` — testnet fixture: chain ID, allocations, cap, tail bps.
- `crates/ufc-node/src/genesis.rs` — `build_genesis`, `hash_of`, `verify_genesis`,
  `verify_startup_genesis`.
- `crates/ufc-node/tests/genesis.rs` — fixture hash and parameter tests.
- `crates/ufc-core/src/lib.rs` — `EXPECTED_GENESIS_HASH`.
- `crates/ufc-core/src/serialize.rs` — `Transaction`, `TX_TYPE_*`, `Genesis`,
  `Allocation`, `AccountWire`, `Receipt`, limits, `signed_bytes`.
- `crates/ufc-core/src/tx_types.rs` — `TxPayload` (transfer/create/call/blob/stake),
  canonical payload codec, `account_key`, `STAKE_SLOT_KEY`, `MIN_STAKE_BASE_UNITS = 1000`.
- `crates/ufc-core/src/consensus_rules.rs` — `ChainId`, replay/nonce, `check_tx_shape`
  (shape, signature/key length, zero amounts, code/blob limits, deposit minimum).
- `crates/ufc-core/src/state.rs` — `Account`, `StateOp`, `Block`, `State` SMT apply/unapply.
- `crates/ufc-node/src/executor.rs` — sequential single-validator `RegtestExecutor`:
  genesis crediting, transaction application, receipt map, blob memory, stake lock slots.
- `crates/ufc-core/tests/tx_types.rs`, `tests/golden/tx_types.json`,
  `tests/golden/receipts.json` — payload/receipt codec tests.
- `crates/ufc-node/tests/tx_execution.rs` — regtest transaction, replay, insufficient
  balance, code/blob, and stake tests.
- `crates/ufc-core/src/vm_traits.rs` — `ExecutionParams` gas fields
  (`block_gas_limit`); `crates/ufc-core/src/economics.rs` —
  `BLOCK_GAS_LIMIT = 30_000_000`, `check_block_gas`.
- `crates/ufc-vm-wasm/src/gas.rs` and `gas_weights.rs` — fuel conversion, host weights,
  `GAS_WEIGHTS_VERSION = 1`.
- `crates/ufc-vm-wasm/src/limits.rs`, `host.rs`, `executor.rs` — limits, host charging,
  out-of-gas revert.
- `crates/ufc-vm-wasm/tests/gas_metering.rs`, `tests/golden/gas.json` — gas determinism
  tests and pinned weights.

### Comparative reference only

- `C:/projects/strangecoin/analytics/ECONOMICS.md` — a founder-economics memo for a separate
  PoW project. Its structure and code-reality-first approach informed this document, but none
  of its token, emission, mining, SCIP, or founder-return figures are UFC facts.
