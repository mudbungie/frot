;; A start function and no export section.
(module
  (memory 1)
  (func $main i32.const 0 i32.const 9 i32.store8)
  (start $main))
