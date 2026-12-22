# WebAssembly fixtures

Synthetic. Every module here is hand-authored by this project as the `.wat`
beside it — no third-party content. The `.hex` is that module's binary, as
text so the disclosure scan can read it (`make leak-scan` refuses a tracked
binary), produced by

```
wat2wasm --enable-all x.wat -o /dev/stdout | xxd -p -c 32 > x.hex     # wabt 1.0.36
wat2wasm --debug-names calc.wat -o /dev/stdout | xxd -p -c 32 > named.hex
```

`named.hex` is `calc.wat` again with its `name` custom section kept. The
binaries are committed so the test suite needs no assembler; a change to a
`.wat` is a change to its `.hex` in the same commit. Each `.wat` opens with a
comment saying what it is for; the tests that read them are
`src/js/wasm/tests.rs` and `src/js/syscall/wasm/tests.rs`.
