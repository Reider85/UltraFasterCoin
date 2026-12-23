//! Codegen дизайна UFC: `design/tokens.toml` → `src/tokens.rs` + `web/tokens.css`
//! и `i18n/{en,ru,zh}.toml` → `src/i18n.rs` + `web/i18n/{locale}.json`.
//!
//! Запускается Cargo перед компиляцией крейта. Все артефакты закоммичены и имеют
//! шапку `@generated`; запись выполняется только при изменении контента, чтобы не
//! провоцировать бесконечную пересборку.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

use serde::Deserialize;

/// Поддерживаемая локаль: код, вариант Rust-enum и описание для rustdoc.
struct LocaleSpec {
    code: &'static str,
    variant: &'static str,
    doc: &'static str,
}

/// Локали i18n UFC. `en` — эталон и язык по умолчанию.
const LOCALES: &[LocaleSpec] = &[
    LocaleSpec {
        code: "en",
        variant: "En",
        doc: "Английский (по умолчанию).",
    },
    LocaleSpec {
        code: "ru",
        variant: "Ru",
        doc: "Русский.",
    },
    LocaleSpec {
        code: "zh",
        variant: "Zh",
        doc: "Китайский.",
    },
];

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

    for spec in LOCALES {
        emit_cargo_directive(&format!("rerun-if-changed=i18n/{}.toml", spec.code));
    }
    let locales = load_locales(manifest_dir)?;
    let i18n_rust = render_i18n(&locales)?;
    write_if_changed(&manifest_dir.join("src/i18n.rs"), &i18n_rust)?;

    for spec in LOCALES {
        let table = locales
            .get(spec.code)
            .ok_or_else(|| format!("нет локали `{}`", spec.code))?;
        let mut json = serde_json::to_string_pretty(table)?;
        json.push('\n');
        write_if_changed(
            &manifest_dir.join(format!("web/i18n/{}.json", spec.code)),
            &json,
        )?;
    }

    Ok(())
}

/// Читает все локали, проверяет непустые переводы и паритет ключей с `en`.
fn load_locales(
    manifest_dir: &Path,
) -> Result<BTreeMap<String, BTreeMap<String, String>>, Box<dyn Error>> {
    let mut locales = BTreeMap::new();
    for spec in LOCALES {
        let path = manifest_dir.join(format!("i18n/{}.toml", spec.code));
        let raw = fs::read_to_string(&path)?;
        let table: BTreeMap<String, String> = toml::from_str(&raw)?;
        if table.is_empty() {
            return Err(format!("i18n/{}.toml пуст", spec.code).into());
        }
        for (key, value) in &table {
            if value.trim().is_empty() {
                return Err(format!("i18n/{}.toml: пустой перевод для `{key}`", spec.code).into());
            }
        }
        locales.insert(spec.code.to_string(), table);
    }

    let canonical = locales
        .get("en")
        .ok_or("i18n/en.toml обязателен как эталон")?;
    for spec in LOCALES {
        if spec.code == "en" {
            continue;
        }
        let table = locales
            .get(spec.code)
            .ok_or_else(|| format!("нет локали `{}`", spec.code))?;
        let missing: Vec<&String> = canonical
            .keys()
            .filter(|key| !table.contains_key(*key))
            .collect();
        let extra: Vec<&String> = table
            .keys()
            .filter(|key| !canonical.contains_key(*key))
            .collect();
        if !missing.is_empty() || !extra.is_empty() {
            return Err(format!(
                "i18n/{}: паритет ключей с en нарушен; missing={missing:?}, extra={extra:?}",
                spec.code
            )
            .into());
        }
    }

    Ok(locales)
}

