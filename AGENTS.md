# AGENTS.md — UltraFasterCoin

Перед задачей прочитать целиком `analytics/ARCHITECT.md`, `ROADMAP.md`, `BACKLOG.md` и `analytics/prompt-stage0.md` §4 (P0-00). `README.md` закрыт P0-09 (UFC-020), но источником фактов остаются ARCHITECT/ROADMAP/BACKLOG.

Stage 0 исполняется промптами P0-01..P0-99: один промпт = один коммит; статус в `analytics/BACKLOG.md` меняется тем же коммитом (`DONE (P0-XX)`). Сообщения коммитов: `feat(core): ... (UFC-006, UFC-007)`.

## Команды и toolchain

- Toolchain закреплён в `rust-toolchain.toml` (`1.97.1`); проверки запускать без `+stable` — rustup всё равно переопределяет.
- Порядок CI: `cargo fmt --check` → `cargo clippy --all-targets -- -D warnings` → `cargo test --all` → `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`.
- Воркспейс-линты `unwrap_used`, `expect_used`, `print_stdout`, `print_stderr` = warn; `-D warnings` превращает их в ошибки. В integration-тестах: `#![allow(clippy::unwrap_used, clippy::expect_used)]`, в lib — `#![cfg_attr(test, allow(...))]`.
- Логирование только через `tracing`; единственная точка инициализации — `ufc_node::init_tracing` (`RUST_LOG`, `UFC_LOG_FORMAT=json`). `println!/eprintln!` в коде запрещены.

## Границы крейтов

`ufc-core` (0 I/O) → `ufc-net`/`ufc-storage`/`ufc-wallet` → `ufc-node` (lib + bin) → `ufc-api`. Направление строго по ARCHITECT §9.1; `ufc-node` не должен зависеть от `ufc-api` (иначе цикл). Consensus-байты — только `ufc_core::serialize`; `serde_json` — только config/api/explorer и тесты.

## Тесты и фикстуры

- Точечно: `cargo test -p ufc-core --test golden_vectors`, `--test serialize_proptest` (10k cases), `cargo test -p ufc-wallet --test wallet_keystore` (~13 с из-за PBKDF2 210k), `cargo test -p ufc-net --test framing`, `cargo test -p ufc-node --test genesis`.
- Golden-фикстуры в `crates/{ufc-core,ufc-wallet,ufc-net}/tests/golden/*.json`: ломаются при изменении кодировки, HD-деривации или кадра — это их назначение, не перегенерировать без причины.
- `config/genesis.json` → `ufc_node::genesis`; `EXPECTED_GENESIS_HASH` захардкожен в `ufc-core/src/lib.rs`. Узел сверяет хэш при старте: запускать из корня или задать `UFC_GENESIS_PATH`.
- Инвариант #24: `OperatorKeystore` и `AgentKeystore` — разные типы; compile-fail doctest в `ufc-wallet/src/keystore.rs` запрещает передачу операторского ключа в agent-функции.

## Fuzz

`fuzz/` — отдельный workspace (свой `[workspace]`, свой `Cargo.lock`), не member корневого. Из `fuzz/`: `cargo +nightly fuzz build`, smoke `cargo +nightly fuzz run <serialize_roundtrip|framing_decode> -- -max_total_time=60`.

На Windows libFuzzer падает с `STATUS_DLL_NOT_FOUND`, если в PATH нет sanitizer-DLL из VS Build Tools: `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64`. DLL из `LLVM\...\lib\windows` даёт `STATUS_ENTRYPOINT_NOT_FOUND` — использовать путь MSVC.

## Инварианты процесса

- Honesty (#29): незавершённое — typed-stub `Error::NotImplemented { feature, issue }`, никаких фейковых данных; в UI — явный `unavailable`.
- ADR-0006/0009/0012 уже приняты в `docs/ADR/` — не пересоздавать. UI-фундамент P0-11..14 не закрывает UFC-095..098.
- `deny.toml` есть, но cargo-deny в CI не подключён. CI fuzz-job — build-only с `continue-on-error`.
