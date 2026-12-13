//! Codegen дизайн-токенов UFC: `design/tokens.toml` → `src/tokens.rs` + `web/tokens.css`.
//!
//! Запускается Cargo перед компиляцией крейта. Оба артефакта закоммичены и имеют
//! шапку `@generated`; запись выполняется только при изменении контента, чтобы не
//! провоцировать бесконечную пересборку.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use serde::Deserialize;

/// Cargo build-script директивы пишутся в stdout — это протокол Cargo, а не
/// логирование (поэтому узкий `allow`, а не глобальное отключение линта).
#[allow(clippy::print_stdout)]
fn emit_cargo_directive(directive: &str) {
    println!("cargo:{directive}");
}

fn main() -> Result<(), Box<dyn Error>> {
    emit_cargo_directive("rerun-if-changed=design/tokens.toml");
    emit_cargo_directive("rerun-if-changed=build.rs");

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")?;
    let manifest_dir = Path::new(&manifest_dir);

    let raw = fs::read_to_string(manifest_dir.join("design/tokens.toml"))?;
    let tokens: TokensFile = toml::from_str(&raw)?;

    let rust = render_rust(&tokens)?;
    let css = render_css(&tokens);

    write_if_changed(&manifest_dir.join("src/tokens.rs"), &rust)?;
    write_if_changed(&manifest_dir.join("web/tokens.css"), &css)?;
    Ok(())
}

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

fn render_rust(tokens: &TokensFile) -> Result<String, Box<dyn Error>> {
    let color_keys: Vec<&String> = tokens.color.dark.keys().collect();
    let light_keys: Vec<&String> = tokens.color.light.keys().collect();
    if color_keys != light_keys {
        return Err(format!(
            "color.dark и color.light должны иметь одинаковые ключи: {color_keys:?} vs {light_keys:?}"
        )
        .into());
    }

    let mut out = String::new();
    out.push_str("// @generated from design/tokens.toml by build.rs; do not edit by hand.\n");
    out.push_str(
        "//! Сгенерированные дизайн-токены UFC (egui/Rust). Источник — design/tokens.toml.\n\n",
    );

    out.push_str(
        "/// Цветовые токены темы.\n#[derive(Debug, Clone, Copy)]\npub struct ColorTokens {\n",
    );
    for key in &color_keys {
        let name = snake(key);
        out.push_str(&format!(
            "    /// Цвет `{key}`.\n    pub {name}: &'static str,\n"
        ));
    }
    out.push_str("}\n\n");

    out.push_str("/// Тёмная тема (основная, консоль валидатора).\npub const DARK: ColorTokens = ColorTokens {\n");
    for key in &color_keys {
        let name = snake(key);
        let value = &tokens.color.dark[*key];
        out.push_str(&format!("    {name}: \"{value}\",\n"));
    }
    out.push_str("};\n\n");

    out.push_str("/// Светлая тема (вторичная).\npub const LIGHT: ColorTokens = ColorTokens {\n");
    for key in &color_keys {
        let name = snake(key);
        let value = &tokens.color.light[*key];
        out.push_str(&format!("    {name}: \"{value}\",\n"));
    }
    out.push_str("};\n\n");

    out.push_str("/// Отступы (базовая сетка 4px), px.\npub mod spacing {\n");
    for (key, value) in &tokens.spacing {
        let name = upper(key);
        out.push_str(&format!(
            "    /// `{key}`.\n    pub const {name}: u32 = {value};\n"
        ));
    }
    out.push_str("}\n\n");

    out.push_str("/// Типографика.\npub mod typography {\n");
    let family = &tokens.typography.font_family;
    out.push_str(&format!(
        "    /// Семейство шрифтов.\n    pub const FONT_FAMILY: &str = \"{family}\";\n\n"
    ));
    out.push_str("    /// Размеры шрифта, px.\n    pub mod sizes {\n");
    for (key, value) in &tokens.typography.sizes {
        let name = upper(key);
        out.push_str(&format!(
            "        /// `{key}`.\n        pub const {name}: u32 = {value};\n"
        ));
    }
    out.push_str("    }\n\n");
    out.push_str("    /// Насыщенности шрифта.\n    pub mod weights {\n");
    for (key, value) in &tokens.typography.weights {
        let name = upper(key);
        out.push_str(&format!(
            "        /// `{key}`.\n        pub const {name}: u32 = {value};\n"
        ));
    }
    out.push_str("    }\n\n");
    out.push_str("    /// Межстрочный интервал.\n    pub mod line_height {\n");
    for (key, value) in &tokens.typography.line_height {
        let name = upper(key);
        out.push_str(&format!(
            "        /// `{key}`.\n        pub const {name}: f32 = {value:?};\n"
        ));
    }
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("/// Радиусы скругления, px.\npub mod radius {\n");
    for (key, value) in &tokens.radius {
        let name = upper(key);
        out.push_str(&format!(
            "    /// `{key}`.\n    pub const {name}: u32 = {value};\n"
        ));
    }
    out.push_str("}\n\n");

    out.push_str("/// Тени (CSS box-shadow).\npub mod shadow {\n");
    for (key, value) in &tokens.shadow {
        let name = upper(key);
        out.push_str(&format!(
            "    /// `{key}`.\n    pub const {name}: &str = \"{value}\";\n"
        ));
    }
    out.push_str("}\n\n");

    out.push_str("/// Длительности transition, мс.\npub mod motion {\n");
    for (key, value) in &tokens.motion {
        let name = upper(key);
        out.push_str(&format!(
            "    /// `{key}`.\n    pub const {name}: u32 = {value};\n"
        ));
    }
    out.push_str("}\n\n");

    out.push_str("/// Канонический список путей токенов (для тестов паритета).\npub const TOKEN_PATHS: &[&str] = &[\n");
    for path in token_paths(tokens) {
        out.push_str(&format!("    \"{path}\",\n"));
    }
    out.push_str("];\n");

    Ok(out)
}

