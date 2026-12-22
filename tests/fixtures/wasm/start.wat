;; A start function that calls a page function, beside an export section.
(module
  (import "env" "cb" (func $cb (param i32) (result i32)))
  (global $seen (mut i32) (i32.const 0))
  (func $main i32.const 41 call $cb global.set $seen)
  (func (export "seen") (result i32) global.get $seen)
  (start $main))
