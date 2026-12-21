(module
  ;; Эхо канонических call-байт: вход [0..len] испускается как лог, логи —
  ;; единственный наблюдаемый канал вывода контракта на Stage 1.
  (import "ufc" "emit_log" (func $emit_log (param i32 i32)))
  (memory (export "memory") 1)
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (call $emit_log (local.get $ptr) (local.get $len))
    (i32.const 1)))
