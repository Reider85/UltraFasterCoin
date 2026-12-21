(module
  (import "ufc" "call" (func $call (param i32 i32 i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  ;; Повторный вход: контракт вызывает сам себя через ufc.call (EIP-150-стиль).
  ;; Вход: callee[0..32], callee_input[32..len]. Output вызываемого → [1024..].
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $call
      (i32.const 0)
      (i32.const 32)
      (i32.sub (local.get $len) (i32.const 32))
      (i32.const 1024)
      (i32.const 64))))
