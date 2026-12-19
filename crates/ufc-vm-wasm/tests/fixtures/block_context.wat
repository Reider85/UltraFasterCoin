(module
  (import "ufc" "block_context" (func $context (param i32)))
  (import "ufc" "emit_log" (func $emit (param i32 i32)))
  (memory (export "memory") 1)
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $context (i32.const 1024))
    (call $emit (i32.const 1024) (i32.const 50))
    (i32.const 1)))
