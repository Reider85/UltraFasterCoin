(module
  (import "ufc" "delegatecall" (func $delegatecall (param i32 i32 i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  ;; Delegated code исполняется в storage-контексте вызывающего.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $delegatecall
      (i32.const 0)
      (i32.const 32)
      (i32.sub (local.get $len) (i32.const 32))
      (i32.const 1024)
      (i32.const 64))))
