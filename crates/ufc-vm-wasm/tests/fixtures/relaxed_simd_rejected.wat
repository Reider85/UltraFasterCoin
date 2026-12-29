;; BF-08: relaxed-SIMD must be rejected by the pinned wasmi feature set.
(module
  (memory (export "memory") 1)
  (func (export "invoke") (result i32)
    (drop
      (i8x16.relaxed_swizzle
        (v128.const i32x4 1 2 3 4)
        (v128.const i32x4 5 6 7 8)))
    (i32.const 1)))
