(module
  (memory (export "memory") 1)
  ;; Чисто read-only контракт: успешный callee для staticcall.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (i32.const 1)))
