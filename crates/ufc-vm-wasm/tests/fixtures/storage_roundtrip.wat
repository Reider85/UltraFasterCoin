(module
  (import "ufc" "storage_write" (func $write (param i32 i32 i32)))
  (import "ufc" "storage_read" (func $read (param i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  ;; Вход: key[0..32], value[32..len]. Ключ/значение пишутся и читаются назад.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (local $vlen i32)
    (local.set $vlen (i32.sub (local.get $len) (i32.const 32)))
    (call $write (i32.const 0) (i32.const 32) (local.get $vlen))
    (i32.eq
      (local.get $vlen)
      (call $read (i32.const 0) (i32.const 1024) (i32.const 64)))))
