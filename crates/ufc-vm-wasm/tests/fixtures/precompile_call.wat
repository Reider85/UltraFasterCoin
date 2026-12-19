(module
  ;; TODO(ADR-0007 amendment): прекомпайл получает id первым байтом входа,
  ;; данные следуют сразу после него; результат пишется в 8192 и логируется.
  (import "ufc" "precompile_call" (func $precompile_call (param i32 i32 i32 i32 i32) (result i32)))
  (import "ufc" "emit_log" (func $emit (param i32 i32)))
  (memory (export "memory") 1)
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (local $written i32)
    (local.set $written
      (call $precompile_call
        (i32.load8_u (local.get $ptr))
        (i32.add (local.get $ptr) (i32.const 1))
        (i32.sub (local.get $len) (i32.const 1))
        (i32.const 8192)
        (i32.const 4096)))
    (call $emit (i32.const 8192) (local.get $written))
    (i32.const 1)))
