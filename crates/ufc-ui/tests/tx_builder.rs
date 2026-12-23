#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Offline tx-builder P1-12 (UFC-179): валидация до подписи, sign → verify,
//! экспорт/импорт канонических байтов, golden txid, replay-предупреждение и
//! клавиатурная навигация. При `UFC_GENERATE_TX_GOLDEN=1` пересоздаёт golden.

use std::fs;
use std::path::{Path, PathBuf};

use egui::{vec2, Context, Event, Key as EguiKey, Modifiers, Pos2, RawInput, Rect};
use serde::{Deserialize, Serialize};
use ufc_core::serialize::{encode_transaction, txid, MAX_CODE_LEN, TX_TYPE_TRANSFER};
use ufc_core::tx_types::{encode_tx_payload, MIN_STAKE_BASE_UNITS};
use ufc_ui::i18n::Key;
use ufc_ui::launcher::{LauncherApp, Screen, Settings};
use ufc_ui::tx_builder::{
    contract_key, FocusSlot, TxBuildError, TxBuilderPanel, TxKind, FOCUS_TARGETS,
};
use ufc_wallet::address::{encode_address, AddressNetwork};
use ufc_wallet::crypto::{public_key_bytes, verify};
use ufc_wallet::hd::{account_path, derive_secret, parse_mnemonic};
use ufc_wallet::keystore::encrypt_agent_mnemonic;

const GOLDEN_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/tx_builder.json");
const MNEMONIC: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";
const PASSWORD: &str = "correct horse battery staple";

#[derive(Debug, Serialize, Deserialize)]
struct Golden {
    version: u32,
    mnemonic: String,
    password: String,
    keystore_hex: String,
    network: String,
    chain_id: u16,
    account_index: u32,
    tx_type: u8,
    recipient: String,
    amount: String,
    nonce: String,
    payload_hex: String,
    canonical_hex: String,
    txid_hex: String,
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ufc-ui-txbuilder-{}-{}-{:?}",
        tag,
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn golden() -> Golden {
    let raw = fs::read_to_string(GOLDEN_PATH).expect("golden readable");
    serde_json::from_str(&raw).expect("golden JSON")
}

fn write_keystore(golden: &Golden, dir: &Path) -> PathBuf {
    let path = dir.join("agent-wallet.keystore");
    fs::write(
        &path,
        hex::decode(&golden.keystore_hex).expect("keystore hex"),
    )
    .expect("keystore file");
    path
}

fn configured_panel(golden: &Golden, keystore: PathBuf) -> TxBuilderPanel {
    let mut panel = TxBuilderPanel::new(keystore);
    panel.account = golden.account_index.to_string();
    panel.address = golden.recipient.clone();
    panel.amount = golden.amount.clone();
    panel.nonce = golden.nonce.clone();
    panel.set_password(&golden.password);
    panel
}

fn press_input(ctx: &Context, app: &mut LauncherApp, key: EguiKey, shift: bool) {
    let modifiers = Modifiers {
        shift,
        ..Modifiers::NONE
    };
    let event = |pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        events: vec![event(false), event(true)],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| app.draw(ui));
    output.textures_delta.clear();
}

