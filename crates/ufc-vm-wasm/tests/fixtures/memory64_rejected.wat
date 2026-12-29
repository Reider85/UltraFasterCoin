;; BF-08: memory64 must be rejected by the pinned wasmi feature set.
(module
  (memory (export "memory") i64 1)
  (func (export "invoke") (result i32)
    (i32.const 1)))
