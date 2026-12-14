#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Тесты несекретного конфига лаунчера (P0-13): значения по умолчанию,
//! roundtrip, типизированная ошибка битого файла и отсутствие секретов.

use std::fs;
use std::path::PathBuf;

use ufc_ui::error::Error;
use ufc_ui::i18n::Locale;
use ufc_ui::launcher::{Settings, Theme};

fn test_config_path() -> PathBuf {
    std::env::temp_dir().join(format!("ufc-launcher-config-{}", std::process::id()))
}

#[test]
fn settings_roundtrip_and_typed_errors() {
    let dir = test_config_path();
    let path = dir.join("launcher.toml");
    fs::create_dir_all(&dir).expect("temp dir");
    let _ = fs::remove_file(&path);
    std::env::set_var("UFC_LAUNCHER_CONFIG", &path);

    let (defaults, failed) = Settings::load_or_default();
    assert!(!failed, "отсутствующий файл — не ошибка");
    assert_eq!(defaults.locale(), Locale::En);
    assert_eq!(defaults.theme(), Theme::Dark);

    let expected = Settings {
        locale: "ru".to_string(),
        theme: Theme::Light.code().to_string(),
    };
    expected.save().expect("config saved");

    let loaded = Settings::load().expect("config loaded");
    assert_eq!(loaded, expected);
    assert_eq!(loaded.locale(), Locale::Ru);
    assert_eq!(loaded.theme(), Theme::Light);

    let raw = fs::read_to_string(&path).expect("config readable");
    for forbidden in ["password", "secret", "private-key"] {
        assert!(
            !raw.contains(forbidden),
            "конфиг не должен содержать секретов"
        );
    }

    fs::write(&path, "locale = [1, 2\n").expect("broken config written");
    assert!(
        matches!(Settings::load(), Err(Error::Config { .. })),
        "битый конфиг — типизированная ошибка"
    );

    std::env::remove_var("UFC_LAUNCHER_CONFIG");
    fs::remove_dir_all(&dir).expect("temp dir removed");
}