#[test]
fn generate_golden_when_requested() {
    if std::env::var_os("UFC_GENERATE_TX_GOLDEN").is_none() {
        return;
    }
    let mnemonic = parse_mnemonic(MNEMONIC).expect("valid BIP-39 vector");
    let keystore = encrypt_agent_mnemonic(MNEMONIC, PASSWORD).expect("encrypt mnemonic");
    let recipient_secret = derive_secret(&mnemonic, &account_path(0, 1), "").expect("derive");
    let recipient = encode_address(
        AddressNetwork::Regtest,
        &public_key_bytes(&recipient_secret),
    )
    .expect("bech32");

    let dir = temp_dir("generate");
    let path = write_keystore(
        &Golden {
            version: 1,
            mnemonic: MNEMONIC.to_string(),
            password: PASSWORD.to_string(),
            keystore_hex: hex::encode(&keystore),
            network: "regtest".to_string(),
            chain_id: 3,
            account_index: 0,
            tx_type: TX_TYPE_TRANSFER,
            recipient: recipient.clone(),
            amount: "1000".to_string(),
            nonce: "7".to_string(),
            payload_hex: String::new(),
            canonical_hex: String::new(),
            txid_hex: String::new(),
        },
        &dir,
    );
    let mut panel = TxBuilderPanel::new(path);
    panel.account = "0".to_string();
    panel.address = recipient.clone();
    panel.amount = "1000".to_string();
    panel.nonce = "7".to_string();
    panel.set_password(PASSWORD);
    panel.unlock().expect("unlock");
    let signed = panel.sign().expect("sign");

    let record = Golden {
        version: 1,
        mnemonic: MNEMONIC.to_string(),
        password: PASSWORD.to_string(),
        keystore_hex: hex::encode(&keystore),
        network: "regtest".to_string(),
        chain_id: 3,
        account_index: 0,
        tx_type: TX_TYPE_TRANSFER,
        recipient,
        amount: "1000".to_string(),
        nonce: "7".to_string(),
        payload_hex: hex::encode(encode_tx_payload(&signed.payload)),
        canonical_hex: signed.canonical_hex.clone(),
        txid_hex: signed.txid_hex.clone(),
    };
    let mut json = serde_json::to_string_pretty(&record).expect("serialize golden");
    json.push('\n');
    fs::write(GOLDEN_PATH, json).expect("write golden");
    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn golden_sign_verify_export_import_roundtrip() {
    let golden = golden();
    let dir = temp_dir("roundtrip");
    let path = write_keystore(&golden, &dir);
    let mut panel = configured_panel(&golden, path.clone());

    assert_eq!(panel.sign().unwrap_err().i18n_key(), Key::TxErrorLocked);
    panel.unlock().expect("unlock keystore");
    assert!(panel.is_unlocked());
    assert!(!panel.has_replay_warning());

    let signed = panel.sign().expect("sign transfer");
    assert_eq!(signed.tx.format_version, 1);
    assert_eq!(signed.tx.chain_id, golden.chain_id);
    assert_eq!(signed.tx.tx_type, golden.tx_type);
    assert_eq!(
        hex::encode(encode_tx_payload(&signed.payload)),
        golden.payload_hex
    );
    assert_eq!(signed.canonical_hex, golden.canonical_hex);
    assert_eq!(signed.txid_hex, golden.txid_hex);
    assert_eq!(hex::encode(txid(&signed.canonical)), golden.txid_hex);
    assert_eq!(
        hex::encode(encode_transaction(&signed.tx)),
        golden.canonical_hex
    );
    verify(
        &signed_bytes_without_signature(&signed.tx),
        &signed.tx.signature,
        &signed.tx.sender_pubkey,
    )
    .expect("sign/verify roundtrip");

    assert_eq!(
        panel.export_hex().expect("export hex"),
        golden.canonical_hex
    );
    let file = dir.join("ufc-tx.bin");
    panel.export_to_file(&file).expect("export bytes");
    assert_eq!(fs::read(&file).expect("file"), signed.canonical);

    let imported_hex = panel.import_hex(&signed.canonical_hex).expect("import hex");
    let imported_file = panel.import_file(&file).expect("import file");
    assert_eq!(imported_hex.tx, signed.tx);
    assert_eq!(imported_hex.payload, signed.payload);
    assert_eq!(imported_hex.canonical_hex, golden.canonical_hex);
    assert_eq!(imported_hex.txid_hex, golden.txid_hex);
    assert_eq!(imported_file, imported_hex);
    assert_eq!(panel.status, Some(Key::TxVerified));
    assert_eq!(panel.next_nonce_hint, 8);
    assert!(panel.used_nonces.contains(&7));

    fs::remove_dir_all(&dir).expect("cleanup");
}

fn signed_bytes_without_signature(tx: &ufc_core::serialize::Transaction) -> Vec<u8> {
    let mut unsigned = tx.clone();
    unsigned.signature.clear();
    encode_transaction(&unsigned)
}

#[test]
fn form_errors_are_reported_before_signing_and_replay_warning_works() {
    let golden = golden();
    let dir = temp_dir("errors");
    let path = write_keystore(&golden, &dir);
    let mut panel = configured_panel(&golden, path);
    panel.unlock().expect("unlock");

    panel.address = "broken-address".to_string();
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::InvalidAddress
    ));
    assert!(panel.last_signed.is_none());

    panel.address = encode_address(AddressNetwork::Mainnet, &[0x02; 33]).expect("mainnet");
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::AddressNetwork { .. }
    ));

    panel.set_network(ufc_ui::wallet::Network::Mainnet);
    assert_eq!(panel.validate_form().expect("mainnet form").nonce, 7);
    panel.set_network(ufc_ui::wallet::Network::Regtest);
    panel.address = golden.recipient.clone();

    panel.amount = "0".to_string();
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::ZeroAmount
    ));
    panel.amount = golden.amount.clone();

    panel.kind = TxKind::StakeDeposit;
    panel.amount = (MIN_STAKE_BASE_UNITS - 1).to_string();
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::StakeBelowMinimum { .. }
    ));
    panel.amount = MIN_STAKE_BASE_UNITS.to_string();

    panel.kind = TxKind::Create;
    panel.code_hex = hex::encode(vec![0u8; MAX_CODE_LEN + 1]);
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::CodeTooLarge { .. }
    ));
    panel.code_hex = "zz".to_string();
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::InvalidHex
    ));
    panel.code_hex = hex::encode(b"\0asm\x01\0\0\0");

    panel.kind = TxKind::Call;
    panel.contract_hex = "deadbeef".to_string();
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::InvalidContract
    ));
    panel.contract_hex = hex::encode(contract_key(&[0x02; 33], 0));
    panel.gas_limit = "0".to_string();
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::InvalidGas
    ));
    panel.gas_limit = "100000".to_string();

    panel.kind = TxKind::Blob;
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::BlobUnavailable
    ));
    assert_eq!(
        TxBuildError::BlobUnavailable.i18n_key(),
        Key::TxErrorBlobUnavailable
    );

    panel.kind = TxKind::Transfer;
    panel.amount = golden.amount.clone();
    panel.sign().expect("valid transfer");
    panel.nonce = "7".to_string();
    assert!(panel.has_replay_warning());
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::NonceReplay { nonce: 7 }
    ));
    panel.nonce = "6".to_string();
    assert!(panel.has_replay_warning());
    assert!(matches!(
        panel.sign().unwrap_err(),
        TxBuildError::NonceReplay { nonce: 6 }
    ));
    assert_eq!(panel.last_signed.as_ref().expect("signed").tx.nonce, 7);

    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn import_broken_bytes_and_network_mismatch_are_typed_errors() {
    let golden = golden();
    let dir = temp_dir("broken");
    let path = write_keystore(&golden, &dir);
    let mut panel = configured_panel(&golden, path);
    panel.unlock().expect("unlock");

    assert!(matches!(
        panel.import_hex("not-hex"),
        Err(TxBuildError::InvalidHex)
    ));
    assert!(matches!(
        panel.import_hex(""),
        Err(TxBuildError::Canonical(_))
    ));

    let mut corrupt = hex::decode(&golden.canonical_hex).expect("canonical");
    corrupt.push(0x00);
    assert!(matches!(
        panel.import_bytes(&corrupt),
        Err(TxBuildError::Canonical(_))
    ));
    corrupt.truncate(3);
    assert!(matches!(
        panel.import_bytes(&corrupt),
        Err(TxBuildError::Canonical(_))
    ));

    let valid = panel
        .import_hex(&golden.canonical_hex)
        .expect("valid import");
    assert_eq!(valid.txid_hex, golden.txid_hex);

    panel.set_network(ufc_ui::wallet::Network::Mainnet);
    assert!(matches!(
        panel.import_hex(&golden.canonical_hex),
        Err(TxBuildError::ChainMismatch)
    ));

    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn keyboard_navigation_and_secrets_isolation_hold() {
    let golden = golden();
    let dir = temp_dir("keyboard");
    let path = write_keystore(&golden, &dir);
    let ctx = Context::default();
    let mut app = LauncherApp::new(Settings::default());
    app.wallet.path = path.clone();
    app.tx_builder.set_keystore_path(path.clone());

    press_input(&ctx, &mut app, EguiKey::Tab, false);
    press_input(&ctx, &mut app, EguiKey::Tab, false);
    assert_eq!(app.focus, Screen::NewTransaction.index());
    press_input(&ctx, &mut app, EguiKey::Enter, false);
    assert_eq!(app.screen, Screen::NewTransaction);

    for _ in 0..Screen::ALL.len() - Screen::NewTransaction.index() {
        press_input(&ctx, &mut app, EguiKey::Tab, false);
    }
    assert_eq!(app.focus, Screen::ALL.len());
    assert_eq!(FOCUS_TARGETS[0], FocusSlot::Type);
    press_input(&ctx, &mut app, EguiKey::Enter, false);
    assert_eq!(app.tx_builder.kind, TxKind::StakeDeposit);

    app.tx_builder.wipe_password();
    app.tx_builder.set_password(&golden.password);
    app.tx_builder.unlock().expect("unlock");
    assert!(app.tx_builder.is_unlocked());
    let debug = format!("{:?}", app.tx_builder);
    assert!(!debug.contains(&golden.password));
    assert!(!debug.contains(MNEMONIC));
    let config = dir.join("launcher.toml");
    std::env::set_var("UFC_LAUNCHER_CONFIG", &config);
    Settings::default().save().expect("save non-secret config");
    let config_bytes = fs::read(&config).expect("config");
    assert!(!config_bytes
        .windows(golden.password.len())
        .any(|w| w == golden.password.as_bytes()));

    press_input(&ctx, &mut app, EguiKey::Tab, true);
    press_input(&ctx, &mut app, EguiKey::Enter, false);
    assert_ne!(app.screen, Screen::NewTransaction);
    assert!(
        !app.tx_builder.is_unlocked(),
        "при уходе с экрана ключ заёрт"
    );
    std::env::remove_var("UFC_LAUNCHER_CONFIG");

    fs::remove_dir_all(&dir).expect("cleanup");
}
