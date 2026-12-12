//! `ufc-node` — сборка узла UltraFasterCoin.
//!
//! Соединяет `ufc-core`, `ufc-net`, `ufc-storage`, `ufc-wallet` в единый
//! процесс; здесь живут runtime, EventBus и конфигурация.
//! См. ARCHITECT.md §3, §9.1. Публичные интерфейсы узла потребляют `ufc-api`.

#![forbid(unsafe_code)]

pub mod error;
