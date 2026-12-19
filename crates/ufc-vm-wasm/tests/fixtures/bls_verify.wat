(module
  (import "ufc" "bls_verify" (func $verify (param i32 i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  ;; Вход: msg[0..32], signature[32..128], pubkey[128..176].
  ;; Возвращаем 1 для невалидной подписи (тест проверяет типизированный reject).
  (func (export "invoke") (param $ptr i32) (param $len i32) (result i32)
    (i32.eqz
      (call $verify
        (i32.const 0)
        (i32.const 32)
        (i32.const 32)
        (i32.const 128)))))
