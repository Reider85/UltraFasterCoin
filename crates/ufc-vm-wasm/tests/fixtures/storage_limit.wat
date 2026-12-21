(module
  (import "ufc" "storage_write" (func $write (param i32 i32 i32)))
  (memory (export "memory") 32)
  ;; Две записи по 600_000 байт: сумма 1_200_000 > лимита 1 МиБ (P1-06).
  ;; Память 32 страницы, значения читаются из нулей — заполнение не нужно.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $write (i32.const 0) (i32.const 32) (i32.const 600000))
    (call $write (i32.const 32) (i32.const 600032) (i32.const 600000))
    (i32.const 1)))
