//! `ufc-node` — сборка узла UltraFasterCoin.
//!
//! Соединяет `ufc-core`, `ufc-net`, `ufc-storage`, `ufc-wallet` в единый
//! процесс; здесь живут runtime, EventBus и конфигурация.
//! См. ARCHITECT.md §3, §9.1. Публичные интерфейсы узла потребляют `ufc-api`.

#![forbid(unsafe_code)]

use tracing_subscriber::EnvFilter;

pub mod error;
pub mod executor;
pub mod genesis;
pub mod regtest;

/// Единая точка инициализации structured logging (инвариант: без `println!`).
///
/// `RUST_LOG` задаёт `EnvFilter` (по умолчанию `info`), `UFC_LOG_FORMAT=json`
/// включает JSON-формат. Вызывается один раз при старте процесса.
pub fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    if std::env::var("UFC_LOG_FORMAT").as_deref() == Ok("json") {
        tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .init();
    } else {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    }
}
