#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Инвариант #24: UI-клиент работает только в AgentKeystore-семантике.
//! Операторские ключи физически не импортируются модулями `ufc-ui`.

use std::fs;
use std::path::Path;

const FORBIDDEN: &[&str] = &[
    "OperatorKeystore",
    "operator_secret",
    "encrypt_operator",
    "decrypt_operator",
    "ufc_wallet::keystore::operator",
];

fn rust_sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("read src dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            out.push((
                path.display().to_string(),
                fs::read_to_string(&path).expect("read source"),
            ));
        }
    }
}

#[test]
fn ui_does_not_import_or_use_operator_keystore() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = Vec::new();
    rust_sources(&root, &mut sources);
    assert!(!sources.is_empty());

    for (path, source) in sources {
        for forbidden in FORBIDDEN {
            assert!(
                !source.contains(forbidden),
                "{path}: UI не должен иметь доступа к операторскому ключу (`{forbidden}`)"
            );
        }
    }
}
