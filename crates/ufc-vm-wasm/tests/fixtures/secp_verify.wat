(module
  (import "ufc" "secp256k1_verify" (func $verify (param i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  ;; Вход: digest[0..32], signature[32..97], pubkey[97..130].
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $verify (i32.const 0) (i32.const 32) (i32.const 97))))
