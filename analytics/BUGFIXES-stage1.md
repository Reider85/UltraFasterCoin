# analytics/BUGFIXES-stage1.md — Аудит Stage 1 по промптам `analytics/prompt-stage1.md`

**Дата:** 2026-12-27
**База аудита:** коммит `d34a21a` (2026-12-27), репозиторий `Reider85/UltraFasterCoin`.
**Метод:** попромптная сверка исполнения `analytics/prompt-stage1.md` (P1-00..P1-15, P1-99)
с фактическим кодом. Тесты не запускались (в среде аудита нет Rust-тулчейна),
все выводы — по полному чтению исходников; зелёный статус `cargo test --all`
принят по собственной записи репозитория (`analytics/stage1_dod_audit.md`).

**Общий вердикт:** Stage 1 реализован на ~95%, BACKLOG-статусы `DONE (P1-XX)` в
основном обоснованы. Но найдено **2 критических бага**, **5 функциональных
пропусков** (нарушают конкретные пункты приёмки промптов) и ~15 ошибок
документации/тестов/процесса. Ниже — сначала сводка по промптам, потом
консолидированный план фиксов с приоритетами.

---

## 1. Сводка по промптам

| Промпт | UFC | Вердикт | Главные проблемы |
|---|---|---|---|
| P1-01 SMT state | UFC-025 | ⚠️ PARTIAL | **BF-01**: `unapply_block` откатывает ops в прямом порядке — блок с ≥2 ops на один ключ откатывается неверно |
| P1-02 Witness v2 | UFC-026/027 | ⚠️ PARTIAL | **BF-03**: `op.old` не аутентифицируется witness'ом; **BF-04**: preimage не требуется для контрактов, созданных блоком |
| P1-03 VM wasmi + hosts | UFC-028 | ⚠️ PARTIAL | **BF-08**: заявление о запрете SIMD ложно; неверный тип ошибки при отсутствии экспорта |
| P1-04 Precompiles | UFC-029 | ⚠️ PARTIAL | **BF-07**: ecrecover отвергает high-s — отклонение от семантики eth_ecrecover |
| P1-05 Gas metering | UFC-030 | ✅ OK | тест-гэп: OutOfGas на границе depth limit не покрыт; nested-call gas не резервируется |
| P1-06 VM limits | UFC-031 | ⚠️ PARTIAL | лимит storage — per-frame, не per-contract (честный TODO); `arith_overflow.wat` тестирует деление на ноль (**BF-10**) |
| P1-07 JSON ABI | UFC-032 | ✅ OK | только протухший README (**BF-09**) |
| P1-08 Tx + Receipts | UFC-033/034 | ❌ FAIL | **BF-02 (крит.)**: StakeWithdraw без проверки владельца — любой может вывести чужой стейк; **BF-05**: `unapply_last` не откатывает blobs/codes |
| P1-09 Economics/Governance | UFC-035/036 | ✅ OK* | EPOCHS_PER_YEAR/MIN_RELAY_FEE захардкожены (честные TODO, но промпт требовал genesis-параметр); `consensus_version` не подключён к Block |
| P1-10 Differential/fuzz/regtest | UFC-037 | ✅ OK* | противоречие ADR-0014 ↔ wasmi-fuel снято Amendment 1 (BF-16); счётчики BACKLOG исправлены (BF-15); continuous fuzz не начат |
| P1-11 UI wallet | UFC-178 | ⚠️ PARTIAL | **BF-06**: мнемоника/пароль не затираются при уходе с экрана Wallet в середине создания |
| P1-12 UI tx-builder | UFC-179 | ✅ OK | тесты в `tx_builder.rs`, а не `launcher_ui.rs` (косметика) |
| P1-13 UI embedded regtest | UFC-180 | ✅ OK* | embedded-нода работает с chain_id=2 (tufc1), а Stage-1 дефолт — rufc1; несогласованность с P1-11 |
| P1-14 UI tx-inspector | UFC-181 | ✅ OK | золотой паритет Rust↔TS реальный; мёртвая ветка fallback |
| P1-15 UI UX/a11y/i18n | UFC-182 | ⚠️ PARTIAL | **BF-14** закрыт (`crates/ufc-ui/docs/wcag-contrast.md` на месте, 29 пар × 2 темы, сверяется тестом); **BF-13**: web-скриншот-гейт без linux-хэшей не сравнивает пиксели в CI |
| P1-99 DoD-валидация | — | — | собственный аудит репо зафиксировал 2 FAIL (ADR-0014, счётчики); оба закрыты: счётчики — BF-15, ADR-0014 — BF-16 |

