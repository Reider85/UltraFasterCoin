# analytics/prompt-stage0.md — Промпты для исполнения Stage 0 «Фундамент» (включая UI-фундамент)

**Версия:** 1.1 (1.0 — исходный состав; 1.1 — P0-10 добавлен в карту зависимостей §3)
**Дата:** 2026-12-13
**Связь:** `analytics/ARCHITECT.md` (v1.0), `analytics/ROADMAP.md` (v1.0, Этап 0),
`analytics/BACKLOG.md` (v1.0, UFC-001..020; UI-фундамент — из UFC-095..098).
**Назначение:** готовые промпты для AI-агента (Claude Code / Codex / Cursor),
исполняющего Stage 0 проекта UltraFasterCoin. Каждый промпт самодостаточен,
ссылается на ID бэклога, инварианты ARCHITECT и содержит критерии приёмки.

---

## 1. Как пользоваться

1. Исполнять промпты в порядке раздела 3 (карта зависимостей). Один промпт =
   один PR = один коммит, двигающий статусы в `analytics/BACKLOG.md`
   (правило commit-linked, BACKLOG §Правила ведения).
2. Промпт **P0-00 (Контекст)** вставляется в начало каждой новой сессии
   агента — до любого рабочего промпта.
3. После каждого промпта — прогон чек-листа приёмки самого промпта; после
   последнего — промпт **P0-99 (Финальная валидация DoD Stage 0)**.
