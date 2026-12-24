#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Locale-aware форматирование чисел и дат (P1-15, UFC-182).

use ufc_ui::format::{format_date, format_integer};
use ufc_ui::i18n::Locale;

#[test]
fn integers_use_locale_grouping() {
    assert_eq!(format_integer(0, Locale::En), "0");
    assert_eq!(format_integer(42, Locale::En), "42");
    assert_eq!(format_integer(1_234, Locale::En), "1,234");
    assert_eq!(format_integer(1_000_000, Locale::En), "1,000,000");
    assert_eq!(format_integer(1_234, Locale::Zh), "1,234");
    assert_eq!(format_integer(1_234, Locale::Ru), "1\u{00A0}234");
    assert_eq!(
        format_integer(u128::MAX, Locale::En).matches(',').count(),
        12
    );
}

#[test]
fn dates_use_locale_field_order_without_wall_clock() {
    assert_eq!(format_date(0, Locale::En).as_deref(), Some("01/01/1970"));
    assert_eq!(format_date(0, Locale::Ru).as_deref(), Some("01.01.1970"));
    assert_eq!(format_date(0, Locale::Zh).as_deref(), Some("1970-01-01"));
    assert_eq!(format_date(u64::MAX, Locale::En), None);
}
