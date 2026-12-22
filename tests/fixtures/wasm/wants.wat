;; Imports one of each kind and hands them back.
(module
  (import "env" "f" (func $f (param i32) (result i32)))
  (import "env" "m" (memory 1))
  (export "f" (func $f))
  (export "m" (memory 0))
  (func (export "first") (result i32) i32.const 0 i32.load8_u))
