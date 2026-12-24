#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Паритет i18n UFC (UFC-175): `i18n/{en,ru,zh}.toml` ↔ `src/i18n.rs` ↔
//! `web/i18n/{locale}.json`. Пропущенный или лишний ключ, пустой перевод или
//! расхождение сгенерированных артефактов ломает тест — это и есть CI-gate.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ufc_ui::i18n::{lookup, Key, Locale};
use ufc_ui::launcher::Screen;
use ufc_ui::state_view::StateKind;

fn locale_table(code: &str) -> BTreeMap<String, String> {
    let path = format!("{}/i18n/{code}.toml", env!("CARGO_MANIFEST_DIR"));
    let raw = fs::read_to_string(&path).unwrap_or_else(|err| panic!("не читается {path}: {err}"));
    toml::from_str(&raw).unwrap_or_else(|err| panic!("невалидный TOML {path}: {err}"))
}

fn generated_keys() -> BTreeSet<String> {
    Key::ALL.iter().map(|key| key.path().to_string()).collect()
}

#[test]
fn locale_files_match_supported_locales() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n");
    let mut files = BTreeSet::new();
    for entry in fs::read_dir(&dir).expect("i18n directory must be readable") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("toml") {
            files.insert(
                path.file_stem()
                    .expect("file stem")
                    .to_string_lossy()
                    .to_string(),
            );
        }
    }

    let supported: BTreeSet<String> = Locale::ALL
        .iter()
        .map(|locale| locale.code().to_string())
        .collect();
    assert_eq!(
        files, supported,
        "набор i18n/*.toml должен совпадать с Locale::ALL"
    );
}

#[test]
fn locales_have_matching_keys() {
    let canonical = locale_table("en");
    for locale in Locale::ALL {
        let code = locale.code();
        let table = locale_table(code);
        let missing: Vec<&String> = canonical
            .keys()
            .filter(|key| !table.contains_key(*key))
            .collect();
        let extra: Vec<&String> = table
            .keys()
            .filter(|key| !canonical.contains_key(*key))
            .collect();
        assert!(missing.is_empty(), "в `{code}` нет ключей: {missing:?}");
        assert!(extra.is_empty(), "в `{code}` лишние ключи: {extra:?}");
    }
}

#[test]
fn translations_are_non_empty_and_unavailable_is_present() {
    let canonical = locale_table("en");
    assert!(
        canonical.contains_key("common.unavailable"),
        "обязателен ключ common.unavailable (инвариант #29)"
    );

    for locale in Locale::ALL {
        let table = locale_table(locale.code());
        for (key, value) in &table {
            assert!(
                !value.trim().is_empty(),
                "пустой перевод `{key}` в `{}`",
                locale.code()
            );
        }
    }
}

#[test]
fn generated_keys_match_source() {
    let source: BTreeSet<String> = locale_table("en").into_keys().collect();
    assert_eq!(
        generated_keys(),
        source,
        "Key::ALL расходится с i18n/en.toml — пересоберите `cargo build -p ufc-ui`"
    );
}

#[test]
fn lookup_returns_source_translations() {
    for locale in Locale::ALL {
        let table = locale_table(locale.code());
        for key in Key::ALL {
            let expected = table
                .get(key.path())
                .unwrap_or_else(|| panic!("нет ключа {}", key.path()));
            assert_eq!(
                lookup(*locale, *key),
                expected,
                "lookup {} / {}",
                locale.code(),
                key.path()
            );
        }
    }
}

#[test]
fn web_json_matches_source() {
    for locale in Locale::ALL {
        let code = locale.code();
        let path = format!("{}/web/i18n/{code}.json", env!("CARGO_MANIFEST_DIR"));
        let raw =
            fs::read_to_string(&path).unwrap_or_else(|err| panic!("не читается {path}: {err}"));
        let json: BTreeMap<String, String> = serde_json::from_str(&raw)
            .unwrap_or_else(|err| panic!("невалидный JSON {path}: {err}"));
        assert_eq!(
            json,
            locale_table(code),
            "web/i18n/{code}.json расходится с i18n/{code}.toml"
        );
    }
}

#[test]
fn client_screens_and_state_components_have_i18n_parity() {
    let canonical = locale_table("en");
    let available: std::collections::HashSet<Key> = Key::ALL.iter().copied().collect();
    let states = [
        StateKind::Loading,
        StateKind::Error { retry: true },
        StateKind::Empty,
        StateKind::Unavailable,
    ];
    for kind in states {
        assert!(
            available.contains(&kind.message_key()),
            "{kind:?}: нет ключа"
        );
    }
    for key in [
        Key::CommonLoading,
        Key::CommonRetry,
        Key::CommonError,
        Key::CommonEmpty,
        Key::CommonUnavailable,
        Key::CommonStageNote,
    ] {
        assert!(canonical.contains_key(key.path()), "нет ключа {key:?}");
        for locale in Locale::ALL {
            assert!(
                !lookup(*locale, key).trim().is_empty(),
                "пустой перевод {key:?} для {}",
                locale.code()
            );
        }
    }
    for screen in Screen::ALL {
        assert!(available.contains(&screen.nav_key()), "{screen:?}: nav");
        assert!(available.contains(&screen.title_key()), "{screen:?}: title");
        for key in screen.content_keys() {
            assert!(available.contains(key), "{screen:?}: content {key:?}");
        }
    }
}
