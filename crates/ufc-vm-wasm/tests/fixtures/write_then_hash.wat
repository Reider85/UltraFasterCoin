(module
  (import "ufc" "blake3" (func $blake3 (param i32 i32 i32)))
  (import "ufc" "storage_write" (func $storage_write (param i32 i32 i32)))
  (memory (export "memory") 1)
  ;; Буферизованная запись + дорогая host-операция: при OutOfGas внутри
  ;; blake3 запись НЕ должна попасть в state (P1-05, ADR-0014).
  (data (i32.const 64) "\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\01")
  (data (i32.const 96) "\01\02\03\04")
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $storage_write (i32.const 64) (i32.const 96) (i32.const 4))
    (call $blake3 (i32.const 96) (i32.const 4) (i32.const 128))
    (i32.const 1)))