Соблюдено по всем промптам: нет `serde_json` в consensus-пути, нет `println!`,
ufc-core 0 I/O, зависимости §9.1 не нарушены, honesty-заглушки типизированы и
задокументированы, golden-векторы на месте.

---

## 2. Критические фиксы (P0 — делать немедленно)

### BF-01 — `unapply_block` откатывает ops в прямом порядке
- **Файл:** `crates/ufc-core/src/state.rs:554-592` (`apply_ops`)
- **Промпт:** P1-01, треб. 2 (`State::unapply_block` — обратный ход для roundtrip)
- **Баг:** при `undo == true` цикл `for op in ops` применяет `old`-значения в
  прямом порядке. Для блока с двумя ops на один ключ (A→B, затем B→C) unapply
  даёт `B` вместо `A`. Пропертест не ловит: ключи случайные 256-битные, коллизии
  в ≤8 ops невероятны. Достижимо из прод-пути `ufc-node/src/executor.rs:393-401`
  (`unapply_last`).
- **Фикс:**
  ```rust
  let ordered: &[StateOp] = if undo { /* реверс */ } else { ops };
  for op in ordered.iter().rev() { ... } // при undo; прямой порядок при apply
  ```
  Проще всего: собирать `touched` и применять через
  `for op in ops.iter().rev()` под `if undo`, иначе `ops.iter()`.
- **Тест-фикс (обязателен вместе с BF-01):** добавить в
  `crates/ufc-core/tests/state_proptest.rs` кейс с принудительным дублированием
  ключа (генерировать 2-3 ops по ОДНОМУ ключу) — текущий proptest
  `apply_unapply_restores_pre_state` (строки 90-108) не покрывает повторные ops
  на том же ключе.

### BF-02 — StakeWithdraw позволяет вывести чужой заблокированный стейк
- **Файл:** `crates/ufc-node/src/executor.rs:590-623`
- **Промпт:** P1-08, треб. 2 (stake_deposit/stake_withdraw — «реализуй ровно
  реестр»), инвариант #2 (replay/владелец), здравый смысл безопасности
- **Баг:** `TxPayload::StakeWithdraw { validator, amount }` списывает сумму со
  storage-слота `validator` и **кредитует отправителя tx**, без какой-либо связи
  между отправителем и валидатором. Депозит не записывает, кто внёс средства →
  любой аккаунт может дренировать лок любого валидатора. Даже как «минимальный
  реестр» это нарушение: реестр не консистентен по владению.
- **Фикс (минимальный, в границах Stage 1):** в ветке `StakeWithdraw` добавить
  `if validator != sender { return Err(RulesError::StakeOwnerMismatch {...}) }`
  (новый вариант `RulesError`), либо фиксировать в слоте депозитора
  `(depositor || validator)` → amount и проверять при выводе. Первый вариант —
  строго «ровно реестр», ничего сверх.

### BF-03 — `verify_block_stateless` не аутентифицирует `StateOp.old`
- **Файл:** `crates/ufc-core/src/witness.rs:533-593` (verify), `state.rs:562-571` (apply)
- **Промпт:** P1-02, треб. 3 (исполнение блока БЕЗ полного state, результат
  доверенный; фундамент light-client Stage 3)
- **Баг:** `verify_block_stateless` проверяет pre-state root через proof и
  пост-root через `apply_block`, но `apply_block` использует только `new`.
  Блок с ложьно объявленными `old`-значениями проходит stateless-верификацию, а
  затем ломает `unapply_block`/reorg-логику у любого узла, который на него
  положится.
- **Фикс:** после `verify_storage_proof` сверить каждый `op.old` (account и
  storage) с верифицированным pre-state из proof (`verified.accounts` /
  значения слотов). Несовпадение → новый вариант `WitnessError::OldValueMismatch`.
  Не забыть кейс `old == None` при существующем аккаунте (и наоборот) — это тоже
  должно reject'аться.

### BF-04 — Preimage не требуется для контрактов, созданных блоком
- **Файл:** `crates/ufc-core/src/witness.rs:575-581`
- **Промпт:** P1-02, треб. 2 (проверка `blake3(code) == code_hash` при
  stateless-исполнении)
- **Баг:** цикл проверки `MissingCodePreimage` идёт только по
  `verified.accounts` — это **пре-стейт** аккаунты. Аккаунт контракта,
  **созданный самим блоком** (`new: Some(account с code_hash X)`), не
  проверяется: блок может ввести новый контракт с кодом, отсутствующим в
  witness, и пройти верификацию.
