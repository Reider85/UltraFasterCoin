//! Locale-aware форматирование чисел и дат клиента (P1-15, UFC-182).
//!
//! Чистые детерминированные функции без внешних crates: web-SPA использует
//! `Intl.NumberFormat`/`Intl.DateTimeFormat`, desktop-лаунчер — этот модуль.
//! TODO(ADR-0013 amendment): разделители и порядок полей даты зафиксированы
//! локально для en/ru/zh до подключения CLDR/ICU в Stage 5. Даты на Stage 1
//! нигде не отображаются — хелпер подготовлен для реальных данных API (Stage 2+),
//! без выдуманных временных меток (инвариант #29).

use crate::i18n::Locale;

/// Разделитель групп разрядов для локали.
const fn group_separator(locale: Locale) -> &'static str {
    match locale {
        Locale::En | Locale::Zh => ",",
        Locale::Ru => "\u{00A0}",
    }
}

/// Форматирует беззнаковое целое с группировкой по 3 разряда.
pub fn format_integer(value: u128, locale: Locale) -> String {
    let digits = value.to_string();
    let separator = group_separator(locale);
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push_str(separator);
        }
        out.push(ch);
    }
    out
}

/// Разлагает unix-секунды на (год, месяц, день) по UTC (Howard Hinnant,
/// без платформозависимого времени и внешних crates).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

/// Форматирует unix-время (секунды, UTC) в локальном порядке полей.
/// Возвращает `None` при переполнении входного значения.
pub fn format_date(unix_secs: u64, locale: Locale) -> Option<String> {
    let secs = i64::try_from(unix_secs).ok()?;
    let days = secs.div_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    Some(match locale {
        Locale::En => format!("{month:02}/{day:02}/{year:04}"),
        Locale::Ru => format!("{day:02}.{month:02}.{year:04}"),
        Locale::Zh => format!("{year:04}-{month:02}-{day:02}"),
    })
}
