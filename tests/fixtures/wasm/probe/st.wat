(module (import "env" "f" (func $f (param i32) (result i32))) (func $s i32.const 5 call $f drop) (start $s))
