(module
  (import "ufc" "gas_left" (func $gas_left (result i32)))
  (import "ufc" "emit_log" (func $emit_log (param i32 i32)))
  (memory (export "memory") 1)
  ;; P1-05: остаток gas публикуется в лог как 4 байта LE.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (i32.store (i32.const 0) (call $gas_left))
    (call $emit_log (i32.const 0) (i32.const 4))
    (i32.const 1)))