- **Фикс:** расширить проверку на `new`-значения всех `StateOp::Account` в
  блоке: если `new.code_hash != EMPTY_HASH` и отсутствует в preimages (или это
  op create без preimage) → `MissingCodePreimage`. Для create-ops дополнительно
  потребовать сам preimage в witness, чтобы light-client мог проверить код.

### BF-05 — `unapply_last` не откатывает реестры blobs и codes
- **Файл:** `crates/ufc-node/src/executor.rs:393-401` (`unapply_last`); push —
  `:546-555` (blobs), `:652-654` (codes)
- **Промпт:** P1-08 (roundtrip применения/отката), P1-10 (regtest-цикл
  `unapply → apply roundtrip`)
- **Баг:** при откате блока удаляется только receipt; blob-данные и деплоенный
  байткод остаются доступными (`blobs()`/`code()`), хотя state их больше не
  содержит. Roundtrip-тесты не ловят, т.к. проверяют только root/state.
- **Фикс:** вести per-block индекс побочных записей (например,
  `side_index: Vec<BlockSide> { blob_index: Option<usize>, code_hashes: Vec<Key> }`
  на блок) и в `unapply_last` снимать `blobs`/`codes` по индексу. Тест:
  unapply блока с create/blob → `code()` и `blobs()` возвращают пусто, повторный
  apply восстанавливает.

### BF-06 — Секреты wallet не затираются при переключении экрана
- **Файл:** `crates/ufc-ui/src/launcher.rs:423-429` (`set_screen`);
  `crates/ufc-ui/src/wallet.rs:382-387` (`wipe_secrets`)
- **Промпт:** P1-11, треб. 5 («после закрытия экрана мнемоника затирается из
  памяти»), инвариант #15
- **Баг:** `set_screen` вызывает `wipe_secrets()` только у tx_builder. Уход
  (Esc/Tab на другой экран) из `WalletMode::Create` оставляет
  `WalletPanel.mnemonic` и пароли живыми в памяти до Drop панели.
- **Фикс:** в `set_screen` при `screen != Screen::Wallet` добавить
  `self.wallet.wipe_secrets()`. Тест в `tests/wallet_client.rs`: начать create →
  переключить экран → внутри WalletPanel секреты = None.

### BF-07 — ecrecover отвергает high-s: отклонение от eth_ecrecover
- **Файл:** `crates/ufc-vm-wasm/src/precompiles.rs:196-198`;
  golden `tests/golden/precompiles.json` (`ecrecover_high_s`)
- **Промпт:** P1-04, треб. 4 («семантика eth_ecrecover — совместимость eth_* на
  Stage 5»); ADR-0015
- **Баг:** Ethereum-прекомпайл `ecrecover` **принимает** high-s подписи;
  здесь стоит low-s-проверка → валидные по eth-семантике подписи будут
  отвергнуты. Для заявленной цели совместимости `eth_*` (Stage 5) это
  консенсусное расхождение, а не «строгость».
- **Фикс (варианты, на выбор мейнтейнера):**
  1. Убрать low-s-проверку, принять high-s (полная eth-совместимость);
  2. Оставить low-s, но зафиксировать как явное отклонение в **ADR-0015
     amendment** (сейчас покрыто только общим `TODO(ADR-0015 amendment)` в
     шапке файла) и в описании golden-вектора.
  В любом случае: иметь по одному golden-вектору на high-s (reject или accept —
  по решению), чтобы решение было зафиксировано байтами.

### BF-08 — Ложное заявление о запрете SIMD/relaxed-SIMD/memory64
- **Файлы:** `crates/ufc-vm-wasm/src/lib.rs:14-18`, `crates/ufc-vm-wasm/README.md:51-52`,
  корневой `Cargo.toml:44` (`wasmi = "2.0"` — default features),
  `crates/ufc-vm-wasm/src/executor.rs:42-49` (конфиг движка)
- **Промпт:** P1-03, треб. 2 («только детерминированные расширения… зафиксируй
  политику в doc»)
- **Баг:** документация утверждает, что SIMD/relaxed-SIMD/memory64 «не включены
  в сборке wasmi (feature flags)», но зависимость взята с default features и
  `Config` не вызывает `wasm_simd(false)`. Целочисленный SIMD-модуль, скорее
  всего, пройдёт валидацию — заявление о детерминизме не подкреплено кодом.
- **Фикс (один из):**
  1. `wasmi = { version = "2.0", default-features = false, features = ["..."] }`
     без `simd` + явный негативный fixture-тест (SIMD-модуль → reject);
  2. `config.wasm_simd(false)` (и relaxed-simd, если API позволяет) в
     `WasmExecutor::new`;
  3. если neither — исправить doc: честно написать, какие расширения реально
     отключены, а какие допустимы, и почему это детерминировано (фиксация
     политики — требование промпта).
  Обязательно добавить fixture-тест: wat с SIMD-инструкцией должен отвергаться
  валидатором (или приниматься одинаково wasmi и wasmtime в differential —
  тогда дополнить корпус differential).

