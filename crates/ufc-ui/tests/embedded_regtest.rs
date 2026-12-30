#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Embedded regtest-режим P1-13 (UFC-180): полный цикл в UI на реальных
//! данных in-process ноды — wallet → build → sign → submit → receipt → баланс.
//! Без сети, без фиктивных данных (ARCHITECT §9.1, инвариант #29).

use std::fs;
use std::path::PathBuf;

use egui::{vec2, Context, Pos2, RawInput, Rect};
use ufc_core::EXPECTED_REGTEST_GENESIS_HASH;
use ufc_node::regtest::{NodeEvent, NodeStatus, RegtestNode, RegtestNodeError, DEV_FUND_AMOUNT};
use ufc_ui::i18n::{lookup, Key, Locale};
use ufc_ui::launcher::{LauncherApp, Screen, Settings};
use ufc_ui::node_dashboard::{NodeUiError, FOCUS_TARGETS as NODE_FOCUS};
use ufc_ui::wallet::{Network, WalletPanel};

const PASSWORD: &str = "correct horse battery staple";
const REGTEST_GENESIS_FIXTURE: &str = include_str!("../../../config/genesis.regtest.json");

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ufc-ui-regtest-{}-{}-{:?}",
        tag,
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn create_wallet(path: PathBuf) -> WalletPanel {
    let mut wallet = WalletPanel::new(path);
    wallet.begin_create().expect("begin create");
    wallet.set_password(PASSWORD);
    wallet.set_confirm_password(PASSWORD);
    wallet.saved_confirmed = true;
    wallet.save().expect("save keystore");
    assert_eq!(wallet.mode, ufc_ui::wallet::WalletMode::Accounts);
    wallet
}

