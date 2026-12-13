#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Паритет дизайн-токенов UFC (UFC-174): `design/tokens.toml` ↔ `src/tokens.rs`
//! ↔ `web/tokens.css` + golden-список имён. Любое расхождение ломает тест — это и
//! есть цель: единственный источник токенов не должен теряться при генерации.

use std::collections::BTreeMap;
use std::fs;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct TokensFile {
    color: ColorSection,
    spacing: BTreeMap<String, u32>,
    typography: Typography,
    radius: BTreeMap<String, u32>,
    shadow: BTreeMap<String, String>,
    motion: BTreeMap<String, u32>,
}

#[derive(Debug, Deserialize)]
struct ColorSection {
    dark: BTreeMap<String, String>,
    light: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct Typography {
    #[serde(rename = "font-family")]
    font_family: String,
    sizes: BTreeMap<String, u32>,
    weights: BTreeMap<String, u32>,
    #[serde(rename = "line-height")]
    line_height: BTreeMap<String, f32>,
}

#[derive(Debug, Deserialize)]
struct Golden {
    version: u32,
    tokens: Vec<String>,
}

fn tokens_toml() -> TokensFile {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/design/tokens.toml");
    let raw = fs::read_to_string(path).expect("tokens.toml must be readable");
    toml::from_str(&raw).expect("tokens.toml must be valid TOML")
}

fn expected_paths(tokens: &TokensFile) -> Vec<String> {
    let mut paths = Vec::new();
    for key in tokens.color.dark.keys() {
        paths.push(format!("color.{key}"));
    }
    for key in tokens.spacing.keys() {
        paths.push(format!("spacing.{key}"));
    }
    paths.push("typography.font-family".to_string());
    for key in tokens.typography.sizes.keys() {
        paths.push(format!("typography.sizes.{key}"));
    }
    for key in tokens.typography.weights.keys() {
        paths.push(format!("typography.weights.{key}"));
    }
    for key in tokens.typography.line_height.keys() {
        paths.push(format!("typography.line-height.{key}"));
    }
    for key in tokens.radius.keys() {
        paths.push(format!("radius.{key}"));
    }
    for key in tokens.shadow.keys() {
        paths.push(format!("shadow.{key}"));
    }
    for key in tokens.motion.keys() {
        paths.push(format!("motion.{key}"));
    }
    paths.sort();
    paths
}

fn generated_paths() -> Vec<String> {
    ufc_ui::tokens::TOKEN_PATHS
        .iter()
        .map(|path| (*path).to_string())
        .collect()
}

#[test]
fn color_themes_have_matching_keys() {
    let tokens = tokens_toml();
    let dark: Vec<&String> = tokens.color.dark.keys().collect();
    let light: Vec<&String> = tokens.color.light.keys().collect();
    assert_eq!(
        dark, light,
        "color.dark и color.light должны иметь паритет ключей"
    );
}

#[test]
fn typography_font_family_is_set() {
    let tokens = tokens_toml();
    assert!(
        !tokens.typography.font_family.trim().is_empty(),
        "typography.font-family не должен быть пустым"
    );
}

#[test]
fn rust_tokens_match_toml() {
    let tokens = tokens_toml();
    assert_eq!(generated_paths(), expected_paths(&tokens));
}

#[test]
fn css_contains_every_token() {
    let tokens = tokens_toml();
    let css_path = concat!(env!("CARGO_MANIFEST_DIR"), "/web/tokens.css");
    let css = fs::read_to_string(css_path).expect("tokens.css must be readable");
    assert!(
        css.starts_with("/* @generated"),
        "tokens.css должен быть сгенерирован"
    );

    for path in expected_paths(&tokens) {
        let slug = path.replace('.', "-");
        let var = format!("--ufc-{slug}");
        assert!(
            css.contains(&var),
            "в tokens.css нет токена `{path}` (`{var}`)"
        );
    }
}

#[test]
fn rust_artifact_is_generated() {
    let source_path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/tokens.rs");
    let source = fs::read_to_string(source_path).expect("tokens.rs must be readable");
    assert!(
        source.starts_with("// @generated"),
        "tokens.rs должен быть сгенерирован"
    );
}

#[test]
fn token_names_match_golden() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/token_names.json");
    let raw = fs::read_to_string(path).expect("golden token_names.json must be readable");
    let golden: Golden = serde_json::from_str(&raw).expect("golden must be valid JSON");

    assert_eq!(golden.version, 1);
    assert_eq!(
        golden.tokens,
        generated_paths(),
        "список токенов изменился — обновите tests/golden/token_names.json после намеренного изменения"
    );
}