4. Если агент не может завершить пункт приёмки — задача остаётся
   `IN PROGRESS`, пункт фиксируется комментарием в BACKLOG. Фиктивное
   «выполнение» запрещено (инвариант #29, Honesty).

## 2. Решение о UI в Stage 0 (расхождение с ROADMAP)

ROADMAP относит UI к Stage 5 (UFC-095..098). По решению мейнтейнера
**UI-фундамент вынесен в Stage 0**: design system (tokens.toml →
tokens.rs + tokens.css), i18n en/ru/zh, WCAG AA CI-gate, скелеты egui
launcher и web-SPA (P0-11..P0-14). Причины:

- design system — долгоживущий артефакт; чем раньше зафиксирован единый
  источник токенов, тем меньше переделок в Stage 5;
- WCAG AA CI-gate (инвариант #28) должен существовать до первого экрана,
  а не после;
- UI-скелеты — потребители `ufc-api`, они уточняют требования к RPC раньше,
  чем API будет реализован (API-first эффект).

**Правило статусов:** исполнение P0-11..P0-14 НЕ закрывает UFC-095..098 (их
DoD шире и зависит от Stage 3–5). В коммит включается примечание в BACKLOG
в таблице Stage 5: «фундамент заложен в Stage 0 (см.
`analytics/prompt-stage0.md`, P0-11..P0-14)»; статусы UFC-095..098 остаются
`TODO`. Новые задачи UI-фундамента фиксируются ID UFC-174..177 (дополнение
к диапазону сквозных треков) со ссылкой на родительские UFC.

## 3. Карта зависимостей промптов

```
P0-00 (контекст, не является задачей)
  │
  ├─▶ P0-01 Workspace skeleton (UFC-004)
  │      │
  │      ├─▶ P0-02 CI + tracing/errors/EventBus (UFC-005, UFC-014)
  │      │      │
  │      │      └─▶ P0-08 Reproducible builds (UFC-017)
  │      │
  │      ├─▶ P0-03 serialize + golden vectors (UFC-006, UFC-007)
  │      │      │
  │      │      ├─▶ P0-04 Wallet (UFC-008..010)
  │      │      │
  │      │      ├─▶ P0-05 Replay protection + Genesis (UFC-011, UFC-012)
  │      │      │
  │      │      └─▶ P0-06 Лимиты + framing + fuzz (UFC-013, UFC-018)
  │      │
  │      └─▶ P0-11 UI: tokens.toml + codegen (UFC-174)
  │             │
  │             ├─▶ P0-12 UI: i18n + WCAG AA gate (UFC-175)
  │             │
  │             ├─▶ P0-13 UI: egui launcher skeleton (UFC-176)
  │             │
  │             └─▶ P0-14 UI: web-SPA explorer skeleton (UFC-177)
  │
  ├─▶ P0-07 Threat model + TLA+ skeleton (UFC-015, UFC-016)  [параллельно всем]
  │
  ├─▶ P0-09 README (UFC-020)                                  [параллельно всем]
  │
  ├─▶ P0-10 Интеграция + changelog 0.1.0 (сводный)            [после P0-01..P0-09]
  │
  └─▶ P0-99 Финальная валидация DoD (после всех, включая P0-10)
```

Уже закрыто ранее и НЕ входит в эти промпты: UFC-001..003 (ADR-0006/0009/
0012 — файлы в `docs/ADR/`), UFC-019 (BACKLOG.md).

---

## 4. P0-00 — Контекст агента (вставлять в начало каждой сессии)

```text
Ты — AI-агент, работающий в репозитории UltraFasterCoin (github.com/
Reider85/UltraFasterCoin). Проект: greenfield Layer-1 blockchain для
AI-агентов с instant finality. Стек: Rust workspace; целевая архитектура —
DAG-mempool (Narwhal) + BFT-ordering (Bullshark) + шардирование
(Nightshade→Cerberus) + zk-rollup + payment/state channels; agent-native
(MCP/ACP), Apache-2.0.

Обязательные источники перед любой задачей (прочитай целиком):
- analytics/ARCHITECT.md — целевая архитектура: §1 принципы, §3 подсистемы,
  §5 инварианты 1–30, §6 STRIDE-угрозы 1–28, §9 карта workspace и §9.1
  правила зависимостей крейтов, §11 anti-goals, §13 чек-лист PR.
- analytics/ROADMAP.md — Этап 0 (задачи + DoD) и «Definition of Done —
  общие критерии».
- analytics/BACKLOG.md — реестр задач: статусы меняются только коммитом,
  который двигает задачу (commit-linked), no orphan items.
- docs/ADR/ — принятые решения; ADR-0006 (крипто: secp256k1 + BLS12-381 +
  blake3/keccak), ADR-0009 (TCP + Noise XX), ADR-0012 (UFIP + activation
  epoch) уже зафиксированы — не пересоздавай их.

Жёсткие правила (нарушение = переделка PR):
1. Honesty (инвариант #29): нереализованное — typed-заглушка с явной
   ошибкой (например, `Err(Error::NotImplemented { feature, issue })`);
   фиктивные данные и mock-ответы «как настоящие» запрещены. В UI —
   explicit «unavailable», не заглушки-фейки.
2. Каноническая сериализация: consensus-структуры кодируются только
   детерминированным бинарным кодеком из ufc-core/serialize (инвариант #11);
   serde_json — только config/api/explorer.
3. Никакого `println!` — только `tracing` (structured logging).
4. Всё, что может быть атакой, валидируется на входе: лимиты размеров
   проверяются ДО аллокации (инвариант #8).
5. Ядро чистое: ufc-core — 0 I/O, кроме crypto-примитивов без внешних
   зависимостей.
6. Anti-goals ARCHITECT §11 соблюдены (в т.ч.: без hand-written crypto,
   без PoW, без on-chain agent registry).
7. Каждый PR: `cargo test` + `cargo clippy --all-targets -- -D warnings` +
   `cargo fmt --check` зелёные; BACKLOG.md обновлён в том же коммите
   (статус задачи + ссылка на PR).
8. Секреты — только в keystore; config-файлы не содержат секретов
   (инвариант #15).
9. Порядок зависимостей крейтов — строго по ARCHITECT §9.1: core внизу,
   api/mcp/ui сверху; api/ui потребляют только публичные интерфейсы node.
10. Не выдумывай параметры, отсутствующие в ADR/ARCHITECT: если значение
    не задано (лимиты, TTL) — предложи вариант в PR с пометкой
    `TODO(ADR-xxxx)`, зафиксируй в коде как константу и укажи это в
    описании PR для ревью.

Отчитывайся: список созданных/изменённых файлов, результаты тестов,
обновлённые ID BACKLOG.
```

---

## 5. Рабочие промпты Stage 0

### P0-01 — Workspace skeleton (UFC-004)

```text
Задача: создать Cargo workspace UltraFasterCoin по ARCHITECT §9/§9.1 для
Stage 0 (полный состав крейтов Stage 2+ не создавать — только те, что
нужны сейчас; остальные появятся на своих стадиях).

Требования:
1. Корневой Cargo.toml: workspace с members, edition 2021 (или новее
   стабильная), resolver 2, общий [workspace.package] (version, license
   Apache-2.0), [workspace.dependencies] с версиями, pinned rust-toolchain
   (rust-toolchain.toml), Cargo.lock закоммичен.
2. Крейты (каждый — lib, скелет): ufc-core (0 I/O), ufc-net, ufc-storage,
   ufc-wallet, ufc-node (bin-заготовка), ufc-api. В каждом — src/lib.rs с
   кратким doc-комментарием о роли крейта (из ARCHITECT §3) и src/error.rs
   с типизированной ошибкой крейта (thiserror). ufc-node зависит от всех;
   ufc-api зависит от ufc-node; ufc-net/ufc-storage/ufc-wallet зависят
   только от ufc-core. Проверь: `cargo tree` не содержит циклов и не
   нарушает §9.1.
3. rustfmt.toml (форматирование по умолчанию, зафиксирован), clippy: в CI
   будет `-D warnings` (сам промпт P0-02). Добавь deny.toml для cargo-deny
   (лицензии, дубликаты) — если не критично, пометь TODO.
4. README крейтов: 2–3 предложения роли + ссылка на ARCHITECT §3.
5. ufc-core: модуль-скелеты serialize.rs, consensus_rules.rs (пустые,
   pub mod + doc) — чтобы зафиксировать структуру без функциональности.

Критерии приёмки:
- [ ] `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D
      warnings`, `cargo fmt --check` зелёные локально.
- [ ] Правила зависимостей §9.1 соблюдены и проверены (`cargo tree`).
- [ ] BACKLOG: UFC-004 → DONE (ссылка на PR).
```

### P0-02 — CI, tracing, typed errors, EventBus (UFC-005, UFC-014)

```text
Задача: CI на 3 платформах + скелет наблюдаемости и событий.

Требования:
1. .github/workflows/ci.yml: matrix {ubuntu-latest, macos-latest,
   windows-latest}; шаги: checkout, rust-toolchain из rust-toolchain.toml,
   cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo
   test --all, cargo doc (no-deps, warnings denied). Кэш cargo
   (Swatinem/rust-cache).
2. ufc-core/src/event.rs: typed EventBus skeleton — Event enum (пока только
   placeholder-вариант с doc «наполняется на Stage 2+», честная типизация),
   publish/subscribe API без внешних async-runtime зависимостей (простая
   модель: подписчики-колбэки), unit-тест на pub/sub.
3. ufc-core/src/error.rs + пер-крейтные error.rs: единый стиль
   (thiserror), вариант NotImplemented { feature: &'static str } для
   честных заглушек. Никаких unwrap/expect вне тестов (clippy:
   unwrap_used — включи lints как warn, зафиксируй).
4. ufc-node: инициализация tracing-subscriber (EnvFilter через RUST_LOG,
   JSON-формат как опция), doc: единая точка инициализации логирования.

Критерии приёмки:
- [ ] CI зелёный на 3 платформах (пуш PR это показывает).
- [ ] `println!`/`eprintln!` отсутствуют в не-тестовом коде (добавь grep-
      проверку или clippy lint print_stdout как warn).
- [ ] BACKLOG: UFC-005, UFC-014 → DONE (ссылки на PR).
```

### P0-03 — Каноническая сериализация + golden-векторы (UFC-006, UFC-007)

```text
Задача: единственный источник канонических байтов UFC — ufc-core/serialize
(ARCHITECT §3.1). Всё консенсусное (сейчас Transaction и Genesis) кодируется
только здесь.

Требования:
1. `ufc-core/src/serialize.rs`: детерминированная бинарная кодировка:
   - фиксированные целые — little-endian фиксированной ширины; вариативные
     длины — только через явный length-prefix;
   - все структуры начинаются с u16 `format_version` (значение 1);
   - enum — u8 тег + payload; Option — тег 0/1; Vec/bytes — length-prefix;
   - никаких map с недетерминированным порядком: если map появляется —
     сортировка по ключу канонична и зафиксирована;
   - encode/decode — чистые функции, ошибки типизированы
     (SerializeError::UnexpectedEof, InvalidVersion, LimitExceeded...).
2. Структуры: Transaction (Stage 0: минимальный набор полей для
   transfer-заготовки: format_version, chain_id, tx_type (u8, зарезервировать
   диапазоны под Stage 1: create/call/blob/stake_*), sender_pubkey, nonce,
   payload, signature placeholder — семантика полей по ARCHITECT §3.1 и
   инварианту #2) и Genesis (allocations, chain_id, pre-mint cap, tail
   emission параметры, format_version).
3. `txid = blake3(canonical_bytes)`; `genesis_hash = blake3(canonical)`.
   Функции txid(), genesis_hash() в serialize.
4. Golden-векторы: fixtures-модуль с hex-векторами (структура → байты →
   txid), закоммиченные в tests/golden/*.json (serde в тестах — можно).
   Тест: декод→энкод и энкод→декод идентичны байт-в-байт.
5. proptest: roundtrip (any valid Transaction/Genesis), каноничность
   (re-encode декодированного == исходные байты), rejection: битые версии,
   truncated input, length > лимита — типизированные ошибки, не паника.

Критерии приёмки:
- [ ] Golden-векторы закоммичены и проходят; при изменении кодировки тест
      ломается (это и цель).
- [ ] proptest: 10k cases green, 0 panics.
- [ ] serde_json НЕ используется в consensus-путях (проверь импорты).
- [ ] BACKLOG: UFC-006, UFC-007 → DONE.
```

### P0-04 — Wallet: secp256k1, keystore, HD, bech32 (UFC-008, UFC-009, UFC-010)

```text
Задача: ufc-wallet по ARCHITECT §3.10 и ADR-0006. Только audited-крейты:
secp256k1, blst (BLS — только заготовка типов, функциональность не нужна
до Stage 2), HD-совместимый (bip39/bip32), bech32. Hand-written crypto
запрещена (anti-goal §11).

Требования:
1. Подпись EOA: secp256k1 ECDSA (recoverable), подписываются КАНОНИЧЕСКИЕ
   байты из ufc-core/serialize, не JSON (инварианты #2/#11). API:
   sign(tx_bytes) / verify(tx_bytes, sig, pubkey).
2. Keystore: файл AES-256-GCM; ключ вывода PBKDF2-HMAC-SHA256 >= 210_000
   итераций, случайные salt + nonce, версия формата в файле; загрузка по
   паролю. Инвариант #24: OperatorKeystore и AgentKeystore — РАЗНЫЕ типы
   (compile-time split: разные newtype-обёртки, конверсия между ними
   запрещена), MCP/ACP-код физически не сможет принять OperatorKeystore.
3. HD: BIP-39 мнемоника, BIP-44 пути `m/44'/1234'/<account>'/0/<idx>`
   (coin_type 1234' — placeholder по ADR-0006; SLIP-44 — ops action);
   пути агентов `m/44'/1234'/<agent_id>'`, sub-agents `.../0/<sub_id>`,
   session keys `.../1/<id>`; деривация детерминирована (golden-тест:
   мнемоника → ожидаемые ключи фиксированы в файле).
4. bech32: кодирование/декодирование адресов, HRP по chain_id: mainnet
   `ufc1`, testnet `tufc1`, regtest `rufc1`. Тесты: валидные векторы,
   invalid checksum → типизированная ошибка.
5. Тесты: sign/verify roundtrip; verify отклоняет подмену байтов; keystore
   encrypt → decrypt roundtrip; неверный пароль → ошибка; HD-деривация
   стабильна; keystore-файл не содержит пароль/ключ в открытом виде
   (инвариант #15).

Критерии приёмки:
- [ ] `cargo test -p ufc-wallet` green; clippy/fmt clean.
- [ ] Инвариант #24 проверен compile-fail/doc-тестом (передача
      OperatorKeystore в agent-функцию не компилируется).
- [ ] BACKLOG: UFC-008, UFC-009, UFC-010 → DONE.
```

### P0-05 — Replay protection + детерминированный генезис (UFC-011, UFC-012)

```text
Задача: replay protection и генезис по ARCHITECT (инварианты #2, #10) и
ROADMAP Этап 0.

Требования:
1. ufc-core: `ChainId` enum { Mainnet = 1, Testnet = 2, Regtest = 3 };
   chain_id входит в КАНОНИЧЕСКИЕ байты каждой транзакции (обнови serialize
   P0-03, если ещё не включено). Правило nonce: строго монотонный per
   sender — на Stage 0 это валидационное ПРАВИЛО в core (функция
   check_replay(tx, expected_nonce) -> Result, ошибка NonceNotMonotonic),
   state-tracking появится на Stage 1.
2. Genesis: детерминированный `genesis.json` (testnet fixture):
   - allocations (pre-mint), total cap, параметры tail emission 0.6%/год;
   - genesis builder: JSON → Genesis (serde — config-путь, разрешено) →
     канонические байты → blake3.
3. `EXPECTED_GENESIS_HASH`: константа в ufc-core (значение вычислено из
   fixture). ufc-node при старте: загрузить genesis.json, сверить хэш,
   несовпадение → фатальная типизированная ошибка.
4. Интеграционный тест (tests/genesis.rs): fixture → build → hash ==
   EXPECTED_GENESIS_HASH; изменение одного байта fixture ломает тест.

Критерии приёмки:
- [ ] tx с неверным chain_id / nonce — типизированный reject (unit-тест).
- [ ] Genesis hash детерминирован и сверяется при старте узла.
- [ ] BACKLOG: UFC-011, UFC-012 → DONE.
```

### P0-06 — Лимиты, framing, fuzz-таргеты (UFC-013, UFC-018)

```text
Задача: лимиты сообщений и length-prefixed framing с проверкой ДО
аллокации (инвариант #8), плюс первые fuzz-таргеты (ARCHITECT §3.17).

Требования:
1. ufc-net/src/limits.rs: константы MAX_TX_SIZE, MAX_MESSAGE_SIZE,
   MAX_BATCH_TXS. Значения в ADR/ARCHITECT не заданы — предложи
   обоснованные дефолты, зафиксируй как константы с doc-комментарием и
   пометкой `TODO(ADR-0009 amendment): вынести значения в ADR` (правило 10
   контекст-промпта). Обоснование одним абзацем в PR.
2. ufc-net/src/framing.rs: length-prefixed framing: u32 length → проверка
   length <= MAX_MESSAGE_SIZE ДО аллокации буфера → payload. Ошибки:
   FrameTooLarge { len, max }, UnexpectedEof, ZeroLength. API кодера:
   encode/decode, streaming-декодер (state machine) для TCP.
3. cargo-fuzz: crate fuzz/ (вне workspace members): таргеты
   `serialize_roundtrip`, `framing_decode` (truncated, oversize header,
   random bytes — 0 panics, только типизированные ошибки). Убедись:
   decode битых данных никогда не паникует и не аллоцирует до проверки
   лимита.
4. Тесты: framing golden-векторы; oversize length отклонён до аллокации.

Критерии приёмки:
- [ ] `cargo +nightly fuzz run <target>` — smoke 60 сек на каждый таргет,
      0 crashes.
- [ ] CI: fuzz-джоба nightly/optional (build-only достаточно для Stage 0).
- [ ] BACKLOG: UFC-013, UFC-018 → DONE.
```

### P0-07 — Threat model + TLA+ skeleton (UFC-015, UFC-016)

```text
Задача: docs/security/THREAT_MODEL.md и docs/spec/dag_consensus.tla
(ARCHITECT §6 — 28 векторов, §3.17). Это документы для человеческого
ревью: агент готовит черновик, человек ревьюит (DoD: «ревьюнуты»).

Требования:
1. THREAT_MODEL.md: STRIDE-таблица всех 28 векторов из ARCHITECT §6
   (сохранить нумерацию 1–28!). Колонки: #, вектор, категория STRIDE,
   затрагиваемые подсистемы, митигация (из ARCHITECT), инвариант (#N из
   §5), статус митигации на Stage 0 (почти везде «не реализовано —
   Stage N» — это честно, так и пиши; Stage 0 уже покрывает: framing
   лимиты → вектор 17, keystore → часть 23, reproducible builds → 28).
2. dag_consensus.tla skeleton: CONSTANTS N (валидаторы), F (византийские);
   переменные: rounds, certificates, finalized. Свойства:
   - Safety: `NoConflictingFinal` — не существуют два конфликтующих
     certified-блока, оба финализированы;
   - Liveness: коммит прогрессирует при partial synchrony.
   Достаточно скелета с TODO для commit-rule (детали — ADR-0002, Stage 3):
   помеченные TODO-комментарии вместо выдуманной семантики. Если TLC
   доступен — проверь парсинг; иначе — только синтаксический ревью,
   отметь это в PR.
3. В обоих документах — ссылка на источник (ARCHITECT §6/§3.17) и дата.

Критерии приёмки:
- [ ] Все 28 векторов покрыты строками; нумерация совпадает с ARCHITECT.
- [ ] tla-файл — синтаксически корректный скелет, свойства объявлены.
- [ ] BACKLOG: UFC-015, UFC-016 → IN PROGRESS до завершения человеческого
      ревью, затем → DONE (статус меняет ревьюер коммитом).
```

### P0-08 — Reproducible builds (UFC-017)

```text
Задача: cosign + SLSA provenance в release CI (инвариант #14).

Требования:
1. .github/workflows/release.yml (ручной trigger на тег v*): build
   --locked --release на Linux; фиксированный SOURCE_DATE_EPOCH;
   артефакт + sha256.
2. cosign: signing артефакта (keyless — GitHub OIDC — достаточно для
   старта; секреты не в репозитории, инвариант #15).
3. SLSA provenance: slsa-github-generator (generic workflow) для
   артефакта.
4. docs/ops/REPRODUCIBLE.md: как проверить подпись и provenance (команды
   cosign verify), как обеспечить байт-идентичную сборку.
5. Проверь сборку дважды — хэши идентичны (задокументируй способ).

Критерии приёмки:
- [ ] Workflow в репозитории; dry-run успешен на тестовом теге.
- [ ] Секретов в репо нет; всё через GitHub OIDC.
- [ ] BACKLOG: UFC-017 → DONE.
```

### P0-09 — README (UFC-020)

```text
Задача: README.md — позиционирование проекта (сейчас в README одна
строка).

Требования:
1. Заголовок + краткое позиционирование: UltraFasterCoin — agent-native
   Layer-1 с instant finality: DAG-mempool (Narwhal) + BFT-ordering
   (Bullshark), финальность ~2 DAG-раунда; шардирование
   (Nightshade→Cerberus); zk-rollup + payment/state channels для
   agent-to-agent micropayments; MCP/ACP; Apache-2.0.
2. Ключевые свойства списком (из ARCHITECT «Введение»): availability ≠
   ordering, secp256k1+BLS12-381, WASM (wasmi), UFIP-governance,
   professional UI.
3. Карта репозитория: analytics/ (ARCHITECT/ROADMAP/BACKLOG/
   prompt-stage0.md), docs/ (ADR 0001–0024, spec, security), crates/
   (появятся по стадиям).
4. Статус: честный — «Stage 0 — фундамент в разработке» (инвариант #29);
   quick start НЕ выдумывать, вместо него — ссылка на ROADMAP «Что делать
   в первую очередь».
5. Ссылки на ARCHITECT.md, ROADMAP.md, BACKLOG.md, docs/ADR/README.md.
6. Бейджи CI (build status).

Критерии приёмки:
- [ ] README не содержит фиктивных команд/фич, которых нет.
- [ ] Все ссылки на документы корректны.
- [ ] BACKLOG: UFC-020 → DONE.
```

### P0-10 — Интеграционный прогон + changelog `0.1.0 — foundation`

```text
Задача: финальная сборка Stage 0 в единый интеграционный тест и changelog.

Требования:
1. tests/stage0_integration.rs (в ufc-node или tests-крейте): сценарий —
   создать keystore (agent + operator) → деривировать HD-ключ из мнемоники
   → собрать Transaction (canonical bytes) → подписать → verify →
   chain_id/nonce replay-проверка (верный/неверный) → framing encode →
   decode → байт-идентично → genesis build → hash == EXPECTED_GENESIS_HASH.
   Всё на реальных компонентах, без mock-фейков.
2. CHANGELOG.md (keepachangelog-формат): запись `0.1.0 — foundation` с
   кратким перечнем (workspace, serialize+golden, wallet, keystore, HD,
   bech32, replay protection, genesis, framing, threat model, TLA+,
   reproducible builds, CI, UI-фундамент P0-11..P0-14, README).
3. Сверка: все Stage 0 DoD-пункты ROADMAP закрыты либо явно перенесены
   (перенос — отдельной строкой в PR, с указанием причины).

Критерии приёмки:
- [ ] Интеграционный тест green в CI на 3 платформах.
- [ ] CHANGELOG.md существует и соответствует фактам.
- [ ] BACKLOG: все UFC-004..018 → DONE (или IN PROGRESS с мотивацией),
      сводка Stage 0 в BACKLOG обновлена.
```

---

## 6. UI-промпты (фундамент, вынесен из Stage 5 — см. §2)

### P0-11 — UI: design system `tokens.toml` + codegen (UFC-174)

```text
Задача: единый источник дизайн-токенов UFC по ADR-0013 и ARCHITECT §3.14/
§15: crates/ufc-ui с tokens.toml → автогенерация tokens.rs (egui) и
tokens.css (web).

Требования:
1. Добавь в workspace крейт `ufc-ui` (lib). Позиционирование: design
   system + UI-компоненты; зависимость только от публичных API
   (ARCHITECT §9.1), пока — standalone.
2. design/tokens.toml (формат TOML): секции color (light + dark тема:
   bg, surface, primary, secondary, accent, text-primary, text-secondary,
   border, focus-ring, error/warn/success), spacing (базовая сетка 4px),
   typography (font family, sizes, weights, line-height), radius, shadow,
   motion (длительности transition). Значения — профессиональные
   нейтральные (тёмная тема как основная для консоли валидатора, светлая —
   вторичная); контраст пар text/bg обязан проходить WCAG AA —
   проверяется P0-12.
3. Codegen (build.rs или xtask): tokens.toml →
   - src/tokens.rs: pub struct/consts для egui;
   - web/tokens.css: CSS custom properties (--ufc-color-bg и т.д.) с
     двумя темами через [data-theme].
   Один источник, оба артефакта генерируются, ручные правки запрещены
   (шапка файла `// @generated`).
4. Unit-тест: паритет — каждый токен из TOML присутствует и в tokens.rs,
   и в tokens.css (парсинг css), ни один не потерян; golden-тест списка
   имён токенов.
5. docs: короткий README в ufc-ui — как добавить токен, как работает
   codegen, ссылка на ADR-0013.

Критерии приёмки:
- [ ] `cargo build` генерирует оба артефакта; тесты паритета green.
- [ ] Ни одного хардкода цвета/отступа вне tokens (в ufc-ui).
- [ ] BACKLOG: добавить UFC-174 «UI: design system tokens.toml + codegen»
      (track ui, depends UFC-078, ссылка ADR-0013) → DONE.
```

### P0-12 — UI: i18n + WCAG AA CI-gate (UFC-175)

```text
Задача: i18n en/ru/zh из одного источника + автоматический WCAG AA gate
(инвариант #28) с первого дня.

Требования:
1. ufc-ui/i18n/{en,ru,zh}.toml: плоские ключи (screen.section.element),
   начальный состав: общие (ok/cancel/retry/unavailable/loading/error),
   wallet, dashboard, settings, explorer-заготовки. Правило честности:
   ключ `common.unavailable` обязателен — используется вместо фейков.
2. Codegen: TOML → src/i18n.rs (типизированный enum-ключ + lookup) и
   web/i18n/{locale}.json (для SPA). Паритет ключей: тест падает, если в
   какой-то локали нет ключа или есть лишний (parity CI-gate). Язык
   по умолчанию en; ru/zh — полные.
3. WCAG AA gate:
   a) contrast-скрипт (Rust или Node): читает tokens.toml, считает
      контраст пар (text-primary/surface, text-secondary/surface,
      focus-ring/bg и т.д.), assert >= 4.5:1 обычный текст, >= 3:1 крупный/
      компоненты; провал — CI red.
   b) axe-core job в CI (skeleton): после P0-13/P0-14 подключается к
      web-SPA (headless Chromium) и egui-скринам. На Stage 0 достаточно
      job-скелета с TODO(подключение после P0-13/14) — честная заглушка.
4. Отчёт контраста зафиксируй в PR (таблица пар и значения).

Критерии приёмки:
- [ ] Паритет ключей en/ru/zh — green; незаполненный перевод ломает CI.
- [ ] Контраст всех пар токенов — WCAG AA, значения в PR.
- [ ] BACKLOG: добавить UFC-175 «UI: i18n + WCAG AA CI-gate» → DONE.
```

### P0-13 — UI: egui launcher skeleton (UFC-176)

```text
Задача: скелет desktop-лаунчера на egui (ADR-0013) — навигация, темы,
доступность; данных ещё нет, поэтому только honest-stub экраны.

Требования:
1. ufc-ui: egui-приложение (bin ufc-launcher): окна/навигация: Home,
   Wallet, Node Dashboard, Agent Activity (заготовка), Settings
   (язык en/ru/zh — из P0-12, тема light/dark — из tokens).
2. Все стили — ТОЛЬКО через tokens.rs (P0-11). Focus ring видимый,
   клавиатурная навигация (Tab/Enter) работает — проверить вручную и
   описать в PR.
3. Честные заглушки (инвариант #29): каждый экран, где данных нет,
   показывает явное «unavailable» / «появится на Stage N» — тексты из
   i18n-ключа common.unavailable; никаких сгенерированных «похожих на
   реальные» данных.
4. Настройки: выбор локали/темы сохраняется (serde config-файл, не
   секретный).
5. a11y: контраст покрыт P0-12; egui a11y ограничен — зафиксируй
   известные ограничения в PR (fallback Tauri+Web — по ADR-0013
   amendment, как в Strangecoin).

Критерии приёмки:
- [ ] Лаунчер собирается и запускается на Linux; скриншоты экранов в PR.
- [ ] Ни одного хардкода стилей вне tokens; в UI-коде нет английских
      строк вне i18n.
- [ ] BACKLOG: добавить UFC-176 «UI: egui launcher skeleton» → DONE.
```

### P0-14 — UI: web-SPA explorer skeleton (UFC-177)

```text
Задача: скелет web-SPA explorer (ADR-0013: SolidJS + Vite + TS) — каркас
страниц, темы, i18n, a11y; данные появятся со Stage 3+.

Требования:
1. tools/explorer/: Vite + SolidJS + TypeScript scaffold; роуты:
   / (rounds overview), /round/:id, /certs, /batches, /tx/:id — заготовки.
2. Стили: ТОЛЬКО tokens.css из P0-11 (импорт сгенерированного файла);
   light/dark через [data-theme].
3. i18n: JSON из P0-12, переключатель en/ru/zh, parity уже в CI.
4. Данные: RPC-клиента НЕТ (ufc-api не реализован) — каждый экран
   показывает honest-состояние «unavailable / Stage N» (инвариант #29);
   определи типизированный слой DataSource с NotImplemented-заглушкой,
   чтобы потом подключить ufc-api без переделки компонентов.
5. a11y: axe-core в dev (npm script) и в CI (headless) на всех роутах —
   0 критических нарушений; семантическая разметка (main/nav/h1).
6. CI: job web (build + vitest smoke + axe); в основном ci.yml или
   отдельным workflow — зафиксируй выбор в PR.

Критерии приёмки:
- [ ] `npm run build` green; страницы рендерятся; axe 0 критических.
- [ ] Компоненты не содержат захардкоженных строк/цветов (всё через
      tokens/i18n).
- [ ] BACKLOG: добавить UFC-177 «UI: web-SPA explorer skeleton» → DONE;
      примечание в таблице Stage 5: «фундамент UI заложен в Stage 0
      (prompt-stage0.md P0-11..P0-14); UFC-095..098 остаются Stage 5».
```

---

## 7. P0-99 — Финальная валидация DoD Stage 0 (исполнять последним)

```text
Задача: сверить исполнение Stage 0 с DoD ROADMAP (Этап 0) и общими
критериями. Ты — аудитор: ничего не исправляй, только отчёт.

Проверь и собери отчёт по каждому пункту (OK / FAIL / N/A + ссылка на
PR/файл):
1. cargo test + clippy -D warnings зелёные в CI на 3 платформах.
2. Golden-векторы сериализации защищают кодировку (P0-03).
3. Wallet round-trip (sign/verify/replay-reject) протестирован (P0-04,
   P0-05).
4. Genesis hash детерминирован и сверяется при старте (P0-05).
5. Threat model + TLA+ skeleton написаны; статус ревью человеком
   отражён в BACKLOG честно (P0-07).
6. Reproducible builds в CI: cosign + SLSA (P0-08).
7. ADR-0006/0009/0012 на месте и не дублируются (были закрыты ранее).
8. Changelog: `0.1.0 — foundation` (P0-10).
9. UI-фундамент: tokens codegen + паритет, i18n parity, контраст WCAG AA
   (значения), egui-скелет, web-скелет, axe 0 критических (P0-11..P0-14).
10. BACKLOG: UFC-004..018 + UFC-174..177 — статусы корректны (DONE только
    по факту), no orphan items; сводка Stage 0 обновлена.
11. Инварианты Stage 0 из ARCHITECT §5: #2 (частично — правила в core),
    #8, #10, #11, #15, #24, #28, #29 — по каждому: где enforced, тест.
12. Anti-goals §11: нарушений нет (println, serde_json в consensus,
    hand-written crypto — отсутствуют).
13. README позиционирует проект и не обещает несуществующего (P0-09).

Формат отчёта: таблица пункт → статус → доказательство (ссылка на
файл/PR/CI-run). Список FAIL-пунктов — с предложением, каким промптом
(или новым ID) закрыть. Ничего не помечай DONE сам.
```

---

## 8. Сводка: промпты ↔ BACKLOG ID

| Промпт | UFC ID | Track | Зависит от |
|--------|--------|-------|------------|
| P0-01 Workspace skeleton | UFC-004 | core | — |
| P0-02 CI + tracing/errors/EventBus | UFC-005, UFC-014 | ops, core | P0-01 |
| P0-03 serialize + golden vectors | UFC-006, UFC-007 | core, security | P0-01 |
| P0-04 Wallet (secp256k1/keystore/HD/bech32) | UFC-008, UFC-009, UFC-010 | wallet | P0-03 |
| P0-05 Replay protection + genesis | UFC-011, UFC-012 | core | P0-03 |
| P0-06 Лимиты + framing + fuzz | UFC-013, UFC-018 | net, security | P0-03 |
| P0-07 Threat model + TLA+ skeleton | UFC-015, UFC-016 | security | — |
| P0-08 Reproducible builds | UFC-017 | ops | P0-02 |
| P0-09 README | UFC-020 | docs | — |
| P0-10 Интеграция + changelog 0.1.0 | сводный | — | P0-01..P0-09 |
| P0-11 UI: tokens.toml + codegen | UFC-174 (новый) | ui | P0-01 |
| P0-12 UI: i18n + WCAG AA gate | UFC-175 (новый) | ui | P0-11 |
| P0-13 UI: egui launcher skeleton | UFC-176 (новый) | ui | P0-11, P0-12 |
| P0-14 UI: web-SPA explorer skeleton | UFC-177 (новый) | ui | P0-11, P0-12 |
| P0-99 Финальная валидация DoD | — | security | все |

## 9. Правила ведения этого файла

- Файл обновляется в том же коммите, который двигает соответствующую задачу
  BACKLOG (чек-боксы приёмки здесь не ведём — источник статусов один:
  BACKLOG).
- Изменение состава промптов Stage 0 = новый PR + версия файла (semver
  minor).
- Промпты Stage 1+ (`prompt-stage1.md`) создаются по этому же шаблону после
  закрытия DoD Stage 0 (ROADMAP: «Не переходить к Stage 2 до DoD Stage 0 и
  Stage 1»).
