# analytics/prompt-stage1.md — Промпты для исполнения Stage 1 «Ядро + WASM VM + SMT state»

**Версия:** 1.1 (1.0 — core-промпты Stage 1; 1.1 — добавлен UI-трек
профессионального клиента, P1-11..P1-15)
**Дата:** 2026-12-19
**Связь:** `analytics/ARCHITECT.md` (v1.0), `analytics/ROADMAP.md` (v1.0, Этап 1),
`analytics/BACKLOG.md` (v1.0, UFC-021..037), `analytics/prompt-stage0.md` (v1.0 —
шаблон и правила P0-00).
**Назначение:** готовые промпты для AI-агента (Claude Code / Codex / Cursor),
исполняющего Stage 1 проекта UltraFasterCoin. Каждый промпт самодостаточен,
ссылается на ID бэклога, инварианты ARCHITECT и содержит критерии приёмки.

---

## 1. Как пользоваться

1. Исполнять промпты в порядке раздела 3 (карта зависимостей). Один промпт =
   один PR = один коммит, двигающий статусы в `analytics/BACKLOG.md`
   (правило commit-linked, BACKLOG §Правила ведения).
2. Промпт **P1-00 (Контекст)** вставляется в начало каждой новой сессии
   агента — до любого рабочего промпта.
3. После каждого промпта — прогон чек-листа приёмки самого промпта; после
   последнего — промпт **P1-99 (Финальная валидация DoD Stage 1)**.
