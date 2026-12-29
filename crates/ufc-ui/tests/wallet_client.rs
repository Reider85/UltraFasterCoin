#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Wallet-клиент P1-11 (UFC-178): полный цикл на реальном файле keystore,
//! HD-деривация, bech32 HRP, затирание секретов и честный unavailable.

use std::fs;
use std::path::PathBuf;

use egui::{vec2, Context, Event, Key as EguiKey, Modifiers, Pos2, RawInput, Rect};
use ufc_ui::error::WalletUiError;
use ufc_ui::i18n::{lookup, Key, Locale};
use ufc_ui::launcher::{LauncherApp, Screen, Settings};
use ufc_ui::wallet::{default_keystore_path, FocusSlot, Network, WalletMode, WalletPanel};
use ufc_wallet::address::decode_address;

const PASSWORD: &str = "correct horse battery staple";

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ufc-ui-wallet-{}-{}-{:?}",
        tag,
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn create_panel(path: PathBuf) -> (WalletPanel, String) {
    let mut panel = WalletPanel::new(path);
    assert_eq!(panel.network, Network::Regtest);
    assert_eq!(panel.mode, WalletMode::Idle);

    panel.begin_create().expect("begin create");
    assert_eq!(panel.mode, WalletMode::Create);
    let phrase = panel
        .mnemonic_phrase()
        .expect("mnemonic shown once")
        .to_string();
    assert!(phrase.split_whitespace().count() >= 12);

    panel.set_password(PASSWORD);
    panel.set_confirm_password(PASSWORD);
    panel.saved_confirmed = true;
    panel.save().expect("save keystore");
    (panel, phrase)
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
fn create_derive_wipe_and_reopen_roundtrip() {
    let dir = temp_dir("roundtrip");
    let path = dir.join("agent-wallet.keystore");
    let (panel, phrase) = create_panel(path.clone());

    assert_eq!(panel.mode, WalletMode::Accounts);
    assert_eq!(panel.status, Some(Key::WalletKeystoreSaved));
    assert!(panel.secrets_wiped(), "мнемоника и пароли заёрты");
    assert_eq!(panel.accounts.len(), 3);

    for (index, account) in panel.accounts.iter().enumerate() {
        assert_eq!(account.path, format!("m/44'/1234'/0'/0/{index}"));
        assert!(account.address.starts_with("rufc1"), "regtest HRP");
        let (network, pubkey) = decode_address(&account.address).expect("valid bech32");
        assert_eq!(network, ufc_wallet::address::AddressNetwork::Regtest);
        assert_eq!(pubkey, account.pubkey.to_vec());
    }
    assert_ne!(panel.accounts[0].address, panel.accounts[1].address);

    let mut reopened = WalletPanel::new(path.clone());
    reopened.set_password(PASSWORD);
    reopened.open().expect("reopen keystore");
    assert_eq!(reopened.mode, WalletMode::Accounts);
    assert_eq!(reopened.status, Some(Key::WalletKeystoreOpened));
    assert_eq!(reopened.accounts, panel.accounts);
    assert!(reopened.secrets_wiped());

    let file = fs::read(&path).expect("keystore written");
    assert!(!file.windows(phrase.len()).any(|w| w == phrase.as_bytes()));
    assert!(!file
        .windows(PASSWORD.len())
        .any(|w| w == PASSWORD.as_bytes()));
    let debug = format!("{reopened:?}");
    assert!(!debug.contains(&phrase));
    assert!(!debug.contains(PASSWORD));

    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn confirmation_password_and_wrong_password_are_typed_errors() {
    let dir = temp_dir("errors");
    let path = dir.join("agent-wallet.keystore");

    let mut panel = WalletPanel::new(path.clone());
    panel.begin_create().expect("begin create");
    let phrase = panel.mnemonic_phrase().expect("phrase").to_string();
    panel.set_password(PASSWORD);
    panel.set_confirm_password("different");
    panel.saved_confirmed = true;
    let mismatch = panel.save().expect_err("password mismatch");
    assert!(matches!(mismatch, WalletUiError::PasswordMismatch));
    assert_eq!(mismatch.i18n_key(), Key::WalletErrorPasswordMismatch);

    panel.set_confirm_password(PASSWORD);
    panel.saved_confirmed = false;
    let unconfirmed = panel.save().expect_err("confirmation required");
    assert!(matches!(unconfirmed, WalletUiError::ConfirmationRequired));
    assert_eq!(unconfirmed.i18n_key(), Key::WalletErrorConfirmRequired);
    assert!(panel.mnemonic_phrase().is_some(), " phrase ещё не заёрта");

    panel.saved_confirmed = true;
    panel.save().expect("save");

    let mut wrong = WalletPanel::new(path.clone());
    wrong.set_password("wrong password");
    let error = wrong.open().expect_err("wrong password");
    assert!(matches!(
        error,
        WalletUiError::Wallet(ufc_wallet::error::Error::InvalidPassword)
    ));
    assert_eq!(error.i18n_key(), Key::WalletErrorInvalidPassword);
    assert_eq!(wrong.mode, WalletMode::Idle);

    let mut empty = WalletPanel::new(path.clone());
    let error = empty.open().expect_err("empty password");
    assert!(matches!(error, WalletUiError::EmptyPassword));
    assert_eq!(error.i18n_key(), Key::WalletErrorEmptyPassword);

    fs::write(&path, b"corrupted keystore").expect("corrupt");
    let mut corrupted = WalletPanel::new(path.clone());
    corrupted.set_password(PASSWORD);
    let error = corrupted.open().expect_err("corrupted");
    assert!(matches!(error, WalletUiError::Wallet(_)));
    assert!(!format!("{error:?}").contains(PASSWORD));

    assert!(!fs::read(&path)
        .expect("bytes")
        .windows(phrase.len())
        .any(|w| w == phrase.as_bytes()));
    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn network_switch_redraws_addresses_without_restart() {
    let dir = temp_dir("network");
    let path = dir.join("agent-wallet.keystore");
    let (mut panel, _) = create_panel(path);
    let original = panel.accounts.clone();

    assert_eq!(Network::Mainnet.chain_id(), 1);
    assert_eq!(Network::Testnet.chain_id(), 2);
    assert_eq!(Network::Regtest.chain_id(), 3);
    assert_eq!(Network::Mainnet.hrp(), "ufc");
    assert_eq!(Network::Testnet.hrp(), "tufc");
    assert_eq!(Network::Regtest.hrp(), "rufc");

    panel.set_network(Network::Mainnet);
    for (account, before) in panel.accounts.iter().zip(&original) {
        assert_eq!(account.pubkey, before.pubkey);
        assert_eq!(account.path, before.path);
        assert!(account.address.starts_with("ufc1"));
        assert_eq!(
            decode_address(&account.address).expect("decode").0,
            ufc_wallet::address::AddressNetwork::Mainnet
        );
    }

    panel.set_network(Network::Testnet);
    assert!(panel.accounts[0].address.starts_with("tufc1"));
    assert_eq!(
        decode_address(&panel.accounts[0].address)
            .expect("decode")
            .0,
        ufc_wallet::address::AddressNetwork::Testnet
    );

    panel.set_network(Network::Regtest);
    assert_eq!(panel.accounts, original);
    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn wallet_screen_is_honest_about_balance_and_history() {
    let dir = temp_dir("honesty");
    let path = dir.join("agent-wallet.keystore");
    let (panel, _) = create_panel(path);

    for locale in Locale::ALL {
        let keys = Screen::Wallet.content_keys();
        assert!(keys.contains(&Key::CommonUnavailable));
        assert!(keys.contains(&Key::CommonStageNote));
        assert!(keys.contains(&Key::WalletStageNote));
        assert!(keys.contains(&Key::WalletBalance));
        assert!(keys.contains(&Key::WalletHistory));
        assert!(!lookup(*locale, Key::CommonUnavailable).is_empty());
        assert!(!lookup(*locale, Key::WalletStageNote).is_empty());
    }

    let source = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/wallet.rs"))
        .expect("wallet source");
    assert!(source.contains("Key::CommonUnavailable"));
    assert!(source.contains("Key::WalletStageNote"));
    assert!(!source.contains("tracing::"));
    assert!(!source.contains("println!"));
    assert!(!panel.accounts.is_empty(), "адреса реальные из деривации");

    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn secrets_never_reach_launcher_config() {
    let dir = temp_dir("secrets");
    let config = dir.join("launcher.toml");
    std::env::set_var("UFC_LAUNCHER_CONFIG", &config);
    std::env::set_var("UFC_WALLET_KEYSTORE", dir.join("agent.keystore"));

    let settings = Settings {
        locale: "en".to_string(),
        theme: "dark".to_string(),
    };
    settings.save().expect("save non-secret config");
    let (_panel, phrase) = create_panel(default_keystore_path());

    let config_bytes = fs::read(&config).expect("config readable");
    assert!(!config_bytes
        .windows(phrase.len())
        .any(|w| w == phrase.as_bytes()));
    assert!(!config_bytes
        .windows(PASSWORD.len())
        .any(|w| w == PASSWORD.as_bytes()));
    assert!(!String::from_utf8_lossy(&config_bytes).contains("mnemonic"));
    assert!(!String::from_utf8_lossy(&config_bytes).contains("password"));

    let mut entries: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("dir")
        .map(|entry| entry.expect("entry").path())
        .collect();
    entries.sort();
    assert_eq!(entries.len(), 2, "только конфиг и keystore");

    std::env::remove_var("UFC_LAUNCHER_CONFIG");
    std::env::remove_var("UFC_WALLET_KEYSTORE");
    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn keyboard_navigation_reaches_wallet_controls() {
    let dir = temp_dir("keyboard");
    let path = dir.join("agent-wallet.keystore");
    let ctx = Context::default();
    let mut app = LauncherApp::new(Settings::default());
    app.wallet.path = path.clone();

    press_input(&ctx, &mut app, EguiKey::Tab, false);
    assert_eq!(app.focus, Screen::Wallet.index());
    press_input(&ctx, &mut app, EguiKey::Enter, false);
    assert_eq!(app.screen, Screen::Wallet);

    for _ in 0..Screen::ALL.len() - Screen::Wallet.index() {
        press_input(&ctx, &mut app, EguiKey::Tab, false);
    }
    assert_eq!(app.focus, Screen::ALL.len());
    assert_eq!(
        app.wallet.focus_slot(app.focus - Screen::ALL.len()),
        Some(FocusSlot::Create)
    );
    press_input(&ctx, &mut app, EguiKey::Enter, false);
    assert_eq!(app.wallet.mode, WalletMode::Create);

    press_input(&ctx, &mut app, EguiKey::Tab, false);
    assert_eq!(
        app.wallet.focus_slot(app.focus - Screen::ALL.len()),
        Some(FocusSlot::Open)
    );
    press_input(&ctx, &mut app, EguiKey::Tab, false);
    assert_eq!(
        app.wallet.focus_slot(app.focus - Screen::ALL.len()),
        Some(FocusSlot::Mainnet)
    );
    press_input(&ctx, &mut app, EguiKey::Enter, false);
    assert_eq!(app.wallet.network, Network::Mainnet);

    press_input(&ctx, &mut app, EguiKey::Tab, true);
    assert_eq!(
        app.wallet.focus_slot(app.focus - Screen::ALL.len()),
        Some(FocusSlot::Open)
    );

    for _ in 0..app.wallet.focus_targets().len() - 1 {
        press_input(&ctx, &mut app, EguiKey::Tab, false);
    }
    assert_eq!(
        app.focus, 0,
        "последний контрол возвращает фокус на навигацию"
    );

    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn screen_switch_wipes_wallet_secrets() {
    let dir = temp_dir("wipe-on-switch");
    let path = dir.join("agent-wallet.keystore");
    let ctx = Context::default();
    let mut app = LauncherApp::new(Settings::default());
    app.wallet.path = path;

    app.set_screen(Screen::Wallet);
    app.wallet.begin_create().expect("begin create");
    let phrase = app
        .wallet
        .mnemonic_phrase()
        .expect("mnemonic shown on create")
        .to_string();
    app.wallet.set_password(PASSWORD);
    app.wallet.set_confirm_password(PASSWORD);
    app.wallet.saved_confirmed = true;
    assert!(!app.wallet.secrets_wiped());

    // Оставание на экране Wallet (повторный выбор навигации) секреты не трогает.
    app.set_screen(Screen::Wallet);
    assert_eq!(app.wallet.mnemonic_phrase(), Some(phrase.as_str()));
    assert!(!app.wallet.secrets_wiped());

    // Esc возвращает на Home и затирает мнемонику и пароли.
    press_input(&ctx, &mut app, EguiKey::Escape, false);
    assert_eq!(app.screen, Screen::Home);
    assert!(app.wallet.secrets_wiped());
    assert_eq!(app.wallet.mnemonic_phrase(), None);
    assert!(!app.wallet.saved_confirmed);

    // Переход на другой экран через set_screen также затирает секреты.
    app.set_screen(Screen::Wallet);
    app.wallet.begin_create().expect("begin create");
    let phrase = app
        .wallet
        .mnemonic_phrase()
        .expect("mnemonic shown on create")
        .to_string();
    app.wallet.set_password(PASSWORD);
    app.wallet.set_confirm_password(PASSWORD);
    app.wallet.saved_confirmed = true;

    app.set_screen(Screen::NewTransaction);
    assert!(app.wallet.secrets_wiped());
    assert_eq!(app.wallet.mnemonic_phrase(), None);
    let debug = format!("{:?}", app.wallet);
    assert!(!debug.contains(&phrase));
    assert!(!debug.contains(PASSWORD));

    fs::remove_dir_all(&dir).expect("cleanup");
}
