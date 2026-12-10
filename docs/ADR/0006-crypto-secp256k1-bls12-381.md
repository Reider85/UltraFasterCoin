# ADR-0006: Криптография — secp256k1 (EOA) + BLS12-381 (консенсус) + blake3/keccak

- **Статус:** Accepted (design) — Stage 0, до кода
- **Дата:** 2026-12-10
- **Реализация:** Stage 0 (`crates/ufc-wallet/`, `ufc-core/serialize.rs`)
- **Связи:** ARCHITECT.md §3.10, §1.1; наследование Strangecoin ADR-0001/0003;
  ROADMAP Этап 0; инварианты 2, 11; ADR-0010 (HD-пути агентов)

## Контекст

UFC нужен набор примитивов, который одновременно даёт: (а) совместимость
EOA-подписей с существующей экосистемой кошельков (MetaMask/WalletConnect/
Ledger) — стратегическое требование agent-native и обычных пользователей;
(б) агрегируемые подписи для консенсусных сертификатов кворума `2f+1` при
N=40+ валидаторах; (в) ZK-friendly хэширование для SMT/witness (ADR-0008)
и zkVM (ADR-0004). Наследование Strangecoin уже проверило связку secp256k1 +
blake3 в продакшн-качестве кода.

## Решение

- **secp256k1 (ECDSA)** — подписи всех EOA-транзакций; подписываются
  канонические байты из `serialize` (инвариант 11), `sender == pubkey`,
  `chain_id` в каждой tx, nonce строго монотонный (инвариант 2).
- **BLS12-381** — консенсусные подписи: аттестации DagBlock, агрегация в
  `Certificate` (2f+1), beacon-чекпоинты, BLS-аттестация UFIP-hash
  (ADR-0020). Ключи валидаторов — отдельные от EOA (registration tx).
- **blake3** — хэш канонических байтов: `txid`, `batch_id`, `dag_block_id`,
  `cert_id`, code_hash, witness v2 (ZK-friendly набор, ADR-0008).
- **keccak256** — только для совместимости (precompile ecrecover, eth_*-
  совместимость адресов), не в consensus-хэшировании.
- **Только audited crates:** `secp256k1`, `blst`, `snow`; hand-written crypto
  запрещена (anti-goal ARCHITECT §11).
- **HD BIP-39/44**, `coin_type 1234'` (SLIP-44 registration — ops action);
  пути агентов `m/44'/1234'/<agent_id>'`, session keys `.../1/<id>`
  (детали — ADR-0010).
- **Keystore:** AES-256-GCM + PBKDF2 ≥210k итераций; bech32 HRP
  `ufc1/tufc1/rufc1`.

## Альтернативы

**ed25519 для EOA — отклонено.** Ломает совместимость с MetaMask/Ledger и
eth_*-инструментами; миграция клиентской экосистемы — неприемлемая цена для
agent-native позиционирования (агент-рантаймы и операторы уже держат
secp256k1-инфраструктуру).

**BLS для всего (включая EOA) — отклонено.** BLS-подписи без nonce-механики
медленнее верифицируются на tx-потоке и лишают совместимости с существующими
кошельками; смешение консенсусных и кошельковых ключей — ненужный
корреляционный риск.

**Poseidon/SHA-256 как основной хэш — отклонено.** Poseidon не audited-стандарт
в Rust-экосистеме той же зрелости, что blake3; SHA-256 медленнее и хуже
параллелится. blake3 уже ZK-friendly-совместим в SP1-классе provers; запасной
вариант (Poseidon-дерево для rollup-трекинга) — ADR-0008 amendment, только
если blake3-гаджеты окажутся дороги.

## Последствия

Позитивные:
- мгновенная совместимость с MetaMask/WalletConnect/Ledger (eth_* smoke test
  Stage 5);
- BLS-агрегация делает сертификаты `2f+1` компактными при любом N;
- один хэш-стек (blake3) для consensus/state/zk — дешёвая zk-верификация.

Негативные / риски:
- ECDSA требует надёжной nonce-гигиены подписи (mitigation: audited crate,
  deterministic RFC 6979);
- два key-стека (secp256k1 + BLS) в узле — больше surface (mitigation:
  чёткая граница `ufc-wallet` vs консенсусные ключи, инвариант 24);
- blake3-гаджеты в zkVM — резервный план Poseidon (ADR-0008 amendment).

Нейтральные: смена curve/VM — consensus-изменение через UFIP (ARCHITECT §8).
