//! Единые компоненты состояний клиента из design system (P1-15, UFC-182).
//!
//! `Loading` показывается только у реальных операций, `Error` — типизированная
//! ошибка с retry там, где он осмыслен, `Empty` — отсутствие данных,
//! `Unavailable` — честный маркер недоступной функциональности (инвариант #29).
//! Все цвета берутся из [`crate::tokens`], все строки — из [`crate::i18n`].

use egui::{CornerRadius, Frame, Margin, Stroke, Ui};

use crate::i18n::{lookup, Key, Locale};
use crate::launcher::token_color;
use crate::tokens::{self, ColorTokens};

/// Вид состояния экрана или панели.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateKind {
    /// Ожидание реальной операции (без фиктивных индикаторов).
    Loading,
    /// Типизированная ошибка; `retry` — доступно ли повторить действие.
    Error {
        /// Показывать ли кнопку `common.retry`.
        retry: bool,
    },
    /// Нет данных для отображения.
    Empty,
    /// Функциональность появится в следующей стадии (инвариант #29).
    Unavailable,
}

impl StateKind {
    /// Ключ i18n основного сообщения состояния.
    pub const fn message_key(self) -> Key {
        match self {
            Self::Loading => Key::CommonLoading,
            Self::Error { .. } => Key::CommonError,
            Self::Empty => Key::CommonEmpty,
            Self::Unavailable => Key::CommonUnavailable,
        }
    }

    /// Семантический акцент состояния из токенов темы.
    pub const fn accent(self, colors: ColorTokens) -> &'static str {
        match self {
            Self::Loading => colors.primary,
            Self::Error { .. } => colors.error,
            Self::Empty => colors.text_secondary,
            Self::Unavailable => colors.warn,
        }
    }
}

/// Отрисовывает единый блок состояния. Возвращает `true`, если нажат `retry`.
pub fn draw_state(
    ui: &mut Ui,
    locale: Locale,
    colors: ColorTokens,
    kind: StateKind,
    detail: Option<Key>,
    focus_retry: bool,
) -> bool {
    let accent = token_color(kind.accent(colors));
    let surface = token_color(colors.surface_muted);
    let radius = CornerRadius::same(u8::try_from(tokens::radius::SM).unwrap_or(u8::MAX));
    let margin = Margin::same(i8::try_from(tokens::spacing::SM).unwrap_or(i8::MAX));
    let mut retry_clicked = false;
    Frame::new()
        .fill(surface)
        .stroke(Stroke::new(1.0, accent))
        .corner_radius(radius)
        .inner_margin(margin)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(accent, lookup(locale, kind.message_key()));
                if let Some(key) = detail {
                    ui.label(lookup(locale, key));
                }
            });
            if matches!(kind, StateKind::Error { retry: true }) {
                let response = ui.button(lookup(locale, Key::CommonRetry));
                if focus_retry {
                    crate::launcher::paint_focus(colors, ui, &response);
                }
                if response.clicked() {
                    retry_clicked = true;
                }
            }
        });
    retry_clicked
}
