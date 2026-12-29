(module
  (memory (export "memory") 1)
  ;; Реальный integer overflow: i32::MIN / -1 не представим в i32 и вызывает
  ;; контролируемый WASM-trap (overflow), а не панику рантайма (P1-06, BF-10).
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (i32.div_s (i32.const -2147483648) (i32.const -1))))