---

## 3. Функциональные фиксы (P1 — до конца Stage-1-контура)

### BF-09 — Протухший README крейта ufc-vm-wasm
- **Файл:** `crates/ufc-vm-wasm/README.md:71` («JSON ABI / WIT | P1-07 (UFC-032), не реализовано»)
- **Противоречие:** `json_abi.rs`/`wit.rs`/`abi_codec.rs`, golden `abi.json`/`abi.wit`,
  BACKLOG UFC-032 DONE.
- **Фикс:** заменить строку таблицы на «реализовано (P1-07)» со ссылками на
  файлы и golden.

### BF-10 — `arith_overflow.wat` тестирует деление на ноль, а не overflow
- **Файлы:** `crates/ufc-vm-wasm/tests/fixtures/arith_overflow.wat:14-16`
  (`i32.div_s` на 0), тест `vm_limits.rs:277-293` (input `[0,0,0,0]`)
- **Промпт:** P1-06, треб. 4 («арифметический overflow в контракте →
  контролируемая ошибка WASM-модуля»)
- **Фикс:** заменить на реальный overflow-trap: `i32.const -2147483648`,
  `i32.const -1`, `i32.div_s` (или `i32.mul` с переполнением через memory-арифметику
  недоступна — именно `div_s MIN / -1`). Имя фикстуры оставить, добавив второй
  вариант `arith_div_zero.wat`, чтобы покрыты оба trap-пути; оба теста →
  типизированный `VmError::Invoke`, не паника.

### BF-11 — `vm_failure_receipt` обнуляет gas_used для не-OOG ошибок
- **Файл:** `crates/ufc-node/src/executor.rs:240-249`
- **Промпт:** P1-05 (детерминизм/честность gas), P1-08 (Receipt честно
  отражает исполнение)
- **Баг:** trap / лимиты / StaticWriteDenied → `gas_used: 0`, receipt
  недоотчитывает потреблённый gas (OutOFgas-путь — единственный, где gas
  записывается).
- **Фикс:** пробросить фактический расход из фрейма (`used_before_failure`,
  доступный из `HostCtx`/`gas.rs`) в `vm_failure_receipt`; fallback 0 оставить
  только если расход действительно неизмерим — с doc-комментарием. Обновить
  тест `tx_execution.rs:174-252` (call с неудачей: assert `gas_used > 0`).

### BF-12 — Embedded-нода работает на chain_id=2 (tufc1), дефолт клиента — rufc1
- **Файлы:** `config/genesis.json:2` (`chain_id: 2`), `crates/ufc-ui/src/launcher.rs:693-698`
  (`sync_node_network` молча переключает wallet+tx-builder на Testnet),
  `crates/ufc-ui/tests/embedded_regtest.rs:52-56`
- **Промпт:** P1-11 (для Stage 1 по умолчанию regtest `rufc1`), P1-13
  (профиль regtest)
- **Проблема:** защищено typed `ChainMismatch` и раскрыто в README, но это
  несогласованность двух промптов: P1-13 назван «embedded regtest», а фактическая
  цепочка — testnet-конфигурация.
- **Фикс (варианты):**
  1. Добавить `config/genesis.regtest.json` (chain_id 3, rufc1-аллокации) и
     использовать его в embedded-профиле и тестах;
  2. или явно задокументировать в `crates/ufc-ui/README.md` + BACKLOG UFC-180,
     что Stage 1 embedded-нода = fixture P0-05 (chain_id 2), и сменить дефолт
     HRP в P1-11 на соответствующий. Вариант 1 чище и ближе к тексту промптов.

### BF-13 — Web golden-скриншоты не сравниваются в CI (нет linux-хэшей)
- **Файлы:** `tools/explorer/tests/golden/screenshots.json` (только
  `platforms.win32`), `tools/explorer/scripts/screenshots.mjs:86-90`,
  CI на `ubuntu-26.04` (`.github/workflows/ci.yml:69`)
- **Промпт:** P1-15, треб. 4 («скриншоты web-роута /tx/inspect — в CI job web»)
- **Баг:** на CI-платформе нет блока `linux` → скрипт деградирует до
  структурной проверки (подпись PNG + размеры), пиксельная регрессия на
  `/tx/inspect` не работает. Раскрыто в README, но пункт приёмки фактически
  не выполнен.
