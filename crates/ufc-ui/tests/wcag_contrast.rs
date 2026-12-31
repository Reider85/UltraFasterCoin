#![allow(clippy::unwrap_used, clippy::expect_used)]

//! WCAG AA gate контраста дизайн-токенов UFC (инвариант #28, P0-12).
//!
//! Читает `design/tokens.toml`, считает contrast ratio семантических пар для
//! тёмной и светлой тем и падает, если обычный текст < 4.5:1, а крупный
//! текст/UI-компоненты < 3:1. Пара `border` — декоративная граница: она не
//! входит в обязательные пары (состояние фокуса передаёт `focus-ring`).

use std::collections::BTreeMap;
use std::fs;

use serde::Deserialize;

const NORMAL_TEXT: f64 = 4.5;
const COMPONENT: f64 = 3.0;

#[derive(Debug, Deserialize)]
struct TokensFile {
    color: ColorSection,
}

#[derive(Debug, Deserialize)]
struct ColorSection {
    dark: BTreeMap<String, String>,
    light: BTreeMap<String, String>,
}

struct Pair {
    fg: &'static str,
    bg: &'static str,
    min: f64,
}

const PAIRS: &[Pair] = &[
    Pair {
        fg: "text-primary",
        bg: "bg",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "text-primary",
        bg: "surface",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "text-primary",
        bg: "surface-muted",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "text-secondary",
        bg: "bg",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "text-secondary",
        bg: "surface",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "text-secondary",
        bg: "surface-muted",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "primary",
        bg: "bg",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "primary",
        bg: "surface",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "error",
        bg: "bg",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "error",
        bg: "surface",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "error",
        bg: "surface-muted",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "warn",
        bg: "bg",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "warn",
        bg: "surface",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "warn",
        bg: "surface-muted",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "success",
        bg: "bg",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "success",
        bg: "surface",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "success",
        bg: "surface-muted",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "bg",
        bg: "primary",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "bg",
        bg: "secondary",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "bg",
        bg: "error",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "bg",
        bg: "warn",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "bg",
        bg: "success",
        min: NORMAL_TEXT,
    },
    Pair {
        fg: "focus-ring",
        bg: "bg",
        min: COMPONENT,
    },
    Pair {
        fg: "focus-ring",
        bg: "surface",
        min: COMPONENT,
    },
    Pair {
        fg: "focus-ring",
        bg: "surface-muted",
        min: COMPONENT,
    },
    Pair {
        fg: "secondary",
        bg: "bg",
        min: COMPONENT,
    },
    Pair {
        fg: "secondary",
        bg: "surface",
        min: COMPONENT,
    },
    Pair {
        fg: "accent",
        bg: "bg",
        min: COMPONENT,
    },
    Pair {
        fg: "accent",
        bg: "surface",
        min: COMPONENT,
    },
];

fn tokens() -> TokensFile {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/design/tokens.toml");
    let raw = fs::read_to_string(path).expect("tokens.toml must be readable");
    toml::from_str(&raw).expect("tokens.toml must be valid TOML")
}

fn parse_hex(hex: &str) -> (f64, f64, f64) {
    let hex = hex
        .strip_prefix('#')
        .expect("цвет должен быть в формате #rrggbb");
    assert_eq!(hex.len(), 6, "ожидается #rrggbb, получено `{hex}`");
    let channel = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&hex[range], 16).expect("hex-канал") as f64 / 255.0
    };
    (channel(0..2), channel(2..4), channel(4..6))
}

fn linearize(channel: f64) -> f64 {
    if channel <= 0.039_28 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(hex: &str) -> f64 {
    let (red, green, blue) = parse_hex(hex);
    0.2126 * linearize(red) + 0.7152 * linearize(green) + 0.0722 * linearize(blue)
}

fn contrast(foreground: &str, background: &str) -> f64 {
    let foreground = luminance(foreground);
    let background = luminance(background);
    let (high, low) = if foreground > background {
        (foreground, background)
    } else {
        (background, foreground)
    };
    (high + 0.05) / (low + 0.05)
}

#[test]
fn token_pairs_meet_wcag_aa() {
    let tokens = tokens();
    let themes = [("dark", &tokens.color.dark), ("light", &tokens.color.light)];

    for (theme, colors) in themes {
        for pair in PAIRS {
            let fg = colors
                .get(pair.fg)
                .unwrap_or_else(|| panic!("{theme}: нет токена `{}`", pair.fg));
            let bg = colors
                .get(pair.bg)
                .unwrap_or_else(|| panic!("{theme}: нет токена `{}`", pair.bg));
            let ratio = contrast(fg, bg);
            assert!(
                ratio >= pair.min,
                "{theme}: {} / {} = {ratio:.2}:1 < {}:1",
                pair.fg,
                pair.bg,
                pair.min
            );
        }
    }
}

/// Таблица отчёта `docs/wcag-contrast.md` должна совпадать с фактическими
/// значениями из `design/tokens.toml` и набором пар из `PAIRS` (P1-15, BF-14).
#[test]
fn contrast_report_matches_tokens() {
    let report_path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/wcag-contrast.md");
    let report = fs::read_to_string(report_path).expect("wcag-contrast.md must be readable");
    let rows: Vec<&str> = report
        .lines()
        .filter(|line| line.starts_with("| ") && line.contains(" | PASS |"))
        .collect();
    assert_eq!(
        rows.len(),
        PAIRS.len(),
        "отчёт должен содержать все {} пар из PAIRS",
        PAIRS.len()
    );

    let tokens = tokens();
    for (pair, row) in PAIRS.iter().zip(rows) {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let expected_pair = format!("{} / {}", pair.fg, pair.bg);
        assert_eq!(
            cells[1], expected_pair,
            "порядок пар в отчёте должен совпадать с PAIRS"
        );
        assert_eq!(
            cells[2],
            format!("{:.1}", pair.min),
            "порог для `{expected_pair}`"
        );

        for (theme, colors, cell) in [
            ("dark", &tokens.color.dark, cells[3]),
            ("light", &tokens.color.light, cells[4]),
        ] {
            let fg = colors
                .get(pair.fg)
                .unwrap_or_else(|| panic!("{theme}: нет токена `{}`", pair.fg));
            let bg = colors
                .get(pair.bg)
                .unwrap_or_else(|| panic!("{theme}: нет токена `{}`", pair.bg));
            let ratio = contrast(fg, bg);
            let reported: f64 = cell.parse().unwrap_or_else(|_| {
                panic!("{theme}: `{expected_pair}` — нечисловое значение `{cell}`")
            });
            assert!(
                (reported - ratio).abs() < 0.005,
                "{theme}: {expected_pair} в отчёте {reported:.2}:1, фактически {ratio:.2}:1"
            );
        }
        assert_eq!(cells[5], "PASS", "статус `{expected_pair}`");
    }
}
