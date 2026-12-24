//! `ufc-ui` — дизайн-система UltraFasterCoin.
//!
//! Единый источник визуальных токенов: `design/tokens.toml` автоматически
//! порождает [`tokens`] (Rust, для egui) и `web/tokens.css` (CSS custom
//! properties). UI-код обязан брать цвета, отступы и типографику только из
//! [`tokens`] — хардкод значений вне токенов запрещён. См. `analytics/ARCHITECT.md`
//! §3.14, §15 и ADR-0013.
//!
//! Строки интерфейса — [`i18n`]: `i18n/{en,ru,zh}.toml` порождает `src/i18n.rs`
//! и `web/i18n/{locale}.json`; паритет ключей en/ru/zh — CI-gate. Контраст
//! токенов проверяется WCAG AA тестом `tests/wcag_contrast.rs`.
//!
//! SDK-роль по ARCHITECT §9.1: `ufc-ui` зависит от публичных API `ufc-core`,
//! `ufc-wallet` и `ufc-node` как библиотеки (wallet-клиент в [`wallet`],
//! offline tx-builder в [`tx_builder`], embedded regtest в [`node_dashboard`]),
//! не тянет `ufc-api`. Web-SPA — на P0-14 (`tools/explorer`).

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod error;
pub mod format;
pub mod i18n;
pub mod launcher;
pub mod node_dashboard;
pub mod state_view;
pub mod tokens;
pub mod tx_builder;
pub mod wallet;
