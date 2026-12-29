(module
  (memory (export "memory") 1)
  ;; Вход: 4 байта делителя (little-endian) по адресу 0.
  ;; Деление на нуль — контролируемый WASM-trap, не паника рантайма (P1-06).
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (i32.div_s (i32.const 1) (i32.load (i32.const 0)))))