- **Фикс:** сгенерировать золотые на linux (`UPDATE_WEB_SCREENSHOTS=1 npm run
  screenshots`), закоммитить блок `platforms.linux` с SHA-256. Заодно оставить
  win32 как secondary или убрать (одна каноническая платформа — проще).

### BF-14 — `docs/wcag-contrast.md` отсутствует, но на него ссылаются ✅ FIXED
- **Файлы:** `crates/ufc-ui/README.md:58`, `:181` (относительные ссылки на
  `crates/ufc-ui/docs/wcag-contrast.md` корректны)
- **Промпт:** P1-15, треб. 3 («контраст-гейт… отчёт в PR»)
- **Факт:** аудит проведён на базе `d34a21a` (2026-12-27), но отчёт был создан
  ещё в `2884412` и обновлён в `6ccdcba`: `crates/ufc-ui/docs/wcag-contrast.md`
  содержит все 29 пар × 2 темы со значениями из `design/tokens.toml`; ссылки в
  `CHANGELOG.md` и `analytics/BACKLOG.md` указывают на тот же путь.
- **Фикс:** добавлен тест `contrast_report_matches_tokens` в
  `crates/ufc-ui/tests/wcag_contrast.rs` — сверяет строки отчёта с вычисленным
  контрастом и порогами из `PAIRS`, поэтому расхождение отчёта с токенами
  ломает CI (`UI gates` + `cargo test --all`) и не может попасть в PR незамеченным.

### BF-15 — Счётчики BACKLOG неверны ✅ FIXED
- **Файл:** `analytics/BACKLOG.md:43,60` («61 DONE», фактически 62), `:783`
  («34 теста» web, фактически 42)
