#![no_main]

use libfuzzer_sys::fuzz_target;
use ufc_net::framing::{decode, StreamingDecoder};

fuzz_target!(|data: &[u8]| {
    let _ = decode(data);

    let mut decoder = StreamingDecoder::new();
    for chunk in data.chunks(7) {
        let _ = decoder.push(chunk);
    }
});
