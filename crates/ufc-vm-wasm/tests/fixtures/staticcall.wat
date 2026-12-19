(module
  (import "ufc" "staticcall" (func $staticcall (param i32 i32 i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  ;; read-only вызов: StorageWrite из вызываемого контракта должен быть отвергнут.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $staticcall
      (i32.const 0)
      (i32.const 32)
      (i32.sub (local.get $len) (i32.const 32))
      (i32.const 1024)
      (i32.const 64))))
