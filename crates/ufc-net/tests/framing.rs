#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Golden-векторы framing и проверка лимитов до аллокации (UFC-013).

use serde::Deserialize;
use std::fs;
use ufc_net::{
    error::Error,
    framing::{decode, encode, StreamingDecoder, HEADER_LEN},
    limits::MAX_MESSAGE_SIZE,
};

#[derive(Debug, Deserialize)]
struct Fixture {
    vectors: Vec<Vector>,
}

#[derive(Debug, Deserialize)]
struct Vector {
    name: String,
    payload_hex: String,
    frame_hex: String,
}

fn fixture() -> Fixture {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/framing.json");
    let raw = fs::read_to_string(path).expect("framing golden fixture must be readable");
    serde_json::from_str(&raw).expect("framing golden fixture must be valid JSON")
}

#[test]
fn golden_frames_are_byte_stable() {
    for vector in &fixture().vectors {
        let payload = hex::decode(&vector.payload_hex).expect("payload hex");
        let frame = hex::decode(&vector.frame_hex).expect("frame hex");

        assert_eq!(
            encode(&payload).expect("encode"),
            frame,
            "encode: {}",
            vector.name
        );
        assert_eq!(
            decode(&frame).expect("decode"),
            payload,
            "decode: {}",
            vector.name
        );
    }
}

#[test]
fn oversize_header_is_rejected_before_allocation() {
    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        decode(&header),
        Err(Error::FrameTooLarge {
            max: MAX_MESSAGE_SIZE,
            ..
        })
    ));
}

#[test]
fn zero_length_and_truncated_frames_are_rejected() {
    assert!(matches!(decode(&[0, 0, 0, 0]), Err(Error::ZeroLength)));
    assert!(matches!(
        decode(&[5, 0, 0]),
        Err(Error::UnexpectedEof { .. })
    ));
    assert!(matches!(
        decode(&[5, 0, 0, 0, 1, 2]),
        Err(Error::UnexpectedEof { .. })
    ));
}

#[test]
fn streaming_decoder_reassembles_chunked_frame() {
    let frame = hex::decode("0500000068656c6c6f").expect("frame hex");
    let mut decoder = StreamingDecoder::new();

    let mut assembled = Vec::new();
    for chunk in frame.chunks(1) {
        if let Some(payload) = decoder.push(chunk).expect("push") {
            assembled = payload;
        }
    }
    assert_eq!(assembled, b"hello");
}

#[test]
fn streaming_decoder_keeps_leftover_frame() {
    let mut decoder = StreamingDecoder::new();
    let both = [
        encode(b"hello").expect("encode"),
        encode(b"ping").expect("encode"),
    ]
    .concat();

    let first = decoder
        .push(&both)
        .expect("first push")
        .expect("first frame");
    assert_eq!(first, b"hello");
    let second = decoder
        .push(&[])
        .expect("second push")
        .expect("second frame");
    assert_eq!(second, b"ping");
}
