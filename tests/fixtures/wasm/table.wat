;; A table and a global, exported.
(module
  (table (export "t") 2 funcref)
  (global (export "g") i32 (i32.const 3)))
