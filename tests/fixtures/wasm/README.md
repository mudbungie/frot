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

## `probe/`

The sources of the modules `src/js/tests/wasm/probe.js` carries as base64 —
the probe run on Firefox 153.0esr and in frot (`src/js/tests/wasm.rs`): one
module per proposal (`validate.*`), and `io`, `st`, `trap` for linking, start
functions and traps. Assembled with `wat2wasm --enable-all` (wabt 1.0.36).
Three of the probe's modules have no source here because wabt cannot spell
them; each is a few bytes written by hand: `custom_page_sizes` (a memory with
flag bit 3 and a page-size exponent), `exnref` (`try_table`), and
`wide_arithmetic` (opcode `fc 13`, `i64.add128`).
