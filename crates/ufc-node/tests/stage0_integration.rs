//! Сквозной прогон Stage 0 (P0-10): реальные компоненты без mock-фейков.
//!
//! Сценарий: keystore (agent + operator) → HD-деривация из мнемоники →
//! канонические байты `Transaction` → sign/verify → replay-проверка →
//! framing encode/decode → genesis build + `EXPECTED_GENESIS_HASH`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use ufc_core::{
    consensus_rules::{check_replay, ChainId, RulesError},
    serialize::{
        decode_transaction, encode_transaction, txid, Transaction, FORMAT_VERSION, TX_TYPE_TRANSFER,
    },
    EXPECTED_GENESIS_HASH,
};
use ufc_net::{
    error::Error as NetError,
    framing::{decode as decode_frame, encode as encode_frame, StreamingDecoder},
};
use ufc_node::genesis::{build_genesis, hash_of, verify_genesis};
use ufc_wallet::{
    address::{decode_address, encode_address, AddressNetwork},
    crypto::{public_key_bytes, sign, verify, PUBLIC_KEY_LEN, SIGNATURE_LEN},
    error::Error as WalletError,
    hd::{account_path, derive_secret, generate_mnemonic},
    keystore::{
        agent_secret, decrypt_agent, decrypt_operator, encrypt_agent, encrypt_operator,
        operator_secret, AgentKeystore, OperatorKeystore,
    },
};

const FIXTURE: &str = include_str!("../../../config/genesis.json");
const PASSWORD: &str = "correct horse battery staple";

#[test]
fn stage0_end_to_end() {
    // 1. Keystore: агентский и операторский типы разделены, оба шифруются/читаются.
    let operator = OperatorKeystore::generate();
    let agent = AgentKeystore::generate();

    let operator_file = encrypt_operator(&operator, PASSWORD).expect("encrypt operator");
    let restored_operator = decrypt_operator(&operator_file, PASSWORD).expect("decrypt operator");
    assert_eq!(
        operator_secret(&restored_operator).secret_bytes(),
        operator_secret(&operator).secret_bytes()
    );
    assert!(matches!(
        decrypt_operator(&operator_file, "wrong"),
        Err(WalletError::InvalidPassword)
    ));

    let agent_file = encrypt_agent(&agent, PASSWORD).expect("encrypt agent");
    let restored_agent = decrypt_agent(&agent_file, PASSWORD).expect("decrypt agent");
    assert_eq!(
        agent_secret(&restored_agent).secret_bytes(),
        agent_secret(&agent).secret_bytes()
    );
    assert!(matches!(
        decrypt_agent(&agent_file, "wrong"),
        Err(WalletError::InvalidPassword)
    ));

    // 2. HD-деривация из мнемоники → ключ агента → bech32-адрес testnet.
    let mnemonic = generate_mnemonic();
    let derived = derive_secret(&mnemonic, &account_path(0, 0), "").expect("derive HD secret");
    let hd_agent = AgentKeystore::from_secret(derived);
    let secret = agent_secret(&hd_agent);
    let public_key = public_key_bytes(secret);
    assert_eq!(public_key.len(), PUBLIC_KEY_LEN);

    let network = AddressNetwork::from_chain_id(ChainId::Testnet.as_u16()).expect("testnet HRP");
    let address = encode_address(network, &public_key).expect("encode address");
    let (decoded_network, decoded_pubkey) = decode_address(&address).expect("decode address");
    assert_eq!(decoded_network, AddressNetwork::Testnet);
    assert_eq!(decoded_pubkey, public_key.to_vec());

    // 3. Транзакция → канонические байты.
    let mut transaction = Transaction {
        format_version: FORMAT_VERSION,
        chain_id: ChainId::Testnet.as_u16(),
        tx_type: TX_TYPE_TRANSFER,
        sender_pubkey: public_key.to_vec(),
        nonce: 0,
        payload: b"stage0-integration".to_vec(),
        signature: Vec::new(),
    };
    assert_eq!(
        ChainId::from_u16(transaction.chain_id),
        Ok(ChainId::Testnet)
    );
    let canonical = encode_transaction(&transaction);

    // 4. Подпись канонических байт и verify; подмена байтов отклоняется.
    let signature = sign(&canonical, secret).expect("sign canonical bytes");
    assert_eq!(signature.len(), SIGNATURE_LEN);
    verify(&canonical, &signature, &public_key).expect("verify signature");
    let mut tampered = canonical.clone();
    tampered[0] ^= 0x01;
    assert!(verify(&tampered, &signature, &public_key).is_err());
    assert_ne!(txid(&canonical), txid(&tampered));

    transaction.signature = signature.to_vec();
    assert_eq!(
        decode_transaction(&encode_transaction(&transaction)).expect("transaction roundtrip"),
        transaction
    );

    // 5. Replay protection: верный/неверный nonce и неизвестный chain_id.
    assert!(check_replay(&transaction, 0).is_ok());
    assert!(matches!(
        check_replay(&transaction, 1),
        Err(RulesError::NonceNotMonotonic {
            expected: 1,
            got: 0
        })
    ));
    let mut bad_chain = transaction.clone();
    bad_chain.chain_id = 99;
    assert!(matches!(
        check_replay(&bad_chain, 0),
        Err(RulesError::InvalidChainId { chain_id: 99 })
    ));

    // 6. Framing: encode → decode, байт-идентично; streaming-декодер тоже сходится.
    let frame = encode_frame(&canonical).expect("encode frame");
    assert_eq!(decode_frame(&frame).expect("decode frame"), canonical);

    let mut decoder = StreamingDecoder::new();
    let mut streamed = None;
    for chunk in frame.chunks(3) {
        if let Some(payload) = decoder.push(chunk).expect("stream frame chunk") {
            streamed = Some(payload);
        }
    }
    assert_eq!(streamed.expect("streamed frame"), canonical);
    assert!(matches!(
        decode_frame(&[0, 0, 0, 0]),
        Err(NetError::ZeroLength)
    ));

    // 7. Genesis: детерминированный хэш сверяется с захардкоженной константой.
    let genesis = build_genesis(FIXTURE).expect("build genesis");
    assert_eq!(hash_of(&genesis), EXPECTED_GENESIS_HASH);
    assert_eq!(verify_genesis(FIXTURE).expect("verify genesis"), genesis);
}
