(module
  (import "ufc" "emit_log" (func $emit (param i32 i32)))
  (memory (export "memory") 1)
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $emit (local.get $ptr) (local.get $len))
    (i32.const 1)))
