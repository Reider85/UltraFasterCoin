//! `ufc-ui` — дизайн-система UltraFasterCoin.
//!
//! Единый источник визуальных токенов: `design/tokens.toml` автоматически
//! порождает [`tokens`] (Rust, для egui) и `web/tokens.css` (CSS custom
//! properties). UI-код обязан брать цвета, отступы и типографику только из
//! [`tokens`] — хардкод значений вне токенов запрещён. См. `analytics/ARCHITECT.md`
//! §3.14, §15 и ADR-0013.
//!
//! Крейт пока standalone: зависит только от публичных типов и не тянет `ufc-api`.
//! egui-компоненты и launcher подключаются на P0-13, web-SPA — на P0-14.

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod error;
pub mod tokens;
