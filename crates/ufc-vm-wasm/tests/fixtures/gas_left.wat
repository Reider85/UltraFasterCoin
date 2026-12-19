(module
  (import "ufc" "gas_left" (func $gas_left (result i32)))
  (memory (export "memory") 1)
  ;; gas_left до P1-05 обязан дать контролируемую typed-ловушку UFC-030.
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (drop (call $gas_left))
    (i32.const 1)))