4. Если агент не может завершить пункт приёмки — задача остаётся
   `IN PROGRESS`, пункт фиксируется комментарием в BACKLOG. Фиктивное
   «выполнение» запрещено (инвариант #29, Honesty).

## 2. Состояние на входе в Stage 1

**Закрыто на Stage 0:** changelog `0.1.0 — foundation`; workspace
(`ufc-core/ufc-net/ufc-storage/ufc-wallet/ufc-node/ufc-api` + `ufc-ui`),
canonical serialize + golden-векторы, wallet (secp256k1, keystore, HD,
bech32), replay protection + genesis, framing/лимиты + fuzz-таргеты,
reproducible builds, UI-фундамент (UFC-174..177).

**Остаток Stage 0 (не блокирует Stage 1):** UFC-015/016 — `IN PROGRESS
(P0-07)`: черновики `THREAT_MODEL.md` и `dag_consensus.tla` готовы, ждут
ревью человеком; статус меняет ревьюер коммитом. Эти промпты их НЕ
закрывают. Долг перед Stage 2 (ADR-0001 — precondition Этапа 2), не перед
Stage 1: ROADMAP требует «Не переходить к Stage 2 до DoD Stage 0 и
Stage 1», Stage 1 технически независим от ревью этих документов.

**Уже DONE и НЕ входит в эти промпты:** UFC-021..024 — ADR-0007
(WASM/wasmi), ADR-0008 (SMT + witness v2, ZK-friendly), ADR-0014 (gas
metering), ADR-0015 (precompiles); файлы в `docs/ADR/` — не пересоздавай.

**Новые артефакты Stage 1:**
- крейт **`ufc-vm-wasm`** (ARCHITECT §9) — добавляется в P1-03 по правилам
  §9.1: зависит только от `ufc-core`;
- расширение `ufc-core`: модули `state.rs`, `vm-traits.rs`, `economics.rs`,
  `governance.rs` (ARCHITECT §3.2) — ядро остаётся 0 I/O.

**Режим Stage 1:** single-validator, последовательное исполнение, БЕЗ сети и
DAG (они появляются на Stage 2+). Регтест-цикл tx → block → state →
receipt собирается in-process в интеграционных тестах, а не по сети.
Дальше в этом файле «блок» — регтест-конструкция для apply/verify, не
консенсусный блок DAG.

**Решение о UI-клиенте в Stage 1 (расхождение с ROADMAP).** ROADMAP относит
профессиональный UI к Stage 5 (UFC-095..098). По решению мейнтейнера
**клиентский UI-трек вынесен в Stage 1** (P1-11..P1-15): wallet-клиент
(keystore/HD/bech32), offline tx-builder (канонические байты + подпись),
режим embedded regtest (single-validator in-process как источник данных),
offline tx-inspector в web-SPA, UX/a11y/i18n-доводка. Причины:

- все примитивы клиента уже существуют после Stage 0/1 (wallet, serialize,
  tx-типы, receipts, регтест-нода) — UI строится на РЕАЛЬНЫХ данных без
  фиктивных (инвариант #29 соблюдается естественно, а не через заглушки);
- API-first эффект (как с UI-фундаментом Stage 0, см. prompt-stage0.md §2):
  клиент раньше уточнит требования к `ufc-api` (Stage 5), чем API будет
  реализован;
- design system, i18n en/ru/zh и WCAG AA CI-gate уже существуют
  (P0-11..P0-14) — расширять их сейчас дешевле, чем переоткрывать на Stage 5.

**Правило статусов:** исполнение P1-11..P1-15 НЕ закрывает UFC-095..098
(их DoD шире: explorer по rounds/certs/batches, agent console с ACP/
escrow/MCP playground, faucet — зависят от Stage 3–5). Новые задачи
UI-клиента фиксируются ID **UFC-178..182** (продолжение диапазона после
UFC-174..177) со ссылкой на родительские UFC; UFC-095..098 остаются
`TODO` (Stage 5).

**Зависимости крейтов:** клиентская часть `ufc-ui` получает прямые
зависимости на `ufc-wallet`, `ufc-core` и `ufc-node` (library-режим) —
SDK-роль по ARCHITECT §9.1 (ufc-sdk выполняет её на Stage 5; ufc-ui и так
вершина стека, циклов нет). Проверка `cargo tree` — в P1-11.

## 3. Карта зависимостей промптов

```
P1-00 (контекст, не является задачей)
  │
  ├─▶ P1-01 SMT state (UFC-025)
  │      │
  │      ├─▶ P1-02 Witness v2 + stateless verify (UFC-026, UFC-027)
  │      │
  │      ├─▶ P1-03 VM: wasmi + host functions (UFC-028)
  │      │      │
  │      │      ├─▶ P1-04 Precompiles (UFC-029)
  │      │      │
  │      │      ├─▶ P1-05 Gas metering (UFC-030)
  │      │      │
  │      │      ├─▶ P1-06 VM limits + reentrancy guard (UFC-031)
  │      │      │
  │      │      └─▶ P1-07 JSON ABI (UFC-032)
  │      │
  │      └─▶ P1-08 Tx-типы + Receipts (UFC-033, UFC-034)
  │              │        [create/call требует P1-03..P1-06]
  │              │
  │              └─▶ P1-09 Economics + Governance контуры (UFC-035, UFC-036)
  │
  └─▶ P1-10 Differential + fuzz + регтест e2e + changelog 0.2.0 (UFC-037)
           │
           └─▶ P1-99 Финальная валидация DoD Stage 1

  ┌─▶ P1-11 UI: wallet-клиент (UFC-178)            [достаточно Stage 0]
  │      │
  │      ├─▶ P1-12 UI: tx-builder offline (UFC-179)     [нужен P1-08]
  │      │      │
  │      │      └─▶ P1-13 UI: embedded regtest (UFC-180) [нужен P1-10]
  │      │
  │      └─▶ P1-14 UI: web-SPA tx-inspector (UFC-181)   [нужен P1-08]
  │              │
  │              └─▶ P1-15 UI: UX/a11y/i18n доводка (UFC-182)
```

Параллельность: P1-02 и P1-03 независимы после P1-01; P1-04..P1-07
независимы между собой после P1-03; P1-08 ждёт P1-03 (исполнение create/call).
UI-трек независим от core-промптов: P1-11 стартует сразу (достаточно Stage 0:
wallet + serialize + design system), P1-12/P1-14 ждут только P1-08, P1-13 —
P1-10; P1-15 — последним в UI-треке. UI-трек может исполняться параллельно
с P1-02..P1-07.

---

## 4. P1-00 — Контекст агента (вставлять в начало каждой сессии)

```text
Ты — AI-агент, работающий в репозитории UltraFasterCoin (github.com/
Reider85/UltraFasterCoin). Проект: greenfield Layer-1 blockchain для
AI-агентов с instant finality. Стек: Rust workspace; целевая архитектура —
DAG-mempool (Narwhal) + BFT-ordering (Bullshark) + шардирование
(Nightshade→Cerberus) + zk-rollup + payment/state channels; agent-native
(MCP/ACP), Apache-2.0.

Текущая стадия — Stage 1 «Ядро + WASM VM + SMT state» (single-validator,
без сети/DAG): чистое ядро с полным исполнением транзакций и контрактами
на одном валидаторе (правила, state, VM, receipts). Сеть, DAG-mempool и
ordering — Stage 2–3, НЕ реализуй их сейчас.

Обязательные источники перед любой задачей (прочитай целиком):
- analytics/ARCHITECT.md — §1 принципы, §3.1 serialize, §3.2 core, §3.17
  security, §5 инварианты 1–30, §6 STRIDE 1–28 (особенно 20), §9/§9.1
  карта workspace и правила зависимостей, §11 anti-goals, §13 чек-лист PR.
- analytics/ROADMAP.md — Этап 1 (задачи + DoD + риски), «Definition of
  Done — общие критерии».
- analytics/BACKLOG.md — Stage 1: UFC-025..037; статусы commit-linked.
- docs/ADR/ — уже приняты: 0006 (крипто), 0007 (WASM/wasmi), 0008 (SMT +
  witness v2, ZK-friendly), 0009 (Noise), 0012 (UFIP), 0014 (gas
  metering), 0015 (precompiles). Не пересоздавай и не противоречь им;
  расхождение с ADR — остановись и предложи amendment в PR.

Жёсткие правила (нарушение = переделка PR):
1. Honesty (инвариант #29): нереализованное — typed-заглушка с явной
   ошибкой (например, `Err(Error::NotImplemented { feature, issue })`);
   фиктивные данные и mock-ответы «как настоящие» запрещены.
2. Каноническая сериализация (инвариант #11): consensus-структуры (tx,
   receipts, witness) — только детерминированный бинарный кодек из
   ufc-core/serialize; serde_json — только config/api/explorer.
3. Никакого `println!` — только `tracing` (structured logging).
4. Ядро чистое: ufc-core — 0 I/O; персистентность (RocksDB) — Stage 4,
   сейчас state/receipts in-memory; ufc-vm-wasm зависит только от core
   (§9.1), общается с state через vm-traits.
5. VM-детерминизм: в консенсусном пути исполнения нет wall-clock, RNG,
   платформозависимой арифметики; gas_used одного вызова одинаков на
   любом узле.
6. Anti-goals ARCHITECT §11: без hand-written crypto (только audited
   crates: wasmi, secp256k1, blst, blake3/keccak), без serde_json в
   consensus, без Block-STM (последовательное исполнение), без
   state rent.
7. Каждый PR: `cargo test` + `cargo clippy --all-targets -- -D warnings` +
   `cargo fmt --check` зелёные; BACKLOG.md обновлён в том же коммите
   (статус задачи + ссылка на PR).
8. Лимиты проверяются ДО аллокации; ошибки — типизированные, не паника.
9. Порядок зависимостей крейтов — строго ARCHITECT §9.1.
10. Не выдумывай параметры, отсутствующие в ADR/ARCHITECT: если значение
    не задано (веса host-функций, режим reentrancy, block gas limit) —
    предложи вариант в PR с пометкой `TODO(ADR-xxxx)`, зафиксируй как
    константу и укажи это в описании PR для ревью.

Отчитывайся: список созданных/изменённых файлов, результаты тестов,
обновлённые ID BACKLOG.
```

---

## 5. Рабочие промпты Stage 1

### P1-01 — SMT state: чистое применение блоков (UFC-025)

```text
Задача: ufc-core/src/state.rs — Sparse Merkle Tree и чистое применение
блоков (ARCHITECT §3.2, ADR-0008, инвариант #1 в части детерминизма).

Требования:
1. SMT: 256-битные ключи (sparse), пустые поддеревья — хэш-константа
   (zero/empty marker); внутренние узлы — hash(left_child || right_child).
   Хэш-функция — за трейтом (реализация blake3 по ADR-0008): риск ROADMAP
   Этапа 1 в том, что blake3-гаджеты в zkVM могут оказаться дорогими и
   понадобится Poseidon-friendly дерево (ADR-0008 amendment); поэтому
   ФОРМАТ узлов и хранение фиксируются независимо от хэш-функции, чтобы
   amendment не менял формат storage.
2. API: чистые функции (без глобального mut, без I/O):
   - State::apply_block(&self, block) -> StateResult (новое состояние,
     старое не мутируется);
   - State::unapply_block(&self, block) — обратный ход для roundtrip;
   - свойство `state.root_after(block) == block.state_root` — property-тест.
3. Модель аккаунта (ADR-0008, совместимо с witness v2 — P1-02): address →
   { nonce, balance, code_hash, storage_root }; контрактный storage —
   отдельное sparse-поддерево per account.
4. proptest: apply→unapply восстанавливает root; вставка/обновление/
   удаление ключей; root зависит только от финального набора пар
   (не от порядка операций с одинаковым результатом); пустое дерево —
   фиксированный root.
5. In-memory, персистентности НЕТ (RocksDB — Stage 4); никаких файлов в
   ufc-core.

Критерии приёмки:
- [ ] `root_after(block) == block.state_root` — property green.
- [ ] apply/unapply roundtrip по root; детерминизм независим от порядка.
- [ ] ufc-core остаётся 0 I/O (проверь `cargo tree`, новых зависимостей
      с I/O нет).
- [ ] BACKLOG: UFC-025 → DONE (ссылка на PR).
```

### P1-02 — Witness v2 + stateless verify (UFC-026, UFC-027)

```text
Задача: witness v2 поверх SMT (ADR-0008; наследование Strangecoin
S4-res-P03): доказательства доступа к storage, code preimages,
stateless-верификация блока.

Требования:
1. prove_storage(state, keys) -> StorageProof (компактный multi-proof, не
   отдельный путь на каждый ключ); verify_storage_proof(root, proof,
   keys) -> Result — типизированные ошибки на неполный/противоречивый
   witness, не паника.
2. Code preimages: код контракта поставляется вместе с witness'ом;
   проверка blake3(code) == code_hash при stateless-исполнении.
3. verify_block_stateless(block, witness, pre_state_root) — исполнение
   блока БЕЗ полного state: только witness + code preimages; результат —
   пост-стейт root + receipts. Это фундамент light-client (Stage 3,
   UFC-055/074) и rollup-трекинга (Stage 8), поэтому формат версионируется
   (format_version) и сериализуется канонически (ufc-core/serialize) с
   golden-векторами.
4. Тест «light-client» (ROADMAP DoD): witness для блока с transfer +
   contract call → stateless verify проходит; witness без нужного ключа
   или с чужим кодом → типизированный reject.
5. Задел ZK-friendliness: структура доказательств не предполагает
   хэширование вне трейта P1-01 (см. риск ROADMAP Этапа 1).

Критерии приёмки:
- [ ] Stateless verify проходит на регтест-блоке (transfer + call).
- [ ] Неполный/битый witness → типизированный reject (unit-тесты).
- [ ] Witness v2 в канонических байтах + golden-векторы.
- [ ] BACKLOG: UFC-026, UFC-027 → DONE.
```

### P1-03 — VM: wasmi runtime + host functions (UFC-028)

```text
Задача: новый крейт ufc-vm-wasm — исполнение контрактов на wasmi
(ADR-0007), полный набор host functions по ROADMAP Этап 1 / ARCHITECT §3.2.

Требования:
1. Добавь крейт `ufc-vm-wasm` в workspace по правилам ARCHITECT §9.1:
   зависит ТОЛЬКО от ufc-core. В ufc-core заведи модуль `vm-traits.rs`:
   трейт Host (доступ контракта к storage/логам/контексту блока) и трейт
   Executor — чтобы будущий executor (ufc-node) не зависел от wasmi
   напрямую, а VM не знал про state (инверсия по §9.1).
2. wasmi runtime: загрузка модуля (валидация байткода), instantiate,
   invoke; только детерминированные расширения (без floating-point
   неопределённости — зафиксируй политику в doc; fuel включается в P1-05).
3. Host functions (полный набор ROADMAP Этапа 1):
   secp256k1_verify, bls_verify (через blst), blake3, keccak,
   storage_read, storage_write, call, delegatecall, staticcall,
   block_context (chain_id, round placeholder, block gas limit, sender),
   gas_left (возвращает заглушку-контур до P1-05 — честно, без выдуманных
   значений), emit_log.
4. staticcall — read-only: попытка записи из статического контекста →
   контролируемый reject; delegatecall сохраняет storage-контекст
   вызывающего.
5. Fixture-контракты (wat/wasm, закоммичены): storage roundtrip, emit_log,
   call другого контракта, staticcall (включая нарушение read-only →
   reject), revert-путь с откатом эффектов.
6. Никакого hand-written crypto; всё через audited crates.

Критерии приёмки:
- [ ] ufc-vm-wasm в workspace; `cargo tree` не нарушает §9.1.
- [ ] Все host functions из ROADMAP Этапа 1 реализованы и покрыты
      fixture-контрактами.
- [ ] BACKLOG: UFC-028 → DONE.
```

### P1-04 — Precompiles (UFC-029)

```text
Задача: precompiles по ADR-0015: ecrecover, sha256, keccak, blake3,
bls_aggregate, modexp.

Требования:
1. Фиксированные адреса прекомпайлов (0x01..0x06 в порядке списка ADR-0015;
   диапазон — константы с doc-комментарием); вызов из WASM через
   host-функцию precompile_call(id, input) -> Result<Vec<u8>>.
2. Семантика входа/выхода каждого прекомпайла — по ADR-0015; формат —
   байтовые буферы; для каждого: doc + golden-векторы, включая
   невалидные входы → типизированная ошибка PrecompileError.
3. Gas: вес каждого прекомпайла — по таблице весов ADR-0014; если вес
   для какого-то прекомпайла в ADR не задан — константа с пометкой
   `TODO(ADR-0014 amendment)` (правило 10 контекст-промпта).
4. ecrecover: recoverable ECDSA secp256k1 (семантика eth_ecrecover —
   совместимость eth_* на Stage 5); bls_aggregate — через blst;
   modexp — через примитивы без hand-written big-int, если применимо.
5. Unit-тесты: golden на все 6 (валидные + невалидные входы); вызов
   несуществующего id → типизированный reject.

Критерии приёмки:
- [ ] Все 6 прекомпайлов доступны из WASM-контрактов (fixture-тест).
- [ ] Невалидные входы → типизированный reject, не паника.
- [ ] BACKLOG: UFC-029 → DONE.
```

### P1-05 — Gas metering (UFC-030)

```text
Задача: gas metering (ADR-0014): instruction counting + host weights.

Требования:
1. Измерение инструкций wasmi через fuel; конверсия fuel ↔ gas —
   зафиксированная константа (doc + происхождение значения, при
   отсутствии в ADR — `TODO(ADR-0014 amendment)`).
2. Host weights: весовая таблица для host functions (crypto / storage /
   log / precompiles из P1-04); списание до выполнения операции.
3. Out-of-gas → типизированная ошибка OutOfGas; полный откат эффекта
   вызова к границе call-фрейма (revert), никаких частичных эффектов в
   storage/логах.
4. Детерминизм: gas_used одного и того же вызова одинаков на любой
   платформе (property-тест, CI на 3 ОС уже даёт это бесплатно —
   зафиксируй assertion в тесте).
5. Интеграция с P1-03: gas_left возвращает реальный остаток (замена
   контура); block_context отдаёт block gas limit.
6. Тесты: gas корректно списывается (инструкции + host); эджи-кейсы:
   gas исчерпан внутри host function, внутри вложенного call, при
   depth limit.

Критерии приёмки:
- [ ] gas_used детерминирован (proptest green).
- [ ] OutOfGas → полный revert (storage и логи без частичных эффектов).
- [ ] BACKLOG: UFC-030 → DONE.
```

### P1-06 — VM limits + reentrancy guard (UFC-031)

```text
Задача: лимиты VM и reentrancy guard (ARCHITECT §6 threat 20; ROADMAP
Этап 1; anti-goal §11 — checked arithmetic).

Требования:
1. Лимиты (константы с doc, происхождение — ROADMAP Этап 1): code
   24 KB, storage 1 MB per contract, call depth 1024. Превышение →
   типизированные ошибки CodeTooLarge / StorageLimitExceeded /
   DepthLimitExceeded (никаких паник).
2. Reentrancy guard: режим защиты от повторного входа (модель EIP-150-
   стиля или полный запрет) — выбери по ADR-0007; если ADR режим не
   фиксирует — предложи в PR с пометкой `TODO(ADR-0007 amendment)`.
3. Checked arithmetic во всех расчётах VM/executor/state (checked_*/try_*,
   отказ от возможных overflow в release); нарушение → типизированная
   ошибка, не panic (подтвердит fuzz в P1-10).
4. Fixture-контракты: превышение каждого лимита; reentrancy-попытка
   (контракт вызывает сам себя через call/delegatecall) →
   контролируемый reject; арифметический overflow в контракте →
   контролируемая ошибка WASM-модуля, не паника рантайма.

Критерии приёмки:
- [ ] Все три лимита enforced, типизированные ошибки покрыты тестами.
- [ ] Reentrancy-сценарий покрыт fixture-контрактом.
- [ ] BACKLOG: UFC-031 → DONE.
```

### P1-07 — JSON ABI (UFC-032)

```text
Задача: JSON ABI контрактов (ARCHITECT §3.2) с заделом на WIT.

Требования:
1. Формат JSON ABI (serde — config/api-путь, разрешено; в consensus-пути
   его нет): функции с входами/выходами (типы: u256/i256, bytes, bool,
   address, string, arrays, fixed maps), события (для emit_log).
2. Каноническая упаковка аргументов вызова: детерминированный бинарный
   кодек аргументов call-данных на базе ufc-core/serialize (не JSON!) —
   контракт получает/возвращает байты, ABI описывает их структуру;
   golden-векторы упаковки.
3. WIT-задел: типы ABI описываются переносимо в component model (WIT):
   если возможна частичная генерация .wit из ABI (скрипт/xtask) — сделай
   и покрой тестом; если полноценно нельзя — честная typed-заглушка с
   `TODO(ADR-0007 amendment)`, без выдуманной генерации.
4. Тесты: ABI JSON → упаковка аргументов → вызов fixture-контракта →
   декод результата; roundtrip.

Критерии приёмки:
- [ ] ABI покрывает все типы host-совместимого интерфейса; упаковка
      канонична (golden).
- [ ] serde_json не попадает в consensus-пути (проверь импорты).
- [ ] BACKLOG: UFC-032 → DONE.
```

### P1-08 — Tx-типы + Receipts (UFC-033, UFC-034)

```text
Задача: полный набор tx-типов Stage 1 и Receipts (инварианты #2, #13;
заготовки для Stage 6/8 по ADR-0004/0018).

Требования:
1. Tx-типы (расширь сериализацию P0-03 — диапазон tx_type уже
   зарезервирован): transfer, create (deploy code), call, blob
   (DA-заготовка Stage 8), stake_deposit, stake_withdraw (заготовка
   Stage 6). Каждый тип: канонические байты + golden + валидационные
   правила (chain_id, nonce, подпись, лимиты размеров).
2. Исполнение в executor (single-validator, поверх P1-01/P1-03..P1-06):
   - transfer: баланс + nonce;
   - create: code_hash = blake3(code), storage_root пустой, code ≤ 24KB;
   - call: VM-исполнение с gas (P1-05);
   - blob: валидация размера payload (лимиты P0-06), сохранение в
     batch-структуре регтеста; DA-механизм и data-fee market — Stage 8,
     НЕ выдумывай (honest: только валидация + хранение);
   - stake_deposit / stake_withdraw: минимальный стейк-реестр в state
     (locked-сумма per validator address); delegation, slashing,
     экономика стейкинга — Stage 6: реализуй ровно реестр, ничего
     сверх.
3. Receipts (инвариант #13): Receipt { gas_used, logs, status } —
   создаётся при исполнении, НЕИЗМЕНЯЕМ после; каноническая сериализация
   + golden; хранение txid → receipt in-memory (RocksDB — Stage 4).
4. Тесты: каждый tx-тип — happy path + invalid-пути (битая подпись,
   неверный nonce, недостаточно баланса, code слишком большой, blob
   сверх лимита, stake сверх баланса) → типизированные reject; golden на
   все кодировки.

Критерии приёмки:
- [ ] Все 6 tx-типов кодируются, исполняются и отклоняются по правилам.
- [ ] Receipt roundtrip + golden; иммутабельность подтверждена хэшем.
- [ ] BACKLOG: UFC-033, UFC-034 → DONE.
```

### P1-09 — Economics + Governance контуры (UFC-035, UFC-036)

```text
Задача: ufc-core/economics.rs и ufc-core/governance.rs — контуры Stage 1
(полная экономика — Stage 6, ADR-0018/0019; не реализуй её сейчас).

Требования:
1. economics.rs (чистые функции, 0 I/O):
   - fixed block gas limit (константа; если значения нет в ADR-0014/0019 —
     `TODO(ADR-0019)`, инвариант #12 в контуре);
   - min_relay_fee — фаза 0, фиксированный (ROADMAP §7.2);
   - block_reward_at_epoch(epoch) — формула tail emission 0.6%/год от
     параметров генезиса (pre-mint cap, tail rate, epochs/год из
     genesis fixture P0-05); unit-тест против fixture-значений, включая
     границу активации (до cap — 0 reward).
2. governance.rs (ADR-0012, инвариант #22):
   - consensus_version (u32, старт 1);
   - UFIP struct { id, hash, activation_epoch, description };
   - механизм activation epoch: правила применения consensus_version по
     границе эпох — версия меняется ТОЛЬКО на границе, блок знает свою
     версию (property-тест);
   - on-chain signaling (BLS-аттестации, threshold 75%) — Stage 6:
     честная typed-заглушка `NotImplemented`.
3. Параметры — из Genesis (P0-05), без дублирования хардкодом.

Критерии приёмки:
- [ ] block_reward_at_epoch сходится с параметрами генезиса (тест,
      включая границу активации tail emission).
- [ ] consensus_version меняется только по activation epoch (property).
- [ ] BACKLOG: UFC-035, UFC-036 → DONE.
```

### P1-10 — Differential testing + fuzz + регтест e2e + changelog 0.2.0 (UFC-037)

```text
Задача: безопасность и сборка стадии: differential wasmi vs wasmtime,
fuzz-таргеты VM, single-node регтест полный цикл, changelog 0.2.0.

Требования:
1. Differential testing (ARCHITECT §3.17): одна и та же последовательность
   вызовов исполняется на wasmi (ufc-vm-wasm) и wasmtime (test-only
   dependency, НЕ в прод-зависимостях). Сравнение: status, storage-
   эффекты, логи — обязаны совпадать; gas_used может расходиться
   (разные движки) — зафиксируй это правило в тесте. Корпус:
   fixture-контракты P1-03..P1-07 (+ wasm-smith, если применимо).
2. cargo-fuzz: новые таргеты `vm_host_functions`, `gas_metering`,
   `abi_codec` (существующие serialize/framing из P0-06 остаются);
   smoke 60 сек на каждый — 0 crashes, только типизированные ошибки.
3. Регтест single-validator (ROADMAP DoD, интеграционный тест в ufc-node,
   tests/stage1_regtest.rs): полный цикл in-process — genesis → funded
   account (fixture) → transfer → create contract → call contract →
   receipt (gas_used, logs, status) → state root → verify_block_
   stateless (P1-02) → unapply → apply roundtrip. Без сети, без
   фиктивных данных.
4. CHANGELOG.md: `0.2.0 — core + VM + state` — перечень строго по
   фактам (state, witness v2, VM, precompiles, gas, limits, ABI, tx-
   типы, receipts, economics/governance контуры, differential, fuzz).
5. Сверка DoD Этапа 1: все пункты ROADMAP закрыты либо явно перенесены
   (перенос — отдельной строкой в PR с причиной).

Критерии приёмки:
- [ ] Differential: 0 расхождений статуса/эффектов на корпусе.
- [ ] Fuzz smoke green; CI fuzz-джоба (build-only достаточно, как в P0-06).
- [ ] Регтест e2e green в CI на 3 платформах.
- [ ] CHANGELOG 0.2.0; BACKLOG: UFC-037 → DONE, сводка Stage 1 обновлена.
```

---

## 6. UI-промпты: профессиональный клиент (вынесен из Stage 5 — см. §2)

### P1-11 — UI: wallet-клиент (UFC-178)

```text
Задача: wallet-экраны egui-лаунчера на РЕАЛЬНЫХ примитивах ufc-wallet
(P0-04) и ufc-core — первый экран клиента с настоящими данными, а не
заглушками (ADR-0013, ARCHITECT §3.10/§3.14/§15; инварианты #15, #24,
#28, #29).

Требования:
1. Крейт-зависимости: ufc-ui (клиентская часть) получает прямые
   зависимости ufc-wallet, ufc-core — SDK-роль по §9.1 (см. §2). Проверь
   `cargo tree`: циклов нет, ui обращается только к публичным API крейтов.
2. Экран Wallet:
   - создание keystore: генерация мнемоники BIP-39 (показывается ОДИН раз
     с явным предупреждением и подтверждением сохранения), установка
     пароля (PBKDF2-параметры из P0-04);
   - открытие существующего keystore по паролю; неверный пароль —
     типизированная ошибка в UI, не паника;
   - список деривированных аккаунтов (HD-пути `m/44'/1234'/...`) с
     адресами bech32; HRP по выбранной сети: ufc1/tufc1/rufc1
     (переключатель; для Stage 1 по умолчанию regtest `rufc1`);
   - смена сети перерисовывает адреса без перезапуска.
3. Изоляция ключей (инвариант #24): UI использует только
   AgentKeystore-семантику (EOA-ключи клиента); Operator-ключи из UI
   недоступны — тип-система P0-04 гарантирует; добавь проверку, что
   UI-модули не импортируют OperatorKeystore (grep-тест/clippy).
4. Честность (инвариант #29): баланс и история — «unavailable / Stage 2+»
   (нет ни сети, ни API) — ключ i18n common.unavailable; НИКАКИХ
   выдуманных балансов или транзакций. Адреса и HD-пути — реальные,
   из деривации.
5. Секреты: мнемоника/ключи/пароль не пишутся в конфиг, логи и
   state-файл UI (инвариант #15); keystore-файл — только через API
   ufc-wallet; после закрытия экрана мнемоника затирается из памяти,
   насколько это позволяет egui/Rust (зафиксируй подход в PR).
6. Все строки — i18n (en/ru/zh, полный паритет), все стили — только
   tokens (P0-11/P0-12); клавиатурная навигация (Tab/Shift+Tab/Enter),
   видимый focus ring.

Критерии приёмки:
- [ ] Полный цикл в UI: создать keystore → деривация аккаунтов → адреса
      bech32 → переоткрыть keystore по паролю (roundtrip на реальном
      файле).
- [ ] Ни одного выдуманного баланса/tx; unavailable-маркеры из i18n.
- [ ] i18n parity + контраст WCAG AA green на новых экранах; утечек
      секретов нет (grep-тест: мнемоника/пароль не в логах/конфиге).
- [ ] BACKLOG: добавить UFC-178 (track ui, depends UFC-176; ссылка
      ADR-0013, инварианты #15/#24/#29) → DONE.
```

### P1-12 — UI: tx-builder offline (UFC-179)

```text
Задача: offline-конструктор транзакций в клиенте: сборка, подпись,
проверка, экспорт канонических байтов (инварианты #2, #11; P0-03/P0-05/
P1-08).

Требования:
1. Экран «New transaction»: выбор tx-типа из реализованных в P1-08 —
   transfer, stake_deposit, stake_withdraw, create, call (code/payload —
   ручной ввод для регтеста; blob — честно помечен «DA — Stage 8»);
   получатель (bech32 с валидацией HRP выбранной сети), сумма, nonce,
   chain_id — из выбранной сети (не редактируется руками).
2. Nonce-стратегия Stage 1: ручной ввод + подсказка «следующий по счёту»
   из локального счётчика клиента (state-tracking появится позже);
   повторный ввод уже использованного nonce — явное предупреждение
   replay (инвариант #2 визуализирован).
3. Подписание: secp256k1 на КАНОНИЧЕСКИХ байтах (ufc-core/serialize);
   txid (blake3) отображается сразу после подписи; verify перед
   экспортом (sign → verify roundtrip прямо в UI-потоке).
4. Экспорт: hex/файл канонических байтов — для подачи в embedded
   regtest (P1-13) и для будущего ufc-api; повторный импорт → decode →
   поля совпадают.
5. Валидация формы ДО подписи: битый адрес, nonce назад, сумма 0,
   code сверх 24KB — типизированные сообщения из i18n; подпись
   невалидной tx невозможна.
6. Тесты (launcher_ui.rs по образцу P0-13): сценарий build → sign →
   verify → export → import → decode идентичен; txid стабилен на
   фиксированном наборе полей (golden); битые байты при импорте —
   понятная ошибка, не паника.

Критерии приёмки:
- [ ] transfer подписан и верифицирован в UI; txid golden зафиксирован.
- [ ] Все ошибки формы — до подписи; replay-предупреждение работает.
- [ ] BACKLOG: добавить UFC-179 → DONE.
```

### P1-13 — UI: embedded regtest-режим (UFC-180)

```text
Задача: режим «локальная нода» в клиенте: single-validator регтест
(P1-10) in-process как источник данных UI — реальные данные вместо
заглушек (ARCHITECT §9.1: ufc-ui поверх ufc-node как библиотеки; сети
НЕТ до Stage 2).

Требования:
1. Интеграция: ufc-node как library (профиль regtest: genesis fixture
   P0-05, EXPECTED_GENESIS_HASH сверяется при старте); запуск/остановка
   из UI; события ноды — через tracing-подписку (структурированные
   события EventBus/tracing, НЕ парсинг stdout).
2. Экран Node Dashboard (расширение скелета P0-13): статус ноды,
   chain_id, genesis hash, счётчики обработанных блоков/tx регтеста;
   ЧЕСТНО: rounds/certificates/committee — «Stage 2/3» (unavailable),
   никаких декоративных значений (инвариант #29).
3. Подача tx: из tx-builder (P1-12) в регтест-ноду → отображение
   receipt { gas_used, logs, status } и изменение балансов отправителя/
   получателя (state регтеста — реальные данные); lookup по txid.
4. Балансы: адрес (из wallet-экрана) → баланс из state регтест-ноды;
   история — список receipts по адресу (in-memory регтеста, без
   выдуманных записей).
5. Lifecycle: остановка ноды graceful; на Stage 1 персистентности нет —
   при закрытии клиента состояние регтеста теряется, покажи это явно
   (i18n-строка предупреждения при остановке).
6. Тесты (launcher_ui.rs): старт ноды → submit transfer → receipt
   отображён → балансы изменились; всё in-process, без сети.

Критерии приёмки:
- [ ] Полный цикл в UI: wallet → build → sign → submit → receipt →
      баланс; только реальные данные регтеста.
- [ ] Rounds/certs/committee — honest unavailable (Stage 2/3).
- [ ] BACKLOG: добавить UFC-180 → DONE.
```

### P1-14 — UI: web-SPA tx-inspector (UFC-181)

```text
Задача: offline tx-inspector в web-SPA explorer (UFC-177): вставка
канонических байтов → структурированный разбор (ARCHITECT §3.14;
инварианты #11, #29).

Требования:
1. Новый роут /tx/inspect: ввод hex канонических байтов tx (или загрузка
   файла) → декодирование в структуру (tx-тип, chain_id, nonce,
   отправитель, payload по типу, подпись) + отображение
   txid = blake3(canonical).
2. Декодер: TS-реализация канонического кодека P0-03 (length-prefix,
   format_version, теги enum, u16/u8/фиксированные ширины); ПАРИТЕТ с
   Rust-кодеком: golden-векторы из crates/ufc-core tests/golden
   переиспользуются в vitest — одинаковые байты → одинаковая структура и
   txid; расхождение — CI red.
3. Подпись: проверка secp256k1 в браузере на Stage 1 НЕ реализуется —
   честная заглушка `Err(NotImplemented { feature: 'verify in web',
   issue: 'UFC-181' })`; поля подписи отображаются, статус проверки —
   «unavailable».
4. Ошибки: битые байты, неверная версия, переполнение length —
   типизированные сообщения из i18n; никакого молчаливого фейла или
   частичного рендера.
5. a11y: семантическая разметка (main/h1), axe-core в CI на новом роуте
   в двух темах — 0 критических; контраст из tokens.css.

Критерии приёмки:
- [ ] Golden-векторы Rust ↔ TS паритет (vitest green, CI job web).
- [ ] Битый ввод → внятная ошибка; никаких выдуманных полей.
- [ ] BACKLOG: добавить UFC-181 → DONE.
```

### P1-15 — UI: UX/a11y/i18n-доводка клиента + скриншоты (UFC-182)

```text
Задача: доводка клиентских экранов до профессионального уровня
(ADR-0013, ARCHITECT §15; инварианты #28, #29) и фиксация регрессий.

Требования:
1. UX-механика: сквозные потоки без мыши (Tab/Shift+Tab/Enter/Esc),
   видимый focus ring на всех интерактивах; единые компоненты
   состояний из design system: loading (только у реальных операций),
   error (типизированная, с retry где осмысленно), empty, unavailable.
2. i18n: все новые экраны P1-11..P1-14 — en/ru/zh полный паритет
   (parity-тест расширен); числа/даты — locale-aware формат.
3. WCAG: контраст-гейт на новых парах токенов (отчёт в PR); axe-core
   (web, все роуты, 2 темы) и скриншот-аудит (desktop) — 0 критических
   нарушений.
4. Скриншот-регрессия: обнови tests/launcher_screenshots.rs (по
   образцу P0-13) — все экраны клиента (wallet, tx-builder, node
   dashboard) в двух темах; golden-скриншоты закоммичены; скриншоты
   web-роута /tx/inspect — в CI job web.
5. Документация: ufc-ui/README — карта экранов клиента; честная таблица
   «что доступно на Stage 1 / что появится на Stage 3–5» (rounds, certs,
   committee, agent console, faucet — со стадиями); известные
   ограничения egui a11y актуальны (ADR-0013 amendment, P0-13).
6. CHANGELOG: в составе `0.2.0` — отдельный блок «UI-клиент
   (UFC-178..182)» с перечнем по фактам.

Критерии приёмки:
- [ ] Клавиатурный обход всех потоков клиента описан в PR и проверен.
- [ ] i18n parity + контраст + axe green; скриншоты обновлены и
      закоммичены.
- [ ] BACKLOG: добавить UFC-182 → DONE; сводка Stage 1 обновлена
      (новые ID UFC-178..182).
```

---

## 7. P1-99 — Финальная валидация DoD Stage 1 (исполнять последним)

```text
Задача: сверить исполнение Stage 1 с DoD ROADMAP (Этап 1) и общими
критериями. Ты — аудитор: ничего не исправляй, только отчёт.

Проверь и собери отчёт по каждому пункту (OK / FAIL / N/A + ссылка на
PR/файл):
1. cargo test + clippy -D warnings зелёные в CI на 3 платформах.
2. Single-node regtest: полный цикл tx → block → state → receipt (P1-10).
3. Контракты deploy/call работают; gas корректно расходуется и
   детерминирован (P1-03, P1-05).
4. Witness v2: verify_block_stateless проходит (light-client тест,
   P1-02).
5. Fuzzing: состояние честно отражено — smoke-прогон green, CI-джоба
   есть; пункт DoD «0 crashes за 7 дней» — зафиксируй фактический
   статус (дата старта continuous-прогона), не помечай DONE без
   факта (инвариант #29).
6. ADR-0007/0008/0014/0015 на месте, не дублируются, не противоречат
   коду (проверь соответствие: хэш-трейт SMT, веса gas, адреса
   прекомпайлов).
7. Инварианты ARCHITECT §5, применимые к Stage 1: #1 (контур: state
   детерминирован; финализация — Stage 3), #2, #11, #12 (контур), #13,
   #22 (контур), #29 — по каждому: где enforced, какой тест.
8. Anti-goals §11: нет serde_json в consensus, нет hand-written crypto,
   нет println, checked arithmetic везде в VM-пути, нет Block-STM.
9. §9.1: ufc-vm-wasm зависит только от ufc-core; ufc-core 0 I/O; нет
   циклов (`cargo tree`).
10. BACKLOG: UFC-025..037 — статусы корректны (DONE только по факту),
    no orphan items; сводка Stage 1 обновлена; UFC-015/016 (остаток
    Stage 0) упомянуты отдельной строкой со своим статусом.
11. Changelog: `0.2.0 — core + VM + state` соответствует фактам.
12. UI-клиент (UFC-178..182): wallet-клиент на реальных примитивах
    (никаких выдуманных балансов/историй); tx-builder offline (sign →
    verify → export, replay-предупреждения); embedded regtest (receipt/
    балансы реальные, rounds/certs/committee — honest unavailable);
    tx-inspector web (golden-паритет Rust ↔ TS); UX/a11y/i18n (WCAG AA,
    паритет en/ru/zh, скриншоты обновлены); UFC-095..098 остались
    `TODO` (Stage 5); UFC-178..182 — статусы корректны.
13. Чек-лист ARCHITECT §13 применён к PR-ам стадии (выборочно, по
    значимым пунктам).

Формат отчёта: таблица пункт → статус → доказательство (ссылка на
файл/PR/CI-run). Список FAIL-пунктов — с предложением, каким промптом
(или новым UFC ID) закрыть. Ничего не помечай DONE сам.
```

---

## 8. Сводка: промпты ↔ BACKLOG ID

| Промпт | UFC ID | Track | Зависит от |
|--------|--------|-------|------------|
| P1-01 SMT state | UFC-025 | state | Stage 0 (P0-03/P0-05) |
| P1-02 Witness v2 + stateless verify | UFC-026, UFC-027 | state | P1-01 |
| P1-03 VM: wasmi + host functions | UFC-028 | vm | P1-01 |
| P1-04 Precompiles | UFC-029 | vm | P1-03 |
| P1-05 Gas metering | UFC-030 | vm | P1-03 |
| P1-06 VM limits + reentrancy guard | UFC-031 | vm | P1-03 |
| P1-07 JSON ABI | UFC-032 | vm | P1-03 |
| P1-08 Tx-типы + Receipts | UFC-033, UFC-034 | core, state | P1-01, P1-03..P1-06 |
| P1-09 Economics + Governance контуры | UFC-035, UFC-036 | economics, governance | P1-08 |
| P1-10 Differential + fuzz + регтест + changelog 0.2.0 | UFC-037 | security, ops | P1-01..P1-09 |
| P1-11 UI: wallet-клиент | UFC-178 (новый) | ui | UFC-176; Stage 0 (P0-04) |
| P1-12 UI: tx-builder offline | UFC-179 (новый) | ui | P1-11, P1-08 |
| P1-13 UI: embedded regtest | UFC-180 (новый) | ui | P1-12, P1-10 |
| P1-14 UI: web-SPA tx-inspector | UFC-181 (новый) | ui | P1-08, UFC-177 |
| P1-15 UI: UX/a11y/i18n доводка | UFC-182 (новый) | ui | P1-11..P1-14 |
| P1-99 Финальная валидация DoD | — | security | все |

Не входят (закрыто ранее): UFC-021..024 (ADR-0007/0008/0014/0015 — DONE),
UFC-174..177 (UI-фундамент Stage 0 — DONE). Остаток Stage 0, ведётся
отдельно: UFC-015/016 (ревью человеком, P0-07).

UI-трек P1-11..P1-15 не закрывает UFC-095..098 — они остаются `TODO`
(Stage 5): их DoD включает explorer по rounds/certs/batches, agent console
(ACP inspector, escrow lifecycle, MCP playground) и faucet, которые
зависят от Stage 3–5; см. §2 «Решение о UI-клиенте в Stage 1».

## 9. Правила ведения этого файла

- Файл обновляется в том же коммите, который двигает соответствующую задачу
  BACKLOG (чек-боксы приёмки здесь не ведём — источник статусов один:
  BACKLOG).
- Изменение состава промптов Stage 1 = новый PR + версия файла (semver
  minor).
- UI-трек P1-11..P1-15 ведётся по тем же правилам, что и core-промпты:
  новые ID UFC-178..182 добавляются в BACKLOG в том же коммите (no
  orphan items); исполнение UI-трека не меняет статусы UFC-095..098.
- Промпты Stage 2 (`prompt-stage2.md`) создаются по этому же шаблону после
  закрытия DoD Stage 0 (включая ревью UFC-015/016) и Stage 1; первым
  делом Stage 2 — ADR-0001 (Narwhal vs Hashgraph), ключевая развилка
  проекта (ROADMAP: «Критические развилки»).