#[test]
fn embedded_regtest_full_wallet_to_receipt_cycle() {
    let dir = temp_dir("cycle");
    let keystore = dir.join("agent.keystore");
    let mut wallet = create_wallet(keystore.clone());

    let mut node =
        RegtestNode::start_from_json(REGTEST_GENESIS_FIXTURE).expect("start verified genesis");
    assert_eq!(node.genesis_hash(), EXPECTED_REGTEST_GENESIS_HASH);
    assert_eq!(node.chain_id(), 3);
    assert_eq!(node.hrp().expect("hrp"), "rufc");
    assert_eq!(
        node.address_network().expect("network"),
        ufc_wallet::address::AddressNetwork::Regtest
    );

    let network = Network::from_chain_id(node.chain_id()).expect("network from chain_id");
    assert_eq!(network, Network::Regtest);
    wallet.set_network(network);
    let sender = wallet.accounts[0].address.clone();
    let recipient = wallet.accounts[1].address.clone();
    assert!(sender.starts_with("rufc1"));
    assert!(recipient.starts_with("rufc1"));

    let events = node.drain_events();
    assert!(matches!(
        events.first(),
        Some(NodeEvent::Started { chain_id: 3, genesis_hash })
            if *genesis_hash == EXPECTED_REGTEST_GENESIS_HASH
    ));

    node.fund_dev_account(&wallet.accounts[0].pubkey, DEV_FUND_AMOUNT)
        .expect("dev funding")
        .expect("new allocation");
    assert_eq!(
        node.balance(&sender).expect("sender balance"),
        Some(DEV_FUND_AMOUNT)
    );
    assert_eq!(
        node.balance(&recipient).expect("recipient balance"),
        None,
        "адрес без аккаунта в state не показывает выдуманный ноль"
    );
    assert!(node.drain_events().iter().any(
        |event| matches!(event, NodeEvent::DevFunded { amount, .. } if *amount == DEV_FUND_AMOUNT)
    ));
    assert!(node.drain_events().is_empty());

    let mut builder = ufc_ui::tx_builder::TxBuilderPanel::new(keystore.clone());
    builder.set_network(network);
    builder.kind = ufc_ui::tx_builder::TxKind::Transfer;
    builder.account = "0".to_string();
    builder.address = recipient.clone();
    builder.amount = "1000".to_string();
    builder.nonce = "0".to_string();
    builder.set_password(PASSWORD);
    builder.unlock().expect("unlock keystore");
    let signed = builder.sign().expect("sign transfer");
    assert_eq!(signed.tx.chain_id, node.chain_id());
    assert_eq!(
        signed.payload,
        ufc_core::tx_types::TxPayload::Transfer {
            to: ufc_core::tx_types::account_key(
                &ufc_wallet::address::decode_address(&recipient)
                    .expect("recipient bech32")
                    .1,
            ),
            amount: 1000,
        }
    );

    let receipt = node.submit(&signed.tx).expect("submit transfer");
    assert_eq!(receipt.status, ufc_core::serialize::RECEIPT_STATUS_SUCCESS);
    assert_eq!(receipt.gas_used, 0);
    assert!(receipt.logs.is_empty());
    assert_eq!(
        node.balance(&sender).expect("sender balance"),
        Some(DEV_FUND_AMOUNT - 1000)
    );
    assert_eq!(
        node.balance(&recipient).expect("recipient balance"),
        Some(1000)
    );
    assert_eq!(
        node.receipt_by_hex(&signed.txid_hex).expect("lookup"),
        Some(receipt.clone())
    );

    let events = node.drain_events();
    assert!(events.iter().any(|event| matches!(
        event,
        NodeEvent::TxApplied { status, log_count: 0, .. } if *status == receipt.status
    )));

    let sender_history = node.history(&sender).expect("sender history");
    let recipient_history = node.history(&recipient).expect("recipient history");
    assert_eq!(sender_history.len(), 1);
    assert_eq!(recipient_history.len(), 1);
    assert_eq!(
        hex::encode(sender_history[0].0),
        signed.txid_hex,
        "history uses real txid"
    );
    assert_eq!(sender_history[0].1, receipt);
    assert_eq!(recipient_history[0].1, receipt);

    let status: NodeStatus = node.status();
    assert!(status.running);
    assert_eq!(status.chain_id, 3);
    assert_eq!(status.genesis_hash, EXPECTED_REGTEST_GENESIS_HASH);
    assert_eq!(status.txs, 1);
    assert_eq!(status.blocks, 2, "dev allocation block + transfer block");

    node.stop();
    assert!(!node.is_running());
    assert!(node
        .drain_events()
        .iter()
        .any(|event| matches!(event, NodeEvent::Stopped { txs: 1, blocks: 2 })));

    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn launcher_node_dashboard_wires_wallet_to_receipt_and_honest_unavailable() {
    let dir = temp_dir("launcher");
    let keystore = dir.join("agent.keystore");
    let mut app = LauncherApp::new(Settings::default());
    app.wallet.path = keystore.clone();
    app.tx_builder.set_keystore_path(keystore.clone());
    app.wallet.begin_create().expect("begin create");
    app.wallet.set_password(PASSWORD);
    app.wallet.set_confirm_password(PASSWORD);
    app.wallet.saved_confirmed = true;
    app.wallet.save().expect("save keystore");

    let network = app
        .node
        .start_from_json(REGTEST_GENESIS_FIXTURE)
        .expect("start node from verified genesis");
    app.set_screen(Screen::NodeDashboard);
    app.wallet.set_network(network);
    app.tx_builder.set_network(network);
    assert!(app.node.is_running());
    assert_eq!(
        app.node.status().expect("status").genesis_hash,
        EXPECTED_REGTEST_GENESIS_HASH
    );
    assert_eq!(network, Network::Regtest);
    assert_eq!(app.node.network(), Some(Network::Regtest));
    assert_eq!(NODE_FOCUS.len(), 3);

    let ctx = Context::default();
    let frame = |app: &mut LauncherApp| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
    };
    frame(&mut app);
    app.node.sync_dev_funding(&app.wallet.accounts, 0);
    frame(&mut app);

    let sender = app.wallet.accounts[0].address.clone();
    let recipient = app.wallet.accounts[1].address.clone();
    assert_eq!(
        app.node.balance(&sender).expect("sender balance"),
        Some(DEV_FUND_AMOUNT),
        "баланс из state ноды, не заглушка"
    );

    app.tx_builder.kind = ufc_ui::tx_builder::TxKind::Transfer;
    app.tx_builder.address = recipient.clone();
    app.tx_builder.amount = "250".to_string();
    app.tx_builder.nonce = "0".to_string();
    app.tx_builder.set_password(PASSWORD);
    app.tx_builder.unlock().expect("unlock");
    let signed = app.tx_builder.sign().expect("sign");

    let receipt = app
        .node
        .submit_signed(&signed)
        .expect("submit from builder");
    assert_eq!(receipt.status, ufc_core::serialize::RECEIPT_STATUS_SUCCESS);
    assert_eq!(
        app.node.last_receipt.as_ref().map(|(id, _)| *id),
        Some(ufc_core::serialize::txid(&signed.canonical))
    );
    assert_eq!(
        app.node.balance(&sender).expect("sender balance"),
        Some(DEV_FUND_AMOUNT - 250)
    );
    assert_eq!(
        app.node.balance(&recipient).expect("recipient balance"),
        Some(250)
    );
    assert_eq!(
        app.node.lookup(&signed.txid_hex).expect("lookup"),
        Some(receipt.clone())
    );
    frame(&mut app);

    app.set_screen(Screen::Wallet);
    frame(&mut app);
    app.set_screen(Screen::NodeDashboard);
    frame(&mut app);

    let keys = Screen::NodeDashboard.content_keys();
    assert!(keys.contains(&Key::DashboardRounds));
    assert!(keys.contains(&Key::DashboardCertificates));
    assert!(keys.contains(&Key::DashboardCommittee));
    assert!(keys.contains(&Key::CommonUnavailable));
    assert!(keys.contains(&Key::CommonStageNote));
    assert!(keys.contains(&Key::DashboardStateLossWarning));
    for locale in Locale::ALL {
        assert!(!lookup(*locale, Key::CommonUnavailable).is_empty());
        assert!(!lookup(*locale, Key::DashboardStageNote).is_empty());
        assert!(!lookup(*locale, Key::DashboardStateLossWarning).is_empty());
    }

    app.node.stop();
    assert!(!app.node.is_running());
    assert_eq!(app.node.status_message, Some(Key::DashboardStatusStopped));
    frame(&mut app);

    let source = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/node_dashboard.rs"
    ))
    .expect("node dashboard source");
    assert!(source.contains("Key::CommonUnavailable"));
    assert!(source.contains("Key::DashboardStateLossWarning"));
    assert!(!source.contains("println!"));
    assert!(!source.contains("OperatorKeystore"));

    fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn bad_genesis_and_chain_mismatch_are_typed_errors() {
    let bad = REGTEST_GENESIS_FIXTURE.replace("600000000", "600000001");
    assert!(matches!(
        RegtestNode::start_from_json(&bad),
        Err(RegtestNodeError::Genesis(
            ufc_node::error::Error::GenesisHashMismatch { .. }
        ))
    ));
    assert!(matches!(
        RegtestNode::start_from_json(include_str!("../../../config/genesis.json")),
        Err(RegtestNodeError::Genesis(
            ufc_node::error::Error::GenesisHashMismatch { .. }
        ))
    ));

    let mut node = RegtestNode::start_from_json(REGTEST_GENESIS_FIXTURE).expect("valid genesis");
    let mut app = LauncherApp::new(Settings::default());
    app.node
        .start_from_json(REGTEST_GENESIS_FIXTURE)
        .expect("start app node");
    assert!(matches!(
        app.node.lookup("not-hex"),
        Err(NodeUiError::Node(RegtestNodeError::InvalidTxid))
    ));
    assert!(matches!(
        app.node.submit_signed(&ufc_ui::tx_builder::SignedTx {
            tx: ufc_core::serialize::Transaction {
                format_version: ufc_core::serialize::FORMAT_VERSION,
                chain_id: 2,
                tx_type: ufc_core::serialize::TX_TYPE_TRANSFER,
                sender_pubkey: vec![0x02; 33],
                nonce: 0,
                payload: Vec::new(),
                signature: vec![0u8; 65],
            },
            payload: ufc_core::tx_types::TxPayload::Transfer {
                to: [0u8; 32],
                amount: 1,
            },
            canonical: Vec::new(),
            canonical_hex: String::new(),
            txid_hex: String::new(),
        }),
        Err(NodeUiError::Node(RegtestNodeError::ChainMismatch {
            expected: 3,
            got: 2
        }))
    ));
    node.stop();
}

#[test]
fn embedded_node_start_keeps_default_regtest_network() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../config/genesis.regtest.json"
    );
    std::env::set_var("UFC_REGTEST_GENESIS_PATH", path);

    let mut app = LauncherApp::new(Settings::default());
    assert_eq!(app.wallet.network, Network::Regtest);
    assert_eq!(app.wallet.network.hrp(), "rufc");
    assert_eq!(app.tx_builder.network, Network::Regtest);

    let network = app
        .node
        .start()
        .expect("start embedded regtest from fixture");
    assert_eq!(network, Network::Regtest);
    assert_eq!(app.node.network(), Some(Network::Regtest));
    assert_eq!(
        app.node.status().expect("status").genesis_hash,
        EXPECTED_REGTEST_GENESIS_HASH
    );
    assert_eq!(app.node.status().expect("status").chain_id, 3);
    assert_eq!(app.wallet.network.hrp(), "rufc");
    assert_eq!(
        app.wallet.network, network,
        "дефолт клиента rufc1 не переключается молча на Testnet"
    );
    assert_eq!(app.tx_builder.network, network);

    app.node.stop();
    std::env::remove_var("UFC_REGTEST_GENESIS_PATH");
}
