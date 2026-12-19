(module
  (import "ufc" "storage_write" (func $write (param i32 i32 i32)))
  (memory (export "memory") 1)
  ;; Исполняется с static_context = true: запись обязана дать typed reject.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $write (i32.const 0) (i32.const 32) (i32.const 1))
    (i32.const 1)))
