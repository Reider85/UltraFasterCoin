# ufc-ui

Дизайн-система UltraFasterCoin: единый источник визуальных токенов и UI-слой.
`design/tokens.toml` — канонический источник; из него автоматически
генерируются `src/tokens.rs` (Rust, для egui) и `web/tokens.css` (CSS custom
properties, две темы через `[data-theme]`). См. `analytics/ARCHITECT.md` §3.14,
§15 и ADR-0013.

## Codegen

`build.rs` при каждой сборке читает `design/tokens.toml` и **перегенерирует**
оба артефакта. Файлы `src/tokens.rs` и `web/tokens.css` закоммичены и начинаются
со шапки `@generated` — править их вручную нельзя: изменения затрутся следующей
сборкой.

- Rust-артефакт: структуры/константы токенов (цвета — hex-строки, готовые к
  `egui::Color32::from_hex`), сгруппированные по секциям.
- CSS-артефакт: переменные `--ufc-<section>-<token>`; тёмная тема — по
  умолчанию (`:root, [data-theme="dark"]`), светлая — `[data-theme="light"]`.

## Как добавить токен

1. Добавьте ключ в соответствующую секцию `design/tokens.toml` (для цветов —
   сразу в обе темы `color.dark` и `color.light`, паритет проверяется тестом).
2. Запустите `cargo build -p ufc-ui` — оба артефакта обновятся.
3. Обновите golden-список `tests/golden/token_names.json` (добавьте новое имя).
4. `cargo test -p ufc-ui` — тесты паритета и golden должны быть зелёными.

## i18n

Источник строк — `i18n/en.toml`, `i18n/ru.toml`, `i18n/zh.toml` (плоские ключи
вида `screen.section.element`). `build.rs` генерирует:

- `src/i18n.rs` — `Locale`, типизированный enum `Key` и `lookup(locale, key)`;
- `web/i18n/{en,ru,zh}.json` — строки для web-SPA.

