(module
  (import "ufc" "call" (func $call (param i32 i32 i32 i32 i32) (result i32)))
  (import "ufc" "storage_write" (func $storage_write (param i32 i32 i32)))
  (memory (export "memory") 1)
  ;; Буферизованная запись перед вложенным вызовом: OutOfGas внутри callee
  ;; обязан откатить и запись, и логи вызывающего кадра (P1-05).
  (data (i32.const 64) "\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\02")
  (data (i32.const 96) "\01\02\03\04")
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $storage_write (i32.const 64) (i32.const 96) (i32.const 4))
    (drop (call $call (i32.const 0) (i32.const 32) (i32.const 0) (i32.const 1024) (i32.const 64)))
    (i32.const 1)))
