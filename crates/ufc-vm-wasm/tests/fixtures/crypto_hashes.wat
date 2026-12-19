(module
  (import "ufc" "blake3" (func $blake3 (param i32 i32 i32)))
  (import "ufc" "keccak" (func $keccak (param i32 i32 i32)))
  (import "ufc" "emit_log" (func $emit (param i32 i32)))
  (memory (export "memory") 1)
  ;; Дайджесты blake3/keccak публикуются логами для проверки тестом.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $blake3 (local.get $ptr) (local.get $len) (i32.const 1024))
    (call $emit (i32.const 1024) (i32.const 32))
    (call $keccak (local.get $ptr) (local.get $len) (i32.const 1056))
    (call $emit (i32.const 1056) (i32.const 32))
    (i32.const 1)))
