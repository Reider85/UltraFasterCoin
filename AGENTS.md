# AGENTS.md — UltraFasterCoin

## Контекст

Источники фактов: `analytics/ARCHITECT.md`, `analytics/ROADMAP.md`, `analytics/BACKLOG.md`.

- Не читать их целиком на каждый шаг: открывать только нужные секции (`rg` по ID задачи/инварианту). Полное чтение — только для архитектурных задач и аудита.
- Промпты: `analytics/prompt-stage0.md`, `analytics/prompt-stage1.md`; багфиксы — `analytics/BUGFIXES-stage1.md`. Имя файла из задачи проверять (`Test-Path`/`glob`), не угадывать путь.
- `README.md` закрыт P0-09 (UFC-020), но источником фактов остаются ARCHITECT/ROADMAP/BACKLOG.

Stage 0 исполняется промптами P0-01..P0-99: один промпт = один коммит; статус в `analytics/BACKLOG.md` меняется тем же коммитом (`DONE (P0-XX)`). Сообщения коммитов: `feat(core): ... (UFC-006, UFC-007)`.

## Команды и toolchain

- Toolchain закреплён в `rust-toolchain.toml` (`1.97.1`). На этой Windows-машине обычный `cargo` выбирает MSVC и падает на линковке; рабочий GNU-блок выставить один раз за сессию:

  ```powershell
  $env:RUSTUP_HOME = 'C:\rustup'
  $env:CARGO_HOME = 'C:\cargo'
  $env:CARGO_TARGET_DIR = 'C:\ufc-target'
  $env:PATH = 'C:\cargo\bin;C:\msys64\mingw64\bin;' + $env:PATH
  ```

  Далее все `cargo ...` выполнять как `cargo +1.97.1-x86_64-pc-windows-gnu ...`.
- Не менять `RUSTUP_HOME` / `CARGO_HOME` / `CARGO_TARGET_DIR` / `RUSTFLAGS` между запусками: смена вызывает полную пересборку workspace на 5–10 минут. Не подбирать toolchain заново (`--sysroot`, `gccwrap`, разные `C:\tools\*`, `+stable`): если блок не сработал — сообщить об ошибке.
- Итерации: `cargo fmt --check` + точечный тест изменённого крейта (`cargo test -p <crate> --test <name>`). Полный CI — один раз перед коммитом: `fmt --check` → `clippy --all-targets -- -D warnings` → `test --all` → `$env:RUSTDOCFLAGS = '-D warnings'; cargo doc --no-deps`.
- `cargo test --all` может идти >10 минут: запускать один раз, вывод перенаправлять в лог и смотреть сводку (`Select-String`), не перезапускать после каждой правки.
- Воркспейс-линты `unwrap_used`, `expect_used`, `print_stdout`, `print_stderr` = warn; `-D warnings` превращает их в ошибки. В integration-тестах: `#![allow(clippy::unwrap_used, clippy::expect_used)]`, в lib — `#![cfg_attr(test, allow(...))]`.
- Логирование только через `tracing`; единственная точка инициализации — `ufc_node::init_tracing` (`RUST_LOG`, `UFC_LOG_FORMAT=json`). `println!/eprintln!` в коде запрещены.
- UI/web-гейты — только при изменениях в `crates/ufc-ui` или `tools/explorer`: `cargo test -p ufc-ui --test i18n_parity --test wcag_contrast`, `npm --prefix tools/explorer run build`, `npm --prefix tools/explorer test`, `npm --prefix tools/explorer run axe`, `npm --prefix tools/explorer run screenshots` (Node 22: `C:\tools\node22b\node-v22.24.0-win-x64`).

## Границы крейтов

`ufc-core` (0 I/O) → `ufc-net`/`ufc-storage`/`ufc-wallet` → `ufc-node` (lib + bin) → `ufc-api`. Направление строго по ARCHITECT §9.1; `ufc-node` не должен зависеть от `ufc-api` (иначе цикл). Consensus-байты — только `ufc_core::serialize`; `serde_json` — только config/api/explorer и тесты.

## Тесты и фикстуры

- Точечно: `cargo test -p ufc-core --test golden_vectors`, `--test serialize_proptest` (10k cases), `cargo test -p ufc-wallet --test wallet_keystore` (~13 с из-за PBKDF2 210k), `cargo test -p ufc-net --test framing`, `cargo test -p ufc-node --test genesis`.
- Golden-фикстуры в `crates/{ufc-core,ufc-wallet,ufc-net}/tests/golden/*.json`: ломаются при изменении кодировки, HD-деривации или кадра — это их назначение, не перегенерировать без причины.
- `config/genesis.json` → `ufc_node::genesis` (`EXPECTED_GENESIS_HASH`, `chain_id=2`) и `config/genesis.regtest.json` → embedded-нода (`EXPECTED_REGTEST_GENESIS_HASH`, `chain_id=3`); обе константы захардкожены в `ufc-core/src/lib.rs`. Узел сверяет хэш при старте: запускать из корня или задать `UFC_GENESIS_PATH` / `UFC_REGTEST_GENESIS_PATH`.
- Инвариант #24: `OperatorKeystore` и `AgentKeystore` — разные типы; compile-fail doctest в `ufc-wallet/src/keystore.rs` запрещает передачу операторского ключа в agent-функции.

## Fuzz

`fuzz/` — отдельный workspace (свой `[workspace]`, свой `Cargo.lock`), не member корневого. Из `fuzz/`: `cargo +nightly fuzz build`, smoke `cargo +nightly fuzz run <serialize_roundtrip|framing_decode> -- -max_total_time=60`.

На Windows libFuzzer падает с `STATUS_DLL_NOT_FOUND`, если в PATH нет sanitizer-DLL из VS Build Tools: `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64`. DLL из `LLVM\...\lib\windows` даёт `STATUS_ENTRYPOINT_NOT_FOUND` — использовать путь MSVC.

## Процесс и инварианты

- Honesty (#29): незавершённое — typed-stub `Error::NotImplemented { feature, issue }`, никаких фейковых данных; в UI — явный `unavailable`.
- Не задавать `question`, если ответ есть в коде/документации: выбрать консервативный вариант и зафиксировать допущение. Вопрос — только при реальной развилке, одним сообщением.
- Не останавливаться на промежуточном отчёте: довести задачу до проверки и коммита.
- ADR-0006/0009/0012 уже приняты в `docs/ADR/` — не пересоздавать. UI-фундамент P0-11..14 не закрывает UFC-095..098.
- `deny.toml` есть, но cargo-deny в CI не подключён. CI fuzz-job — build-only с `continue-on-error`.