fn render_css(tokens: &TokensFile) -> String {
    let mut out = String::new();
    out.push_str("/* @generated from design/tokens.toml by build.rs; do not edit by hand. */\n\n");

    out.push_str(":root,\n[data-theme=\"dark\"] {\n");
    for (key, value) in &tokens.color.dark {
        out.push_str(&format!("  --ufc-color-{key}: {value};\n"));
    }
    write_non_color_vars(&mut out, tokens);
    out.push_str("}\n\n");

    out.push_str("[data-theme=\"light\"] {\n");
    for (key, value) in &tokens.color.light {
        out.push_str(&format!("  --ufc-color-{key}: {value};\n"));
    }
    out.push_str("}\n");
    out
}

fn write_non_color_vars(out: &mut String, tokens: &TokensFile) {
    for (key, value) in &tokens.spacing {
        out.push_str(&format!("  --ufc-spacing-{key}: {value}px;\n"));
    }
    let family = &tokens.typography.font_family;
    out.push_str(&format!("  --ufc-typography-font-family: {family};\n"));
    for (key, value) in &tokens.typography.sizes {
        out.push_str(&format!("  --ufc-typography-sizes-{key}: {value}px;\n"));
    }
    for (key, value) in &tokens.typography.weights {
        out.push_str(&format!("  --ufc-typography-weights-{key}: {value};\n"));
    }
    for (key, value) in &tokens.typography.line_height {
        out.push_str(&format!("  --ufc-typography-line-height-{key}: {value};\n"));
    }
    for (key, value) in &tokens.radius {
        out.push_str(&format!("  --ufc-radius-{key}: {value}px;\n"));
    }
    for (key, value) in &tokens.shadow {
        out.push_str(&format!("  --ufc-shadow-{key}: {value};\n"));
    }
    for (key, value) in &tokens.motion {
        out.push_str(&format!("  --ufc-motion-{key}: {value}ms;\n"));
    }
}

fn token_paths(tokens: &TokensFile) -> Vec<String> {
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

fn snake(key: &str) -> String {
    key.replace('-', "_")
}

fn upper(key: &str) -> String {
    key.replace('-', "_").to_uppercase()
}

fn write_if_changed(path: &Path, content: &str) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Ok(existing) = fs::read_to_string(path) {
        if existing == content {
            return Ok(());
        }
    }
    fs::write(path, content)?;
    Ok(())
}