- **Промпт:** P1-10 (сводка по фактам), P1-99 п.10; собственный
  `analytics/stage1_dod_audit.md` (check #10 FAIL).
- **Факт:** сумма строк сводки и число табличных строк `DONE` = 62;
  пропущенная 62-я — `UFC-036` (`DONE (P1-09)`), не учтённая в итоге с
  `5d6b0e4` / `e95c735`. Web-тестов на текущем HEAD 42 в 9 файлах (на момент
  аудита 39 в 8 файлах; BF-13 добавил 3 теста в `screenshots_golden.test.ts`).
- **Фикс:** итог `61` → `62` и проза `61/182` → `62/182`, `34 теста` →
  `42 теста в 9 файлах`, добавлена «Сверка BF-15» в `BACKLOG.md`; чек #10
  `analytics/stage1_dod_audit.md` снят из FAIL в OK.

### BF-16 — Противоречие ADR-0014 ↔ wasmi-fuel ✅ FIXED
- **Файлы:** `docs/ADR/0014-gas-metering.md:40-42` против
  `crates/ufc-vm-wasm/src/gas.rs` (`consume_fuel(true)`, FUEL_PER_GAS=1)
- **Промпт:** P1-00 правило «расхождение с ADR — остановись и предложи
  amendment»; P1-05; `analytics/stage1_dod_audit.md` check #6 FAIL
- **Фикс:** принят ADR-0014 Amendment 1 (новая секция в том же файле, без
  переписывания решения задним числом; запись в `CHANGELOG.md` по
  `docs/ADR/README.md:49-50`): fuel-счётчик `wasmi 2.0.6` с `FUEL_PER_GAS = 1`,
  таблица весов host functions (`GAS_WEIGHTS_VERSION = 1`) и веса прекомпайлов
  объявлены normative-источником инструкционных весов с оговоркой
  consensus-стабильности (UFIP + activation epoch при смене версии wasmi или
  весов). Обновлены комментарии `TODO(ADR-0014 amendment)` в
  `crates/ufc-vm-wasm` и протухшие ссылки на `BLOCK_GAS_LIMIT_PLACEHOLDER = 0`
  в `analytics/ECONOMICS.md` и `ECONOMICS_RUS.md` (код ставит
  `BLOCK_GAS_LIMIT = 30_000_000`). Чек #6 `analytics/stage1_dod_audit.md`
  снят из FAIL в OK; статусы `UFC-023`/`UFC-030` не меняются.

### BF-17 — Тест-гэп: OutOfGas на границе depth limit ✅ FIXED
- **Файлы:** `crates/ufc-vm-wasm/tests/vm_limits.rs:236-250` (depth с избытком
  gas), `tests/gas_metering.rs:315-328` (gas кончается раньше depth)
- **Промпт:** P1-05, треб. 6 («где gas исчерпан… при depth limit»)
- **Фикс:** добавлены два регрессионных теста
  `out_of_gas_at_depth_limit_boundary_reverts_effects` в `tests/vm_limits.rs`
  (старт на глубине `MAX_CALL_DEPTH - 1`, бюджет 850: `storage_write` проходит,
  а упреждающее списание веса `call = 700` даёт `OutOfGas` до входа в кадр 1024)
  и `tests/gas_metering.rs` (старт на `MAX_CALL_DEPTH - 2`, подбор бюджета в
  1700..2100, чтобы EIP-150-вызов достиг кадра `MAX_CALL_DEPTH - 1` и погиб
  там от `OutOfGas`). Оба проверяют `OutOfGas`, а не `DepthLimitExceeded`, и
  полный откат буферизованной записи/логов. Консенсусный код не меняется:
  при избытке gas вызов кадра 1024 даёт `DepthLimitExceeded` → `ContractRevert`
  (см. BF-19 об отсутствии резервирования nested-call gas); BF-17 закрывает
  именно граничный сценарий исчерпания gas.

### BF-18 — Пропертест на порядок ops без дублирования ключей
- **Файл:** `crates/ufc-core/tests/state_proptest.rs:90-135`
- **Связь:** BF-01 (регрессия), также `root_depends_only_on_final_pairs`
  покрывает только storage на одном адресе.
- **Фикс:** strategy: 2-5 ops по 1-2 ключам с повторами (insert/update/delete
  перемешаны); добавить вариант для account-ops. Тест обязан падать на
  непрефиксной версии BF-01.

### BF-19 — Nested-call gas не резервируется до исполнения ✅ FIXED
- **Файл:** `crates/ufc-vm-wasm/src/host.rs:74-95`
- **Промпт:** P1-05 (списание до выполнения операции)
- **Баг:** EIP-150 вычисляет лимит вложенного фрейма, но топливо не
  резервируется; `outcome.gas_used` списывается после возврата. При
  `FUEL_PER_GAS = 1` и EIP-150-границе безопасно, но хрупко при смене конверсии.
- **Фикс:** в `crates/ufc-vm-wasm/src/gas.rs` добавлены `reserve` (авансовое
  списание `gas_to_fuel(nested_limit)` до вложенного исполнения) и `refund`
  (возврат неиспользованного остатка с ограничением зарезервированной суммой и
  начальным топливом кадра). В `host.rs::do_call` резерв снимается после
  расчёта `nested_limit`/`call_depth` и до `ctx.host.call`; после возврата
  возвращается `nested_limit - outcome.gas_used` (превышение, если хост нарушил
  контракт `CallOutcome::gas_used <= request.gas_limit`, списывается из остатка
  кадра). При `HostError::OutOfGas` резерв не возвращается —
  `gas::trap_out_of_gas` обнуляет fuel вызывающего кадра (EIP-150). Добавлен
  doc + `TODO(ADR-0014 amendment)` о consensus-чувствительности при смене
  `FUEL_PER_GAS`. При `FUEL_PER_GAS = 1` расход совпадает с прежним
  (golden-векторы не меняются); регрессионные тесты —
  `gas.rs::tests` и `tests/gas_metering.rs` (`nested_call_reserves_limit_and_refunds_unused_gas`,
  `nested_out_of_gas_burns_reserved_gas`).

---

## 4. Мелкие фиксы и документация (P2)

### BF-20 — Неверный тип ошибки при отсутствии экспорта контракта ✅ FIXED
- `crates/ufc-vm-wasm/src/executor.rs:76-79, 92-97`: отсутствие экспортов
  `invoke`/`memory` репортится как `VmError::MissingImport { module: "contract" }`.
  Это Missing **Export** (экспорт отсутствует в инстанцированном модуле, а не
  импорт в нём).
- **Фикс:** в `crates/ufc-core/src/vm_traits.rs` добавлен
  `VmError::MissingExport { name }` с `#[error("missing export: {name}")]`;
  `MissingImport { module, name }` сохранён для настоящих отсутствующих
  host-импортов. `executor.rs` (`invoke`, `memory`) и `abi.rs::memory` теперь
  возвращают `MissingExport`; reference-исполнитель wasmtime в
  `tests/differential.rs` приведён к той же семантике (отсутствующий экспорт →
  `MissingExport`, несовпадение сигнатуры → `Instantiation`), в `error_class`
  добавлен класс `MissingExport`. В `tests/vm_host_functions.rs` обновлены
  ожидания и проверен `Display` обеих ошибок. Golden-векторы и consensus-байты
  не меняются.

### BF-21 — `encode_receipt` молча усекает счётчик логов ✅ FIXED
- `crates/ufc-core/src/serialize.rs:588` — `u32::try_from(len).unwrap_or(u32::MAX)`.
  Decode-сторона ограничена `MAX_RECEIPT_LOGS`, так что недостижимо, но кодер
  должен быть fail-typed.
- **Фикс:** добавлен `SerializeError::LogCountOverflow`; хелпер
  `receipt_log_count` возвращает типизированную ошибку при переполнении
  `u32`-префикса, `encode_receipt`/`receipt_hash` стали возвращать
  `Result<_, SerializeError>` и пробрасывают её. Обновлены вызывающие тесты в
  `ufc-core/tests/{tx_types,witness_v2}.rs` и `ufc-node/tests/tx_execution.rs`;
  добавлены юнит-тесты на границу `u32::MAX`, `Display` ошибки и roundtrip на
  границе `MAX_RECEIPT_LOGS`. Golden-векторы и consensus-байты не меняются.

### BF-22 — EPOCHS_PER_YEAR / MIN_RELAY_FEE не из genesis ✅ FIXED
- `crates/ufc-core/src/economics.rs:22,28` — захардкожены с `TODO(ADR-0019
  amendment)`. Промпт P1-09 треб. 1 требовал «epochs/год из genesis fixture
  P0-05», но в `config/genesis.json` поля нет. Фикс: добавить поля
  `epochs_per_year` и `min_relay_fee_base` в genesis fixture (это
  consensus-параметр — через genesis правильнее, чем константа) и читать из
  него; либо оставить TODO, но зафиксировать отклонение в BACKLOG UFC-035.
- **Фикс:** константы `EPOCHS_PER_YEAR`/`MIN_RELAY_FEE` удалены; в `Genesis`
  добавлены `epochs_per_year: u64` и `min_relay_fee_base: u128` с канонической
  кодировкой после `tail_emission_bps`, в обе genesis-фикстуры добавлены
  значения 365 и 1; `epoch_tail_emission` и `min_fee_for_gas(gas_used, genesis)`
  читают параметры из генезиса (0 эпох → `InvalidGenesisParameter`,
  checked-арифметика без паник). Пересчитаны `EXPECTED_GENESIS_HASH`,
  `EXPECTED_REGTEST_GENESIS_HASH` и golden `serialization.json`; добавлены
  регрессионные тесты на genesis-параметры и границы. `BLOCK_GAS_LIMIT`
  остаётся константой с `TODO(ADR-0019 amendment)`; статус `UFC-035`
  (`DONE (P1-09)`) не меняется.

### BF-23 — Прямой blake3 вне хэш-трейта на consensus-пути ✅ FIXED
- `crates/ufc-core/src/serialize.rs:370-385` (txid, genesis_hash), `:598-600`
  (receipt_hash). Цель хэш-трейта P1-01 — готовность к Poseidon-амендменту;
  txid/receipt_hash выпадают из этой абстракции. Фикс: параметризовать через
  `StateHasher`/общий `Hasher`-трейт или явно задокументировать в ADR-0008
  amendment, что txid/receipt_hash остаются blake3 даже при Poseidon-SMT.
- **Фикс:** `txid`, `genesis_hash` (`serialize.rs`) и `account_key`
  (`tx_types.rs`) переведены на `<Blake3Hasher as StateHasher>::hash(...)`;
  `receipt_hash` уже делегирует в `txid`. Прямой `blake3::hash` в `ufc-core`
  остался только в `impl StateHasher for Blake3Hasher` (`state.rs`). Добавлен
  **ADR-0008 Amendment 1**: `StateHasher` — единый хэш-трейт consensus-пути;
  L1-идентификаторы (`txid`, `genesis_hash`, `receipt_hash`, `account_key`)
  остаются `Blake3Hasher` (blake3) даже при Poseidon-SMT amendment для
  rollup-пути, смена L1-хэша — UFIP + activation epoch. Регрессионный тест
  `crates/ufc-core/tests/hash_trait.rs` проверяет независимый вектор
  BLAKE3("abc") для L1-идентификаторов и границу абстракции на альтернативном
  `StateHasher`. Канонические байты, golden-векторы и статусы UFC не меняются.

### BF-24 — Мёртвая ветка `COMPARE_GAS_USED` в differential-тесте
- `crates/ufc-vm-wasm/tests/differential.rs:34-36, 1192-1198` — `const false`
  под мёртвым assert. Фикс: убрать ветку, оставить doc-комментарий о правиле
  «gas_used может расходиться» + проверку `gas_used <= gas_limit`.

### BF-25 — Протухший комментарий в ufc-launcher.rs
- `crates/ufc-ui/src/bin/ufc-launcher.rs:4` — «ufc-node в лаунчер не тянется»,
  противоречит `Cargo.toml:22` и встроенному `NodePanel`. Фикс: переписать
  комментарий.

### BF-26 — Golden `tx_builder.json` содержит мнемонику/пароль/keystore
- `crates/ufc-ui/tests/golden/tx_builder.json` (генератор `tx_builder.rs:104-167`)
  — публичный тестовый вектор "abandon…art", утечки нет, но это готовый
  «живой» keystore в истории git. Фикс (по желанию): хранить в golden только
  производные поля (адреса, txid, канонические байты), а мнемонику задавать
  в тесте из константы BIP-39-вектора.

### BF-27 — Асимметрия лимита узлов witness
- `crates/ufc-core/src/witness.rs:109-122` (`StorageProof::from_wire`) и
  `serialize.rs:679-694` (`decode_witness`) ограничивают `account_nodes` и
  `storage_nodes` ПОРЯДКУ по 4096 каждый → до 8192 суммарно, а генерация
  ограничивает сумму. Фикс: единый суммарный лимит на decode-стороне
  (`account_nodes + storage_nodes <= MAX_WITNESS_NODES`).

### BF-28 — Лимит storage per-frame вместо per-contract
- `crates/ufc-vm-wasm/src/limits.rs:8-9`, `abi.rs:25-26` — честный TODO до
  Stage 4 (RocksDB). Действие: оставить, но внести в ADR-0007 amendment (сейчас
  только TODO-комментарий), чтобы это не потерялось; тест на суммирование
  эффектов через несколько вложенных вызовов в один контракт — по мере
  доступности per-contract учёта.

### BF-29 — `consensus_version` не подключён к реальному Block
- `crates/ufc-core/src/state.rs` — `Block` не имеет поля версии; механизм
  P1-09 существует как helper + property. Это допустимый контур, но «блок
  знает свою версию» не enforced нигде. Фикс: добавить `consensus_version`
  в `BlockWire` (или задокументировать в ADR-0012 amendment, что поле
  появляется в Stage 2 вместе с DAG-блоком) и property-тест на границе эпоха
  при apply.

### BF-30 — Continuous fuzzing не начат (DoD «0 crashes за 7 дней»)
- `analytics/stage1_dod_audit.md` честно фиксирует отсутствие старта
  непрерывного прогона и даты. Действие: запустить continuous fuzz-job
  (vm_host_functions/gas_metering/abi_codec + serialize/framing), зафиксировать
  дату старта в BACKLOG UFC-037; до факта статус не помечать DONE (инвариант #29).

### BF-31 — Мёртвый fallback в TxInspect.tsx
- `tools/explorer/src/pages/TxInspect.tsx:143` — `fallback={t(...,'common.ok')}`
  недостижим (`verifySignatureInWeb()` всегда `ok:false`). Фикс: удалить ветку
  или заменить на явный недостижимый тип.

### BF-32 — Тесты tx-builder не в `launcher_ui.rs`
- Промпт P1-12 треб. 6 называет файл `launcher_ui.rs`; фактически
  `crates/ufc-ui/tests/tx_builder.rs`. Покрытие полное — только имя. Фикс: либо
  не трогать (и указать отклонение в BACKLOG UFC-179), либо перенести.

---

## 5. Порядок исполнения

1. **Немедленно (консенсусная корректность):** BF-01 (+BF-18), BF-02, BF-03,
   BF-04, BF-05 — один-два PR, каждый с golden/regression-тестами; BACKLOG
   обновить тем же коммитом (правило commit-linked). Это коды консенсусного
   пути — после фиксов перегенерировать golden только там, где байты меняются
   легитимно (BF-02 добавляет reject-путь — golden на новые ошибки).
2. **Детерминизм VM:** BF-08 (сначала fixture-тест на SIMD, потом решение),
   BF-07 (решение + golden), BF-10, BF-17, BF-19.
3. **UI/честность:** BF-06, BF-13, BF-12, BF-31 (BF-14 закрыт).
4. **Docs/процесс:** BF-09, BF-11(частично docs), BF-16, BF-22, BF-23,
   BF-25, BF-28, BF-29, BF-30.
5. **Cosmetic:** BF-20, BF-21, BF-24, BF-26, BF-27, BF-32.

Каждый фикс — отдельный PR по правилам `AGENTS.md` (fmt → clippy -D warnings →
test → doc), ID фикс-а указывать в описании PR. После пунктов 1-2 прогнать
P1-99 повторно (пункты 6, 7, 12 чек-листа) и обновить
`analytics/stage1_dod_audit.md` (FAIL #10 снят BF-15; FAIL #6 — после BF-16).