Язык по умолчанию — `en`. Паритет ключей и непустые переводы проверяются
`tests/i18n_parity.rs`; пропущенный или лишний ключ ломает CI. Ключ
`common.unavailable` обязателен: UI показывает его вместо фиктивных данных
(инвариант #29).

Как добавить строку: добавьте ключ во все три `i18n/*.toml`, запустите
`cargo build -p ufc-ui` и `cargo test -p ufc-ui`. Эталон набора ключей —
`en.toml`.

## WCAG AA gate

`tests/wcag_contrast.rs` читает `design/tokens.toml` и проверяет контраст
семантических пар для тёмной и светлой тем: обычный текст ≥ 4.5:1, крупный
текст/UI-компоненты ≥ 3:1. Запуск:

```text
cargo test -p ufc-ui --test wcag_contrast
```

Гейт входит в `cargo test --all` и CI. Пара `border` — декоративная граница:
она не входит в обязательные пары (состояние фокуса передаёт `focus-ring`).
Фактические значения контраста зафиксированы в `docs/wcag-contrast.md` и
сверяются с `design/tokens.toml` тестом `contrast_report_matches_tokens`.
axe-core гейт web-SPA (`tools/explorer`) подключён в CI после P0-14: джоб
`web` проверяет все роуты в двух темах и падает на критических нарушениях.

## egui launcher (P0-13)

Бинар `ufc-launcher` — desktop-лаунчер: навигация Home, Wallet,
New transaction, Node Dashboard, Agent Activity и Settings. Запуск:

```text
cargo run -p ufc-ui --bin ufc-launcher
```

Все стили (цвета, радиусы, размеры шрифта) берутся из сгенерированного
`src/tokens.rs`; все строки — из `i18n::lookup`. Экраны без данных показывают
`common.unavailable` и `common.stage-note`, никаких фиктивных данных нет
(инвариант #29). Настройки языка (`en`/`ru`/`zh`) и темы (`dark`/`light`)
сохраняются в несекретный TOML-файл: `UFC_LAUNCHER_CONFIG`, иначе
`~/.config/ufc/launcher.toml`, иначе `./ufc-launcher.toml`. Битый конфиг даёт
типизированную ошибку `Error::Config` и явный маркер `common.error`.

Клавиатура: `Tab`/`Shift+Tab` двигают видимый focus ring по пунктам навигации и
контролам экрана Wallet, `Enter`/`Space` активируют выбранный пункт (для полей
ввода пароля Enter/Space остаются доступны для ввода). Логика покрыта тестами
симуляции событий `egui::Context::run_ui` (`tests/launcher_ui.rs`,
`tests/wallet_client.rs`).

### Wallet-клиент (P1-11, UFC-178)

Экран Wallet работает на реальных примитивах `ufc-wallet` / `ufc-core`
(SDK-роль по ARCHITECT §9.1, без `ufc-api` и `ufc-node`):

- создание keystore: BIP-39 мнемоника генерируется `ufc_wallet::hd::generate_mnemonic`
  и показывается **один раз** с предупреждением и обязательным подтверждением
  сохранения; пароль (PBKDF2 210k, AES-256-GCM) задаётся через
  `ufc_wallet::keystore::encrypt_agent_mnemonic`;
- открытие существующего keystore по паролю (`decrypt_agent_mnemonic`);
  неверный пароль → `WalletUiError::Wallet(InvalidPassword)` и i18n-сообщение,
  не паника;
- список HD-аккаунтов `m/44'/1234'/0'/0/{i}` и их bech32-адреса; переключатель
  сетей `ufc1` / `tufc1` / `rufc1` (по умолчанию regtest, `chain_id = 3` из
  `ufc-core`) перерисовывает адреса без перезапуска;
- изоляция ключей (инв. #24): только AgentKeystore-семантика,
  `OperatorKeystore` не импортируется (`tests/key_isolation.rs`);
- секреты (инв. #15): файл keystore пишется только байтами `ufc-wallet`
  (`UFC_WALLET_KEYSTORE`, иначе `~/.config/ufc/agent-wallet.keystore`), мнемоника
  (`bip32::Mnemonic`, zeroize в `Drop`) и пароли (`zeroize`) затираются после
  операции и не попадают в конфиг, логи или `Debug` (`tests/wallet_client.rs`);
- честность (инв. #29): до запуска embedded-ноды баланс и история показывают
  `common.unavailable` + `wallet.stage-note`, никаких выдуманных сумм и
  транзакций; при работающей локальной ноде — реальные данные из state.

### Offline tx-builder (P1-12, UFC-179)

Экран `New transaction` (6-й пункт навигации) собирает и подписывает tx
офлайн на канонических байтах `ufc-core/serialize`:

- типы: `transfer`, `stake_deposit`, `stake_withdraw`, `create`, `call`;
  `blob` честно помечен `DA — Stage 8` (`common.unavailable`, инв. #29);
- `chain_id` и HRP берутся из выбранной сети (синхронизировано с экраном
  Wallet), адрес получателя/валидатора проверяется до подписи;
- nonce вводится вручную с подсказкой локального счётчика; повтор/откат nonce
  даёт явное replay-предупреждение (инв. #2; state-tracking — P1-13);
- валидация формы до подписи (битый адрес, HRP другой сети, нулевая сумма,
  code > 24 КБ, stake ниже минимума), затем `sign → verify` и экспорт
  канонических байтов (hex/файл), импорт декодирует и сверяет поля;
- подпись secp256k1 через `ufc-wallet` после разблокировки keystore паролем;
  ключ затирается при уходе с экрана, секреты не попадают в конфиг, логи и
  `Debug` (инв. #15/#24). Golden `tests/golden/tx_builder.json` фиксирует
  `txid` на стабильном наборе полей.

### Embedded regtest (P1-13, UFC-180)

Экран Node Dashboard подключает `ufc-node` как библиотеку (ARCHITECT §9.1,
`cargo tree` без циклов и без `ufc-api`): single-validator регтест работает
in-process, без сети и DAG (Stage 2/3). При старте сверяется
`EXPECTED_REGTEST_GENESIS_HASH` (`UFC_REGTEST_GENESIS_PATH` или
`config/genesis.regtest.json`, `chain_id = 3`, HRP `rufc1`, инв. #10);
отдельный regtest-fixture не подменяет testnet-генезис P0-05
(`config/genesis.json`, `EXPECTED_GENESIS_HASH`, `chain_id = 2`, `tufc1`),
поэтому дефолт клиента `Network::Regtest` (`rufc1`, P1-11) совпадает с
встроенной нодой без молчаливого переключения на Testnet. `chain_id` из
генезиса синхронизирует сеть кошелька и tx-builder, несовпадение даёт
типизированную ошибку. Для подписи транзакций клиентским HD-аккаунтом применяется явная
`dev`-аллокация регтеста отдельным блоком (`DEV_FUND_AMOUNT`, не эмиссия сети,
`TODO(ADR-0019 amendment)`), при этом балансы, receipt'ы и история берутся
только из реального state ноды. События ноды публикуются типизированным
EventBus и структурированным `tracing::info!` (не парсинг stdout).
DAG-раунды, сертификаты и комитет помечены `common.unavailable` (Stage 2/3);
при остановке показывается явное предупреждение об отсутствии персистентности
на Stage 1 (инв. #29). Сквозной цикл wallet → build → sign → submit → receipt →
баланс покрыт `tests/embedded_regtest.rs`.

### UX-доводка клиента (P1-15, UFC-182)

- **Карта экранов клиента** (egui `ufc-launcher`):

  | Экран | Данные Stage 1 | Источник |
  |---|---|---|
  | Home | навигация, обзор | `launcher.rs` |
  | Wallet | реальные BIP-39/44 + bech32, keystore | `ufc-wallet` |
  | New transaction | offline sign → verify → export/import | `ufc-core` + `ufc-wallet` |
  | Node Dashboard | in-process regtest: receipt/балансы/история | `ufc-node` (lib) |
  | Agent Activity | `unavailable` | — |
  | Settings | локаль en/ru/zh, тема dark/light | `i18n`, `tokens` |

  Web-SPA (`tools/explorer/`): `/tx/inspect` декодирует канонические байты с
  golden-паритетом Rust ↔ TS; остальные роуты — честные `unavailable` (P0-14).

- **Честная доступность по стадиям** (инвариант #29):

  | Возможность | Stage 1 | Когда появится |
  |---|---|---|
  | Keystore, HD, bech32, offline tx | доступно | — |
  | Embedded regtest, receipt/балансы | доступно | — |
  | `/tx/inspect` (декод), sign→verify офлайн | доступно | — |
  | Верификация подписи в браузере | `unavailable` | Stage 5 (UFC-097) |
  | DAG-раунды, сертификаты | `unavailable` | Stage 2/3 (UFC-039..055) |
  | Комитет, валидаторы, стейкинг | `unavailable` | Stage 3/6 (UFC-046, UFC-103) |
  | Explorer по rounds/certs/batches, agent console, faucet | `unavailable` | Stage 5 (UFC-095..098) |
  | Персистентность state/receipts (RocksDB) | `unavailable` | Stage 4 (UFC-066) |
  | Подключение к `ufc-api` | `unavailable` | Stage 5 (UFC-079..097) |

- **Единые состояния** (`src/state_view.rs`, web `components/StateView.tsx`):
  `loading` (только у реальных операций), `error` (типизированная, с retry,
  где осмысленно — конфиг и повторный старт regtest), `empty`, `unavailable`.
  Фон состояний — новый токен `surface-muted`; контраст новых пар проверен
  `tests/wcag_contrast.rs` (отчёт — `docs/wcag-contrast.md`).
- **Клавиатурный обход без мыши**: `Tab` / `Shift+Tab` проходят по пунктам
  навигации и контролам Wallet, New transaction, Node Dashboard и Settings;
  `Enter` / `Space` активируют выбранный элемент (в текстовых полях остаются
  вводом); `Esc` возвращает на Home и затирает секреты tx-builder. Видимый
  focus ring рисуется на всех интерактивах из `colors.focus_ring`. Потоки
  проверены симуляцией `egui::Context::run_ui` в `tests/{launcher_ui,
  wallet_client,tx_builder,embedded_regtest}.rs`.
- **Locale-aware форматы** (`src/format.rs`, web `src/format.ts`): группировка
  разрядов (`en/zh` — `,`, `ru` — NBSP) и UTC-дата по порядку полей локали;
  даты на Stage 1 не отображаются (хелпер для данных API Stage 2+),
  `TODO(ADR-0013 amendment)` до подключения CLDR/ICU.

### Скриншоты без GUI

`tests/launcher_screenshots.rs` прогоняет тот же UI-код через CPU-растеризатор
`dream-soft-render` (окно и GPU не нужны), проверяет детерминизм, непустоту и
непрозрачность кадра; на Linux дополнительно сверяет пиксели с закоммиченными
golden. При заданной переменной окружения записывает PNG всех 6 экранов в
двух темах:

```text
UFC_SCREENSHOT_DIR=docs/ui/screenshots cargo test -p ufc-ui --test launcher_screenshots
```

Готовые снимки (12 PNG, 6 экранов × dark/light) лежат в `docs/ui/screenshots/`;
они сгенерированы на `ubuntu-26.04` — канонической платформе, зафиксированной
в `tests/golden/screenshots.json` (`canonical_os`, `runner_image`, SHA-256
каждого PNG). Пиксельный golden-gate включается только при `UFC_UI_GOLDEN=1`
на этой платформе (в CI — шаг `Test` джоба `check (ubuntu-26.04)`); на всех
остальных ОС проверяются только детерминизм, непустота и непрозрачность кадра.
Запуск с `UFC_SCREENSHOT_DIR` на Windows/macOS создаёт локальные превью,
которые могут отличаться растеризацией текста и не подходят для обновления
goldens. Регенерация только на каноническом раннере:
`UFC_UI_UPDATE_GOLDEN=1 cargo test -p ufc-ui --test launcher_screenshots`
(перезаписывает 12 PNG и манифест); манифест не даёт случайно закоммитить
скриншоты с другой ОС (причина падения run 51821668617).
Скриншоты `/tx/inspect` (2 темы × пустая форма/декод) — в
`docs/ui/screenshots/web/` и проверяются в CI-джобе `web` (`npm run
screenshots`, `UPDATE_WEB_SCREENSHOTS=1` для регенерации; на Linux пока
выполняется структурная проверка, т.к. в `tools/explorer/tests/golden/
screenshots.json` зафиксированы только hash для `win32`).

### Ограничения a11y

`accesskit` включён в сборку `eframe`, но доступность egui ограничена между
платформами. Интерактивный запуск на Linux и аудит скринридером остаются за
человеком; roadmap-fallback — Tauri+Web через ADR-0013 amendment (как в
Strangecoin). Контраст токенов уже проверен WCAG AA gate (P0-12).
