;; A start function beside an export section longer than 127 bytes, so the
;; rewrite reads and writes a two-byte length.
(module
  (func $main)
  (func (export "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"))
  (start $main))
