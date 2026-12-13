#![no_main]

use libfuzzer_sys::fuzz_target;
use ufc_core::serialize::{
    decode_genesis, decode_transaction, encode_genesis, encode_transaction,
};

fuzz_target!(|data: &[u8]| {
    if let Ok(tx) = decode_transaction(data) {
        assert_eq!(encode_transaction(&tx), data);
    }
    if let Ok(genesis) = decode_genesis(data) {
        assert_eq!(encode_genesis(&genesis), data);
    }
});
