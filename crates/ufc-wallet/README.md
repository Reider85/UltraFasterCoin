# ufc-wallet

Криптография ключей UltraFasterCoin: secp256k1 ECDSA для EOA, BLS12-381 для
консенсуса, HD BIP-39/44 (`m/44'/1234'/...`), keystore AES-256-GCM + PBKDF2
≥210k и адреса bech32 (`ufc1/tufc1/rufc1`). Разделение `OperatorKeystore` и
`AgentKeystore` — на уровне типов (инвариант #24). См. `analytics/ARCHITECT.md`
§3.10 и ADR-0006.