/// Генерирует `src/i18n.rs`: `Locale`, типизированный `Key` и `lookup`.
fn render_i18n(
    locales: &BTreeMap<String, BTreeMap<String, String>>,
) -> Result<String, Box<dyn Error>> {
    let canonical = locales.get("en").ok_or("i18n/en.toml обязателен")?;
    let keys: Vec<&String> = canonical.keys().collect();

    let mut variants = Vec::new();
    let mut seen = BTreeSet::new();
    for key in &keys {
        let variant = pascal_case(key)?;
        if !seen.insert(variant.clone()) {
            return Err(format!("коллизия имени enum-ключа для `{key}`: `{variant}`").into());
        }
        variants.push(((*key).clone(), variant));
    }

    let mut out = String::new();
    out.push_str("// @generated from i18n/<locale>.toml by build.rs; do not edit by hand.\n");
    out.push_str(
        "//! Сгенерированные ключи i18n UFC (en/ru/zh). Источник — `i18n/<locale>.toml`.\n\n",
    );

    out.push_str(
        "/// Язык интерфейса.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]\npub enum Locale {\n",
    );
    for spec in LOCALES {
        if spec.code == "en" {
            out.push_str(&format!(
                "    /// {}\n    #[default]\n    {},\n",
                spec.doc, spec.variant
            ));
        } else {
            out.push_str(&format!("    /// {}\n    {},\n", spec.doc, spec.variant));
        }
    }
    out.push_str("}\n\n");

    let locale_variants = LOCALES
        .iter()
        .map(|spec| format!("Locale::{}", spec.variant))
        .collect::<Vec<_>>()
        .join(", ");
    out.push_str(&format!(
        "impl Locale {{\n    /// Все поддерживаемые локали.\n    pub const ALL: &[Locale] = &[{locale_variants}];\n\n    /// Код локали (`en`/`ru`/`zh`).\n    pub const fn code(self) -> &'static str {{\n        match self {{\n"
    ));
    for spec in LOCALES {
        out.push_str(&format!(
            "            Locale::{} => \"{}\",\n",
            spec.variant, spec.code
        ));
    }
    out.push_str("        }\n    }\n}\n\n");

    out.push_str(
        "/// Типизированный ключ перевода (`screen.section.element`).\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum Key {\n",
    );
    for (key, variant) in &variants {
        out.push_str(&format!("    /// `{key}`.\n    {variant},\n"));
    }
    out.push_str("}\n\n");

    out.push_str(
        "impl Key {\n    /// Все ключи в лексикографическом порядке.\n    pub const ALL: &[Key] = &[\n",
    );
    for (_, variant) in &variants {
        out.push_str(&format!("        Key::{variant},\n"));
    }
    out.push_str(
        "    ];\n\n    /// Канонический путь ключа.\n    pub const fn path(self) -> &'static str {\n        match self {\n",
    );
    for (key, variant) in &variants {
        out.push_str(&format!("            Key::{variant} => \"{key}\",\n"));
    }
    out.push_str("        }\n    }\n}\n\n");

    for spec in LOCALES {
        let table = locales
            .get(spec.code)
            .ok_or_else(|| format!("нет локали `{}`", spec.code))?;
        out.push_str(&format!(
            "const {}: &[(&str, &str)] = &[\n",
            spec.variant.to_uppercase()
        ));
        for key in &keys {
            let value = table
                .get(key.as_str())
                .ok_or_else(|| format!("i18n/{}: нет ключа `{key}`", spec.code))?;
            let entry = format!("(\"{key}\", \"{}\"),", escape_rust(value));
            if display_width(&entry) > 63 {
                out.push_str(&format!(
                    "    (\n        \"{key}\",\n        \"{}\",\n    ),\n",
                    escape_rust(value)
                ));
            } else {
                out.push_str(&format!("    {entry}\n"));
            }
        }
        out.push_str("];\n\n");
    }

    out.push_str(
        "fn table(locale: Locale) -> &'static [(&'static str, &'static str)] {\n    match locale {\n",
    );
    for spec in LOCALES {
        out.push_str(&format!(
            "        Locale::{} => {},\n",
            spec.variant,
            spec.variant.to_uppercase()
        ));
    }
    out.push_str("    }\n}\n\n");

    out.push_str(
        "/// Возвращает перевод ключа для локали (по умолчанию `en`).\npub fn lookup(locale: Locale, key: Key) -> &'static str {\n    let path = key.path();\n    table(locale)\n        .iter()\n        .find(|(candidate, _)| *candidate == path)\n        .map(|(_, value)| *value)\n        .unwrap_or(path)\n}\n",
    );

    Ok(out)
}

/// Преобразует `screen.section.element` в `ScreenSectionElement`.
fn pascal_case(path: &str) -> Result<String, Box<dyn Error>> {
    let mut out = String::new();
    for segment in path.split(['.', '-', '_']) {
        if segment.is_empty() {
            return Err(format!("некорректный ключ i18n `{path}`").into());
        }
        let mut chars = segment.chars();
        let first = chars
            .next()
            .ok_or_else(|| format!("некорректный ключ i18n `{path}`"))?;
        out.extend(first.to_uppercase());
        out.extend(chars.flat_map(|c| c.to_lowercase()));
    }
    if out.is_empty() || !out.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return Err(format!("некорректный ключ i18n `{path}`").into());
    }
    Ok(out)
}

/// Приблизительная ширина строки в колонках терминала (CJK — двойная ширина),
/// чтобы сгенерированный `src/i18n.rs` совпадал с `cargo fmt`.
fn display_width(text: &str) -> usize {
    text.chars()
        .map(|ch| {
            let cp = ch as u32;
            if (0x1100..=0x115F).contains(&cp)
                || (0x2E80..=0xA4CF).contains(&cp)
                || (0xAC00..=0xD7A3).contains(&cp)
                || (0xF900..=0xFAFF).contains(&cp)
                || (0xFE10..=0xFE19).contains(&cp)
                || (0xFE30..=0xFE6F).contains(&cp)
                || (0xFF00..=0xFF60).contains(&cp)
                || (0xFFE0..=0xFFE6).contains(&cp)
                || (0x20000..=0x3FFFD).contains(&cp)
            {
                2
            } else {
                1
            }
        })
        .sum()
}

/// Экранирует строку для Rust-литерала в двойных кавычках.
fn escape_rust(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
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
